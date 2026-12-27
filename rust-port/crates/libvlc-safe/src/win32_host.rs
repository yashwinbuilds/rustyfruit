//! Safe wrapper for hosting libVLC video in a native Win32 child HWND inside a Slint window.
//! All `unsafe` Win32 calls live in `libvlc-safe` so UI/core crates stay free of `unsafe`.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use crossbeam_channel::{Receiver, Sender, bounded};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWM_BB_ENABLE, DWM_BLURBEHIND, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmEnableBlurBehindWindow,
    DwmSetWindowAttribute,
};
use windows_sys::Win32::Graphics::Gdi::{
    BLACK_BRUSH, BeginPaint, EndPaint, FillRect, GetMonitorInfoW, GetStockObject, HBRUSH,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, PAINTSTRUCT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Shell::{
    DefSubclassProc, DragAcceptFiles, DragFinish, DragQueryFileW, HDROP, RemoveWindowSubclass,
    SetWindowSubclass,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CS_DBLCLKS, CreateWindowExW, DefWindowProcW, DestroyWindow, EnumWindows, FindWindowExW,
    FindWindowW, GWL_EXSTYLE, GWL_STYLE, GWLP_HWNDPARENT, GWLP_USERDATA, GetClientRect,
    GetWindowLongPtrW, GetWindowPlacement, HWND_NOTOPMOST, HWND_TOP, HWND_TOPMOST, IsIconic,
    IsZoomed, RegisterClassW, SW_HIDE, SW_RESTORE, SW_SHOW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SendMessageTimeoutW, SetForegroundWindow, SetParent,
    SetWindowLongPtrW, SetWindowPlacement, SetWindowPos, SetWindowTextW, ShowWindow, SMTO_NORMAL,
    WINDOWPLACEMENT, WM_COMMAND, WM_DROPFILES, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDBLCLK,
    WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCDESTROY, WM_PAINT, WM_RBUTTONUP,
    WM_SYSCHAR, WM_SYSKEYDOWN, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE,
};

use crate::error::VlcError;

pub const WM_APPCOMMAND: u32 = 0x0319;
pub const WM_RUSTPLAY_TRAY: u32 = 0x0400 + 42;
pub const THBN_CLICKED: u16 = 0x1800;
pub const THUMB_BTN_PREV: u16 = 1001;
pub const THUMB_BTN_PLAY_PAUSE: u16 = 1002;
pub const THUMB_BTN_NEXT: u16 = 1003;

#[derive(Debug, Clone)]
pub enum HostEvent {
    Click,
    DoubleClick,
    RightClick { x: i32, y: i32 },
    MouseMove { x: i32, y: i32 },
    MouseWheel { delta: i16, ctrl: bool },
    KeyDown { vk: u16, ctrl: bool, shift: bool, alt: bool },
    AppCommand { cmd: u16 },
    FilesDropped(Vec<PathBuf>),
    ThumbButton(u16),
    TrayLeftClick,
    TrayRightClick,
    TrayDoubleClick,
}

struct HostCallbackState {
    tx: Sender<HostEvent>,
    wake: Arc<dyn Fn() + Send + Sync>,
    last_mouse: Mutex<(i32, i32)>,
}

const SUBCLASS_ID: usize = 0x5250_4C41; // "RPLA"

const HOST_CLASS_NAME: &[u16] = &[
    b'R' as u16, b'u' as u16, b's' as u16, b't' as u16, b'P' as u16, b'l' as u16, b'a' as u16,
    b'y' as u16, b'V' as u16, b'i' as u16, b'd' as u16, b'e' as u16, b'o' as u16, b'H' as u16,
    b'o' as u16, b's' as u16, b't' as u16, 0,
];

fn ensure_class_registered() -> Result<(), VlcError> {
    static REGISTERED: OnceLock<Result<(), u32>> = OnceLock::new();
    let res = REGISTERED.get_or_init(|| unsafe {
        let hinstance = GetModuleHandleW(std::ptr::null());
        let wc = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(video_host_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: std::ptr::null_mut(),
            hCursor: std::ptr::null_mut(),
            hbrBackground: GetStockObject(BLACK_BRUSH) as HBRUSH,
            lpszMenuName: std::ptr::null(),
            lpszClassName: HOST_CLASS_NAME.as_ptr(),
        };
        let atom = RegisterClassW(&wc);
        if atom == 0 {
            let err = GetLastError();
            if err == 1410 { Ok(()) } else { Err(err) }
        } else {
            Ok(())
        }
    });
    res.map_err(|code| VlcError::Win32 {
        op: "RegisterClassW",
        code,
    })
}

fn emit_ptr(ptr: *const HostCallbackState, ev: HostEvent) {
    if ptr.is_null() {
        return;
    }
    let state = unsafe { &*ptr };
    if let HostEvent::MouseMove { x, y } = ev
        && let Ok(mut last) = state.last_mouse.try_lock()
    {
        if *last == (x, y) {
            return;
        }
        *last = (x, y);
    }
    if state.tx.try_send(ev).is_ok() {
        (state.wake)();
    }
}

fn emit(hwnd: HWND, ev: HostEvent) {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const HostCallbackState };
    emit_ptr(ptr, ev);
}

fn key_modifiers() -> (bool, bool, bool) {
    unsafe {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};
        let ctrl = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
        let shift = (GetKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0;
        let alt = (GetKeyState(VK_MENU as i32) as u16 & 0x8000) != 0;
        (ctrl, shift, alt)
    }
}

unsafe extern "system" fn video_host_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => {
            let hdc = wparam as windows_sys::Win32::Graphics::Gdi::HDC;
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            unsafe {
                GetClientRect(hwnd, &mut rc);
                FillRect(hdc, &rc, GetStockObject(BLACK_BRUSH) as HBRUSH);
            }
            1
        }
        WM_PAINT => {
            unsafe {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let hdc = BeginPaint(hwnd, &mut ps);
                if !hdc.is_null() {
                    FillRect(hdc, &ps.rcPaint, GetStockObject(BLACK_BRUSH) as HBRUSH);
                }
                EndPaint(hwnd, &ps);
            }
            0
        }
        WM_LBUTTONDOWN => {
            emit(hwnd, HostEvent::Click);
            0
        }
        WM_LBUTTONDBLCLK => {
            emit(hwnd, HostEvent::DoubleClick);
            0
        }
        WM_RBUTTONUP => {
            let x = (lparam & 0xffff) as i16 as i32;
            let y = ((lparam >> 16) & 0xffff) as i16 as i32;
            emit(hwnd, HostEvent::RightClick { x, y });
            0
        }
        WM_MOUSEMOVE => {
            let x = (lparam & 0xffff) as i16 as i32;
            let y = ((lparam >> 16) & 0xffff) as i16 as i32;
            emit(hwnd, HostEvent::MouseMove { x, y });
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) & 0xffff) as i16;
            let (ctrl, _, _) = key_modifiers();
            emit(hwnd, HostEvent::MouseWheel { delta, ctrl });
            0
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let vk = (wparam & 0xffff) as u16;
            let (ctrl, shift, alt) = key_modifiers();
            emit(hwnd, HostEvent::KeyDown { vk, ctrl, shift, alt });
            if msg == WM_SYSKEYDOWN {
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            } else {
                0
            }
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn parent_subclass_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    uid_subclass: usize,
    ref_data: usize,
) -> LRESULT {
    let st_ptr = ref_data as *const HostCallbackState;

    match msg {
        WM_NCDESTROY => {
            unsafe {
                RemoveWindowSubclass(hwnd, Some(parent_subclass_wndproc), uid_subclass);
                return DefSubclassProc(hwnd, msg, wparam, lparam);
            }
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let vk = (wparam & 0xffff) as u16;
            let (ctrl, shift, alt) = key_modifiers();
            // Never intercept OS window-management shortcuts (Alt+F4, Alt+Tab, Alt+Space).
            let is_os_sys = alt && matches!(vk, 0x73 | 0x09 | 0x20);
            if !is_os_sys {
                emit_ptr(st_ptr, HostEvent::KeyDown { vk, ctrl, shift, alt });
                if msg == WM_SYSKEYDOWN {
                    return 0;
                }
            }
        }
        WM_SYSCHAR => {
            // Suppress Windows beep on handled Alt+<key> shortcuts; keep Alt+Space system menu.
            let ch = (wparam & 0xffff) as u16;
            if ch != 0x20 {
                return 0;
            }
        }
        WM_APPCOMMAND => {
            let cmd = ((lparam >> 16) & 0x0fff) as u16;
            emit_ptr(st_ptr, HostEvent::AppCommand { cmd });
            return 1;
        }
        WM_DROPFILES => {
            let hdrop = wparam as HDROP;
            let count = unsafe { DragQueryFileW(hdrop, 0xFFFF_FFFF, std::ptr::null_mut(), 0) };
            let mut files = Vec::with_capacity(count as usize);
            for i in 0..count {
                let len = unsafe { DragQueryFileW(hdrop, i, std::ptr::null_mut(), 0) };
                if len > 0 {
                    let mut buf = vec![0u16; (len + 1) as usize];
                    unsafe { DragQueryFileW(hdrop, i, buf.as_mut_ptr(), len + 1) };
                    buf.truncate(len as usize);
                    files.push(PathBuf::from(String::from_utf16_lossy(&buf)));
                }
            }
            unsafe { DragFinish(hdrop) };
            if !files.is_empty() {
                emit_ptr(st_ptr, HostEvent::FilesDropped(files));
            }
            return 0;
        }
        WM_COMMAND => {
            let notify = ((wparam >> 16) & 0xffff) as u16;
            let id = (wparam & 0xffff) as u16;
            if notify == THBN_CLICKED {
                emit_ptr(st_ptr, HostEvent::ThumbButton(id));
                return 0;
            }
        }
        WM_RUSTPLAY_TRAY => {
            let sub = (lparam & 0xffff) as u32;
            match sub {
                windows_sys::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP => {
                    emit_ptr(st_ptr, HostEvent::TrayLeftClick);
                }
                windows_sys::Win32::UI::WindowsAndMessaging::WM_LBUTTONDBLCLK => {
                    emit_ptr(st_ptr, HostEvent::TrayDoubleClick);
                }
                windows_sys::Win32::UI::WindowsAndMessaging::WM_RBUTTONUP => {
                    emit_ptr(st_ptr, HostEvent::TrayRightClick);
                }
                _ => {}
            }
            return 0;
        }
        _ => {}
    }

    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

struct SavedWindowState {
    style: isize,
    placement: WINDOWPLACEMENT,
}

pub struct VideoHost {
    parent: HWND,
    child: HWND,
    state_ptr: *mut HostCallbackState,
    saved_fs: Option<SavedWindowState>,
    wallpaper_active: bool,
    subclassed: bool,
}

pub(crate) fn extract_hwnd(handle: &impl HasWindowHandle) -> Result<HWND, VlcError> {
    let wh = handle
        .window_handle()
        .map_err(|_| VlcError::UnsupportedWindowHandle)?;
    match wh.as_raw() {
        RawWindowHandle::Win32(h) => Ok(h.hwnd.get() as HWND),
        _ => Err(VlcError::UnsupportedWindowHandle),
    }
}

fn find_workerw() -> Option<HWND> {
    unsafe {
        let progman_name: Vec<u16> = "Progman\0".encode_utf16().collect();
        let progman = FindWindowW(progman_name.as_ptr(), std::ptr::null());
        if progman.is_null() {
            return None;
        }
        let mut res = 0usize;
        SendMessageTimeoutW(progman, 0x052C, 0, 0, SMTO_NORMAL, 1000, &mut res);

        static FOUND: Mutex<isize> = Mutex::new(0);
        if let Ok(mut g) = FOUND.lock() {
            *g = 0;
        }

        unsafe extern "system" fn enum_cb(top: HWND, _lparam: LPARAM) -> i32 {
            let defview_name: Vec<u16> = "SHELLDLL_DefView\0".encode_utf16().collect();
            let worker_name: Vec<u16> = "WorkerW\0".encode_utf16().collect();
            let dv = unsafe { FindWindowExW(top, std::ptr::null_mut(), defview_name.as_ptr(), std::ptr::null()) };
            if !dv.is_null() {
                let next = unsafe { FindWindowExW(std::ptr::null_mut(), top, worker_name.as_ptr(), std::ptr::null()) };
                if !next.is_null()
                    && let Ok(mut g) = FOUND.lock()
                {
                    *g = next as isize;
                    return 0;
                }
            }
            1
        }
        EnumWindows(Some(enum_cb), 0);
        let raw = FOUND.lock().ok().map(|g| *g).unwrap_or(0);
        if raw != 0 {
            Some(raw as HWND)
        } else {
            None
        }
    }
}

impl VideoHost {
    pub fn new(
        parent_window: &impl HasWindowHandle,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<(Self, Receiver<HostEvent>), VlcError> {
        ensure_class_registered()?;
        let parent = extract_hwnd(parent_window)?;

        unsafe {
            // Slint's winit backend creates every Windows window with `with_transparent(true)`,
            // which calls `DwmEnableBlurBehindWindow` with an empty region. Under DWM, GDI
            // `BLACK_BRUSH` pixels (alpha 0x00) in the video host pillarbox become fully
            // transparent glass exposing windows behind RustPlay. Disable blur-behind on the
            // opaque main window so the entire client area and child video host composite solidly.
            let bb = DWM_BLURBEHIND {
                dwFlags: DWM_BB_ENABLE,
                fEnable: 0,
                hRgnBlur: std::ptr::null_mut(),
                fTransitionOnMaximized: 0,
            };
            let _ = DwmEnableBlurBehindWindow(parent, &bb);

            let style = GetWindowLongPtrW(parent, GWL_STYLE);
            if (style & WS_CLIPCHILDREN as isize) == 0 {
                SetWindowLongPtrW(parent, GWL_STYLE, style | WS_CLIPCHILDREN as isize);
                SetWindowPos(
                    parent,
                    std::ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
        }

        let child = unsafe {
            let hinstance = GetModuleHandleW(std::ptr::null());
            CreateWindowExW(
                0,
                HOST_CLASS_NAME.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
                0,
                0,
                1,
                1,
                parent,
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            )
        };
        if child.is_null() {
            return Err(VlcError::Win32 {
                op: "CreateWindowExW",
                code: unsafe { GetLastError() },
            });
        }

        let (tx, rx) = bounded(256);
        let state_ptr = Box::into_raw(Box::new(HostCallbackState {
            tx,
            wake: Arc::new(wake),
            last_mouse: Mutex::new((-1, -1)),
        }));
        unsafe {
            SetWindowLongPtrW(child, GWLP_USERDATA, state_ptr as isize);
            DragAcceptFiles(parent, 1);
        }

        // Use comctl32 SetWindowSubclass so our teardown never corrupts accesskit_windows' GWLP_WNDPROC.
        let subclassed = unsafe {
            SetWindowSubclass(
                parent,
                Some(parent_subclass_wndproc),
                SUBCLASS_ID,
                state_ptr as usize,
            ) != 0
        };

        Ok((
            Self {
                parent,
                child,
                state_ptr,
                saved_fs: None,
                wallpaper_active: false,
                subclassed,
            },
            rx,
        ))
    }

    pub fn hwnd(&self) -> *mut c_void {
        self.child
    }

    pub fn parent_hwnd_raw(&self) -> isize {
        self.parent as isize
    }

    pub fn dpi_scale(&self) -> f32 {
        let dpi = unsafe { GetDpiForWindow(self.parent) };
        if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 }
    }

    pub fn parent_client_size(&self) -> (i32, i32) {
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        unsafe {
            GetClientRect(self.parent, &mut rc);
        }
        ((rc.right - rc.left).max(0), (rc.bottom - rc.top).max(0))
    }

    pub fn set_bounds(&self, x: i32, y: i32, w: i32, h: i32, visible: bool) {
        if self.wallpaper_active {
            return;
        }
        unsafe {
            ShowWindow(self.child, if visible { SW_SHOW } else { SW_HIDE });
            if visible {
                SetWindowPos(
                    self.child,
                    HWND_TOP,
                    x,
                    y,
                    w.max(1),
                    h.max(1),
                    SWP_NOACTIVATE,
                );
            }
        }
    }

    pub fn set_window_title(&self, title: &str) {
        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            SetWindowTextW(self.parent, wide.as_ptr());
        }
    }

    pub fn set_titlebar_dark(&self, dark: bool) {
        let val: i32 = i32::from(dark);
        unsafe {
            let _ = DwmSetWindowAttribute(
                self.parent,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                (&val as *const i32).cast(),
                std::mem::size_of::<i32>() as u32,
            );
        }
    }

    pub fn set_window_titlebar_dark(window: &impl HasWindowHandle, dark: bool) {
        if let Ok(hwnd) = extract_hwnd(window) {
            let val: i32 = i32::from(dark);
            unsafe {
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                    (&val as *const i32).cast(),
                    std::mem::size_of::<i32>() as u32,
                );
            }
        }
    }

    pub fn set_always_on_top(&self, on_top: bool) {
        let insert = if on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
        unsafe {
            SetWindowPos(
                self.parent,
                insert,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn is_minimized(&self) -> bool {
        unsafe { IsIconic(self.parent) != 0 }
    }

    pub fn is_maximized(&self) -> bool {
        unsafe { IsZoomed(self.parent) != 0 }
    }

    pub fn hide_parent(&self) {
        unsafe { ShowWindow(self.parent, SW_HIDE) };
    }

    pub fn restore_and_focus(&self) {
        unsafe {
            ShowWindow(self.parent, SW_SHOW);
            ShowWindow(self.parent, SW_RESTORE);
            SetForegroundWindow(self.parent);
        }
    }

    pub fn set_client_size(&self, w_px: i32, h_px: i32) {
        if self.is_fullscreen() || self.is_maximized() || self.is_minimized() {
            return;
        }
        unsafe {
            let mut wr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            let mut cr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect(self.parent, &mut wr);
            GetClientRect(self.parent, &mut cr);
            let border_w = (wr.right - wr.left) - (cr.right - cr.left);
            let border_h = (wr.bottom - wr.top) - (cr.bottom - cr.top);
            SetWindowPos(
                self.parent,
                std::ptr::null_mut(),
                0,
                0,
                (w_px + border_w).max(320),
                (h_px + border_h).max(200),
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    pub fn is_fullscreen(&self) -> bool {
        self.saved_fs.is_some()
    }

    pub fn is_wallpaper(&self) -> bool {
        self.wallpaper_active
    }

    pub fn set_wallpaper_mode(&mut self, enable: bool) -> Result<(), VlcError> {
        if enable && !self.wallpaper_active {
            let Some(worker) = find_workerw() else {
                return Err(VlcError::OperationFailed {
                    op: "FindWorkerW",
                    detail: "Windows desktop WorkerW host not available on this shell build".to_owned(),
                });
            };
            unsafe {
                let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                GetClientRect(worker, &mut rc);
                SetParent(self.child, worker);
                ShowWindow(self.child, SW_SHOW);
                SetWindowPos(
                    self.child,
                    HWND_TOP,
                    0,
                    0,
                    (rc.right - rc.left).max(1),
                    (rc.bottom - rc.top).max(1),
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
            self.wallpaper_active = true;
        } else if !enable && self.wallpaper_active {
            unsafe {
                SetParent(self.child, self.parent);
            }
            self.wallpaper_active = false;
        }
        Ok(())
    }

    pub fn set_fullscreen(&mut self, enable: bool) -> Result<(), VlcError> {
        if enable && self.saved_fs.is_none() {
            unsafe {
                let style = GetWindowLongPtrW(self.parent, GWL_STYLE);
                let mut placement: WINDOWPLACEMENT = std::mem::zeroed();
                placement.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
                GetWindowPlacement(self.parent, &mut placement);

                let monitor = MonitorFromWindow(self.parent, MONITOR_DEFAULTTONEAREST);
                let mut mi: MONITORINFO = std::mem::zeroed();
                mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                if GetMonitorInfoW(monitor, &mut mi) == 0 {
                    return Err(VlcError::Win32 {
                        op: "GetMonitorInfoW",
                        code: GetLastError(),
                    });
                }

                let rc = mi.rcMonitor;
                let new_style =
                    (style & !(0x00CF_0000isize)) | (WS_POPUP as isize) | (WS_CLIPCHILDREN as isize);
                SetWindowLongPtrW(self.parent, GWL_STYLE, new_style);
                SetWindowPos(
                    self.parent,
                    HWND_TOP,
                    rc.left,
                    rc.top,
                    rc.right - rc.left,
                    rc.bottom - rc.top,
                    SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
                self.saved_fs = Some(SavedWindowState { style, placement });
            }
        } else if !enable
            && let Some(saved) = self.saved_fs.take()
        {
            unsafe {
                SetWindowLongPtrW(self.parent, GWL_STYLE, saved.style);
                SetWindowPlacement(self.parent, &saved.placement);
                SetWindowPos(
                    self.parent,
                    std::ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
            }
        }
        Ok(())
    }

    pub fn position_overlay(
        &self,
        overlay_window: &impl HasWindowHandle,
        width_px: i32,
        height_px: i32,
        bottom_margin_px: i32,
        full_width: bool,
        visible: bool,
    ) -> Result<(), VlcError> {
        let ov_hwnd = extract_hwnd(overlay_window)?;
        unsafe {
            // Make overlay owned by main window so Alt-Tab & Z-order stay coherent.
            SetWindowLongPtrW(ov_hwnd, GWLP_HWNDPARENT, self.parent as isize);
            let ex = GetWindowLongPtrW(ov_hwnd, GWL_EXSTYLE);
            let want = ex | (WS_EX_TOOLWINDOW as isize) | (WS_EX_NOACTIVATE as isize);
            if want != ex {
                SetWindowLongPtrW(ov_hwnd, GWL_EXSTYLE, want);
            }
            if !visible {
                ShowWindow(ov_hwnd, SW_HIDE);
                return Ok(());
            }
            let monitor = MonitorFromWindow(self.parent, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(monitor, &mut mi);
            let rc = mi.rcMonitor;
            let mw = rc.right - rc.left;
            let w = if full_width {
                (mw - 16).max(320)
            } else {
                width_px.min(mw - 24).max(320)
            };
            let x = rc.left + (mw - w) / 2;
            let y = rc.bottom - height_px - bottom_margin_px;
            SetWindowPos(
                ov_hwnd,
                HWND_TOPMOST,
                x,
                y,
                w,
                height_px,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        Ok(())
    }

    /// Positions a borderless popup menu owned by the main window at client-relative coordinates.
    pub fn position_popup(
        &self,
        popup_window: &impl HasWindowHandle,
        client_x: i32,
        client_y: i32,
        width_px: i32,
        height_px: i32,
        visible: bool,
    ) -> Result<(), VlcError> {
        let hwnd = extract_hwnd(popup_window)?;
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, self.parent as isize);
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let want = ex | (WS_EX_TOOLWINDOW as isize);
            if want != ex {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, want);
            }
            if !visible {
                ShowWindow(hwnd, SW_HIDE);
                return Ok(());
            }
            let mut pt = windows_sys::Win32::Foundation::POINT {
                x: client_x,
                y: client_y,
            };
            windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.parent, &mut pt);
            let monitor = MonitorFromWindow(self.parent, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            let (pw, ph) = (width_px.max(180), height_px.max(40));
            let (sx, sy) = if GetMonitorInfoW(monitor, &mut mi) != 0 {
                let rc = mi.rcWork;
                (
                    pt.x.clamp(rc.left, (rc.right - pw).max(rc.left)),
                    pt.y.clamp(rc.top, (rc.bottom - ph).max(rc.top)),
                )
            } else {
                (pt.x, pt.y)
            };
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                sx,
                sy,
                pw,
                ph,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        Ok(())
    }

    /// Ensures a modal dialog window is owned by the main window so Z-order stays above video HWND.
    pub fn attach_owned_dialog(&self, dialog_window: &impl HasWindowHandle) -> Result<(), VlcError> {
        let hwnd = extract_hwnd(dialog_window)?;
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, self.parent as isize);
            SetWindowPos(
                hwnd,
                HWND_TOP,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
        }
        Ok(())
    }
}

impl Drop for VideoHost {
    fn drop(&mut self) {
        if self.wallpaper_active {
            unsafe { SetParent(self.child, self.parent) };
        }
        if self.subclassed {
            unsafe {
                RemoveWindowSubclass(self.parent, Some(parent_subclass_wndproc), SUBCLASS_ID);
            }
        }
        unsafe {
            SetWindowLongPtrW(self.child, GWLP_USERDATA, 0);
            DestroyWindow(self.child);
            drop(Box::from_raw(self.state_ptr));
        }
    }
}
