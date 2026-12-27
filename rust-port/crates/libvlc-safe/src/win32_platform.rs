//! Windows platform integrations kept inside `libvlc-safe` so UI/core crates contain zero `unsafe`:
//! tray icon, ITaskbarList3 thumbnail buttons, named-pipe single-instance IPC, clipboard,
//! optical drives, Jump List recent docs, and HKCU per-user file associations (`RustPlay.*`).

use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::{CloseHandle, HWND, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, GetDriveTypeW, GetLogicalDrives, OPEN_EXISTING,
    PIPE_ACCESS_INBOUND, ReadFile, WriteFile,
};
use windows_sys::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_TYPE_BYTE,
    PIPE_WAIT,
};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegSetValueExW,
};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    SHAddToRecentDocs, SHARD_PATHW, SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify,
    Shell_NotifyIconW, ShellExecuteW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{IDI_APPLICATION, LoadIconW, SW_SHOWNORMAL};

use crate::error::VlcError;
use crate::win32_host::{THUMB_BTN_NEXT, THUMB_BTN_PLAY_PAUSE, THUMB_BTN_PREV, WM_RUSTPLAY_TRAY};

const CF_UNICODETEXT: u32 = 13;
const GENERIC_WRITE_ACCESS: u32 = 0x4000_0000;
const DRIVE_CDROM: u32 = 5;
const PIPE_NAME: &str = r"\\.\pipe\RustPlaySingleInstance";

// --- Clipboard ---
pub fn clipboard_get_text() -> Option<String> {
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let mut out = None;
        let handle = GetClipboardData(CF_UNICODETEXT);
        if !handle.is_null() {
            let ptr = GlobalLock(handle) as *const u16;
            if !ptr.is_null() {
                let mut len = 0usize;
                while *ptr.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(ptr, len);
                out = Some(String::from_utf16_lossy(slice));
                GlobalUnlock(handle);
            }
        }
        CloseClipboard();
        out
    }
}

pub fn clipboard_set_text(text: &str) -> bool {
    let utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = utf16.len() * 2;
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }
        EmptyClipboard();
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if mem.is_null() {
            CloseClipboard();
            return false;
        }
        let dst = GlobalLock(mem) as *mut u16;
        if dst.is_null() {
            CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(utf16.as_ptr(), dst, utf16.len());
        GlobalUnlock(mem);
        let ok = !SetClipboardData(CF_UNICODETEXT, mem).is_null();
        CloseClipboard();
        ok
    }
}

// --- Optical drives ---
pub fn list_optical_drives() -> Vec<String> {
    let mask = unsafe { GetLogicalDrives() };
    let mut out = Vec::new();
    for i in 0..26u8 {
        if (mask & (1 << i)) != 0 {
            let letter = (b'A' + i) as char;
            let root = format!("{letter}:\\");
            let wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();
            if unsafe { GetDriveTypeW(wide.as_ptr()) } == DRIVE_CDROM {
                out.push(format!("{letter}:"));
            }
        }
    }
    out
}

// --- Windows Jump List / Recent Docs ---
pub fn add_to_recent_docs(path: &Path) {
    if !path.is_file() {
        return;
    }
    let wide: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        SHAddToRecentDocs(SHARD_PATHW as u32, wide.as_ptr().cast());
    }
}

// --- Per-user HKCU file associations (RustPlay.* — NEVER VLC.*) ---
fn set_reg_sz(subkey: &str, value_name: Option<&str>, data: &str) -> Result<(), VlcError> {
    let key_w: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let val_w: Option<Vec<u16>> =
        value_name.map(|n| n.encode_utf16().chain(std::iter::once(0)).collect());
    let data_w: Vec<u16> = data.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut hkey: HKEY = std::ptr::null_mut();
        let rc = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key_w.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_WRITE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        );
        if rc != 0 {
            return Err(VlcError::Win32 {
                op: "RegCreateKeyExW",
                code: rc,
            });
        }
        let byte_len = (data_w.len() * 2) as u32;
        let rc2 = RegSetValueExW(
            hkey,
            val_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
            0,
            REG_SZ,
            data_w.as_ptr().cast(),
            byte_len,
        );
        RegCloseKey(hkey);
        if rc2 != 0 {
            return Err(VlcError::Win32 {
                op: "RegSetValueExW",
                code: rc2,
            });
        }
    }
    Ok(())
}

pub fn register_file_associations(exe_path: &Path, extensions: &[&str]) -> Result<usize, VlcError> {
    let exe_str = exe_path.to_string_lossy();
    let app_key = r"Software\Classes\Applications\rustplay.exe";
    let cap_key = r"Software\RustPlay\Capabilities";
    set_reg_sz(app_key, Some("FriendlyAppName"), "RustPlay")?;
    set_reg_sz(&format!(r"{app_key}\DefaultIcon"), None, &format!("\"{exe_str}\",0"))?;
    set_reg_sz(
        &format!(r"{app_key}\shell\open\command"),
        None,
        &format!("\"{exe_str}\" \"%1\""),
    )?;
    set_reg_sz(cap_key, Some("ApplicationName"), "RustPlay")?;
    set_reg_sz(cap_key, Some("ApplicationDescription"), "RustPlay Media Player")?;
    set_reg_sz(r"Software\RegisteredApplications", Some("RustPlay"), cap_key)?;

    // Folder context menu: "Play folder with RustPlay"
    let dir_verb = r"Software\Classes\Directory\shell\PlayWithRustPlay";
    set_reg_sz(dir_verb, None, "Play folder with RustPlay")?;
    set_reg_sz(dir_verb, Some("Icon"), &format!("\"{exe_str}\",0"))?;
    set_reg_sz(&format!(r"{dir_verb}\command"), None, &format!("\"{exe_str}\" \"%1\""))?;

    let mut registered = 0usize;
    for ext in extensions {
        let ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
        if ext.is_empty() {
            continue;
        }
        let prog_id = format!("RustPlay.{ext}");
        let base = format!(r"Software\Classes\{prog_id}");
        set_reg_sz(&base, None, &format!("RustPlay Media ({})", ext.to_uppercase()))?;
        set_reg_sz(&format!(r"{base}\DefaultIcon"), None, &format!("\"{exe_str}\",0"))?;
        set_reg_sz(
            &format!(r"{base}\shell\open\command"),
            None,
            &format!("\"{exe_str}\" \"%1\""),
        )?;
        set_reg_sz(
            &format!(r"Software\Classes\.{ext}\OpenWithProgids"),
            Some(&prog_id),
            "",
        )?;
        set_reg_sz(&format!(r"{app_key}\SupportedTypes"), Some(&format!(".{ext}")), "")?;
        set_reg_sz(&format!(r"{cap_key}\FileAssociations"), Some(&format!(".{ext}")), &prog_id)?;
        let verb = format!(r"Software\Classes\SystemFileAssociations\.{ext}\shell\PlayWithRustPlay");
        set_reg_sz(&verb, None, "Play with RustPlay")?;
        set_reg_sz(&verb, Some("Icon"), &format!("\"{exe_str}\",0"))?;
        set_reg_sz(&format!(r"{verb}\command"), None, &format!("\"{exe_str}\" \"%1\""))?;
        registered += 1;
    }
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null());
    }
    Ok(registered)
}

pub fn open_default_apps_settings() {
    let op: Vec<u16> = "open\0".encode_utf16().collect();
    let target: Vec<u16> = "ms-settings:defaultapps\0".encode_utf16().collect();
    unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

// --- System Tray Icon ---
pub struct TrayIcon {
    hwnd: HWND,
    id: u32,
}

impl TrayIcon {
    pub fn new(hwnd_raw: isize, tooltip: &str) -> Result<Self, VlcError> {
        let hwnd = hwnd_raw as HWND;
        let id = 1u32;
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = id;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_RUSTPLAY_TRAY;
        nid.hIcon = unsafe {
            let hmod = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
            let app_icon = LoadIconW(hmod, std::ptr::without_provenance::<u16>(1));
            if !app_icon.is_null() {
                app_icon
            } else {
                LoadIconW(std::ptr::null_mut(), IDI_APPLICATION)
            }
        };
        write_wide_buf(&mut nid.szTip, tooltip);
        let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &nid) };
        if ok == 0 {
            return Err(VlcError::OperationFailed {
                op: "Shell_NotifyIconW(NIM_ADD)",
                detail: "failed to add tray icon".to_owned(),
            });
        }
        Ok(Self { hwnd, id })
    }

    pub fn notify(&self, title: &str, body: &str) {
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = self.id;
        nid.uFlags = NIF_INFO;
        write_wide_buf(&mut nid.szInfoTitle, title);
        write_wide_buf(&mut nid.szInfo, body);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = self.id;
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &nid);
        }
    }
}

fn write_wide_buf(dst: &mut [u16], text: &str) {
    let mut i = 0;
    for ch in text.encode_utf16() {
        if i + 1 >= dst.len() {
            break;
        }
        dst[i] = ch;
        i += 1;
    }
    if !dst.is_empty() {
        dst[i] = 0;
    }
}

// --- Windows Taskbar Thumbnail Buttons (ITaskbarList3 COM, verified against shobjidl.h) ---
#[repr(C)]
struct ThumbButton {
    dw_mask: u32,
    i_id: u32,
    i_bitmap: u32,
    h_icon: *mut c_void,
    sz_tip: [u16; 260],
    dw_flags: u32,
}

const THB_TOOLTIP: u32 = 0x4;
const THB_FLAGS: u32 = 0x8;
const THBF_ENABLED: u32 = 0x0;
const THBF_HIDDEN: u32 = 0x8;

#[repr(C)]
struct ITaskbarList3Vtbl {
    query_interface: usize,
    add_ref: usize,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    hr_init: unsafe extern "system" fn(*mut c_void) -> i32,
    add_tab: usize,
    delete_tab: usize,
    activate_tab: usize,
    set_active_alt: usize,
    mark_fullscreen_window: usize,
    set_progress_value: usize,
    set_progress_state: usize,
    register_tab: usize,
    unregister_tab: usize,
    set_tab_order: usize,
    set_tab_active: usize,
    thumb_bar_add_buttons:
        unsafe extern "system" fn(*mut c_void, HWND, u32, *const ThumbButton) -> i32,
    thumb_bar_update_buttons:
        unsafe extern "system" fn(*mut c_void, HWND, u32, *const ThumbButton) -> i32,
    thumb_bar_set_image_list: usize,
    set_overlay_icon: usize,
    set_thumbnail_tooltip: usize,
    set_thumbnail_clip: usize,
}

#[repr(C)]
struct ITaskbarList3 {
    lp_vtbl: *const ITaskbarList3Vtbl,
}

const CLSID_TASKBAR_LIST: GUID = GUID {
    data1: 0x56fd_f344,
    data2: 0xfd6d,
    data3: 0x11d0,
    data4: [0x95, 0x8a, 0x00, 0x60, 0x97, 0xc9, 0xa0, 0x90],
};
const IID_ITASKBAR_LIST3: GUID = GUID {
    data1: 0xea1a_fb91,
    data2: 0x9e28,
    data3: 0x4b86,
    data4: [0x90, 0xe9, 0x9e, 0x9f, 0x8a, 0x5e, 0xef, 0xaf],
};

pub struct TaskbarThumbs {
    hwnd: HWND,
    obj: *mut ITaskbarList3,
}

impl TaskbarThumbs {
    pub fn new(hwnd_raw: isize) -> Option<Self> {
        unsafe {
            let _ = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
            let mut obj_ptr: *mut c_void = std::ptr::null_mut();
            let hr = CoCreateInstance(
                &CLSID_TASKBAR_LIST,
                std::ptr::null_mut(),
                CLSCTX_INPROC_SERVER,
                &IID_ITASKBAR_LIST3,
                &mut obj_ptr,
            );
            if hr < 0 || obj_ptr.is_null() {
                return None;
            }
            let obj = obj_ptr as *mut ITaskbarList3;
            let vtbl = &*(*obj).lp_vtbl;
            if (vtbl.hr_init)(obj_ptr) < 0 {
                (vtbl.release)(obj_ptr);
                return None;
            }
            let hwnd = hwnd_raw as HWND;
            let btns = [
                make_thumb_btn(THUMB_BTN_PREV, "Previous", false),
                make_thumb_btn(THUMB_BTN_PLAY_PAUSE, "Play/Pause", true),
                make_thumb_btn(THUMB_BTN_NEXT, "Next", false),
            ];
            let _ = (vtbl.thumb_bar_add_buttons)(obj_ptr, hwnd, 3, btns.as_ptr());
            Some(Self { hwnd, obj })
        }
    }

    pub fn update(&self, show_prev_next: bool, is_playing: bool) {
        let btns = [
            make_thumb_btn(THUMB_BTN_PREV, "Previous", show_prev_next),
            make_thumb_btn(
                THUMB_BTN_PLAY_PAUSE,
                if is_playing { "Pause" } else { "Play" },
                true,
            ),
            make_thumb_btn(THUMB_BTN_NEXT, "Next", show_prev_next),
        ];
        unsafe {
            let vtbl = &*(*self.obj).lp_vtbl;
            let _ = (vtbl.thumb_bar_update_buttons)(self.obj.cast(), self.hwnd, 3, btns.as_ptr());
        }
    }
}

impl Drop for TaskbarThumbs {
    fn drop(&mut self) {
        unsafe {
            let vtbl = &*(*self.obj).lp_vtbl;
            (vtbl.release)(self.obj.cast());
        }
    }
}

fn make_thumb_btn(id: u16, tip: &str, visible: bool) -> ThumbButton {
    let mut b = ThumbButton {
        dw_mask: THB_TOOLTIP | THB_FLAGS,
        i_id: u32::from(id),
        i_bitmap: 0,
        h_icon: std::ptr::null_mut(),
        sz_tip: [0u16; 260],
        dw_flags: if visible { THBF_ENABLED } else { THBF_HIDDEN },
    };
    write_wide_buf(&mut b.sz_tip, tip);
    b
}

// --- Named-pipe Single-Instance IPC ---
pub fn ipc_send_to_existing(payload: &str) -> bool {
    let name_w: Vec<u16> = PIPE_NAME.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let h = CreateFileW(
            name_w.as_ptr(),
            GENERIC_WRITE_ACCESS,
            0,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            return false;
        }
        let bytes = payload.as_bytes();
        let mut written = 0u32;
        let ok = WriteFile(h, bytes.as_ptr().cast(), bytes.len() as u32, &mut written, std::ptr::null_mut()) != 0;
        CloseHandle(h);
        ok
    }
}

pub struct IpcServer {
    stop: Arc<AtomicBool>,
}

impl IpcServer {
    pub fn start(on_message: impl Fn(String) + Send + 'static) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        thread::spawn(move || {
            let name_w: Vec<u16> = PIPE_NAME.encode_utf16().chain(std::iter::once(0)).collect();
            while !stop_bg.load(Ordering::Relaxed) {
                let h = unsafe {
                    CreateNamedPipeW(
                        name_w.as_ptr(),
                        PIPE_ACCESS_INBOUND,
                        PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                        1,
                        0,
                        8192,
                        0,
                        std::ptr::null(),
                    )
                };
                if h == INVALID_HANDLE_VALUE {
                    break;
                }
                let connected = unsafe { ConnectNamedPipe(h, std::ptr::null_mut()) } != 0;
                if stop_bg.load(Ordering::Relaxed) {
                    unsafe { CloseHandle(h) };
                    break;
                }
                if connected {
                    let mut buf = vec![0u8; 8192];
                    let mut read_n = 0u32;
                    let ok = unsafe {
                        ReadFile(
                            h,
                            buf.as_mut_ptr().cast(),
                            buf.len() as u32,
                            &mut read_n,
                            std::ptr::null_mut(),
                        )
                    } != 0;
                    if ok && read_n > 0 {
                        buf.truncate(read_n as usize);
                        let msg = String::from_utf8_lossy(&buf).into_owned();
                        if !msg.is_empty() {
                            on_message(msg);
                        }
                    }
                }
                unsafe {
                    DisconnectNamedPipe(h);
                    CloseHandle(h);
                }
            }
        });
        Self { stop }
    }
}

impl Drop for IpcServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // Unblock ConnectNamedPipe if waiting.
        let _ = ipc_send_to_existing("");
    }
}
