//! Safe wrapper for hosting libVLC video in a native Win32 child HWND inside a Slint window.
//! All `unsafe` Win32 calls live in `libvlc-safe` so UI/core crates stay `#![forbid(unsafe_code)]`.

use std::ffi::c_void;
use std::sync::{Arc, OnceLock};

use crossbeam_channel::{Receiver, Sender, bounded};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BLACK_BRUSH, FillRect, GetMonitorInfoW, GetStockObject, HBRUSH, MONITOR_DEFAULTTONEAREST,
    MONITORINFO, MonitorFromWindow,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CS_DBLCLKS, CreateWindowExW, DefWindowProcW, DestroyWindow, GWL_EXSTYLE, GWL_STYLE,
    GWLP_USERDATA, GetClientRect, GetWindowLongPtrW, GetWindowPlacement, HWND_TOP, HWND_TOPMOST,
    RegisterClassW, SW_HIDE, SW_SHOW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SWP_SHOWWINDOW, SetWindowLongPtrW, SetWindowPlacement, SetWindowPos, ShowWindow,
    WINDOWPLACEMENT, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_RBUTTONUP, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE,
};

use crate::error::VlcError;

#[derive(Debug, Clone, Copy)]
pub enum HostEvent {
    Click,
    DoubleClick,
    RightClick { x: i32, y: i32 },
    MouseMove { x: i32, y: i32 },
    MouseWheel { delta: i16 },
    KeyDown { vk: u16 },
}

struct HostCallbackState {
    tx: Sender<HostEvent>,
    wake: Arc<dyn Fn() + Send + Sync>,
    last_mouse: std::sync::Mutex<(i32, i32)>,
}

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
            // ERROR_CLASS_ALREADY_EXISTS = 1410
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

fn emit(hwnd: HWND, ev: HostEvent) {
    // SAFETY: GWLP_USERDATA is set after CreateWindowExW and cleared before DestroyWindow.
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const HostCallbackState };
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
            emit(hwnd, HostEvent::MouseWheel { delta });
            0
        }
        WM_KEYDOWN => {
            let vk = (wparam & 0xffff) as u16;
            emit(hwnd, HostEvent::KeyDown { vk });
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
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
}

fn extract_hwnd(handle: &impl HasWindowHandle) -> Result<HWND, VlcError> {
    let wh = handle
        .window_handle()
        .map_err(|_| VlcError::UnsupportedWindowHandle)?;
    match wh.as_raw() {
        RawWindowHandle::Win32(h) => Ok(h.hwnd.get() as HWND),
        _ => Err(VlcError::UnsupportedWindowHandle),
    }
}

impl VideoHost {
    pub fn new(
        parent_window: &impl HasWindowHandle,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<(Self, Receiver<HostEvent>), VlcError> {
        ensure_class_registered()?;
        let parent = extract_hwnd(parent_window)?;

        // Ensure parent clips children so Slint repaints never paint over the child HWND.
        unsafe {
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

        let (tx, rx) = bounded(128);
        let state_ptr = Box::into_raw(Box::new(HostCallbackState {
            tx,
            wake: Arc::new(wake),
            last_mouse: std::sync::Mutex::new((-1, -1)),
        }));
        unsafe {
            SetWindowLongPtrW(child, GWLP_USERDATA, state_ptr as isize);
        }

        Ok((
            Self {
                parent,
                child,
                state_ptr,
                saved_fs: None,
            },
            rx,
        ))
    }

    pub fn hwnd(&self) -> *mut c_void {
        self.child as *mut c_void
    }

    pub fn dpi_scale(&self) -> f32 {
        let dpi = unsafe { GetDpiForWindow(self.parent) };
        if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 }
    }

    /// Client area of parent window in physical pixels `(width, height)`.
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

    pub fn is_fullscreen(&self) -> bool {
        self.saved_fs.is_some()
    }

    /// Switches the parent window between bordered overlapped mode and borderless monitor fullscreen.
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
                let new_style = (style & !(0x00CF_0000isize)) | (WS_POPUP as isize) | (WS_CLIPCHILDREN as isize);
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

    /// Positions a separate borderless Slint overlay window (fullscreen controller) above the video HWND.
    pub fn position_overlay(
        &self,
        overlay_window: &impl HasWindowHandle,
        width_px: i32,
        height_px: i32,
        bottom_margin_px: i32,
        visible: bool,
    ) -> Result<(), VlcError> {
        let ov_hwnd = extract_hwnd(overlay_window)?;
        unsafe {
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
            let w = width_px.min(mw - 24).max(320);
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
}

impl Drop for VideoHost {
    fn drop(&mut self) {
        unsafe {
            SetWindowLongPtrW(self.child, GWLP_USERDATA, 0);
            DestroyWindow(self.child);
            drop(Box::from_raw(self.state_ptr));
        }
    }
}
