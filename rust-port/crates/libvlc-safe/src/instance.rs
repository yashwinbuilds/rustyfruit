use std::ffi::{CStr, CString, c_void};
use std::ptr::NonNull;
use std::sync::{Arc, Mutex};

use crossbeam_channel::{Receiver, Sender, bounded};

use crate::error::{VlcError, last_errmsg};

#[derive(Debug, Clone)]
pub struct ModuleDescription {
    pub name: String,
    pub short_name: String,
    pub long_name: String,
    pub help: String,
}

#[derive(Debug, Clone)]
pub struct DiscovererInfo {
    pub name: String,
    pub long_name: String,
    pub category: u32,
}

#[derive(Debug, Clone)]
pub struct RendererDiscovererInfo {
    pub name: String,
    pub long_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Notice,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub level: LogLevel,
    pub module: String,
    pub file: String,
    pub line: u32,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogQuestionType {
    Normal,
    Warning,
    Critical,
}

#[derive(Debug, Clone)]
pub enum DialogEvent {
    Error {
        title: String,
        text: String,
    },
    Login {
        id: usize,
        title: String,
        text: String,
        default_username: String,
        ask_store: bool,
    },
    Question {
        id: usize,
        title: String,
        text: String,
        severity: DialogQuestionType,
        cancel_label: String,
        action1_label: Option<String>,
        action2_label: Option<String>,
    },
    Progress {
        id: usize,
        title: String,
        text: String,
        indeterminate: bool,
        position: f32,
        cancel_label: Option<String>,
    },
    UpdateProgress {
        id: usize,
        position: f32,
        text: String,
    },
    Cancel {
        id: usize,
    },
}

type LogSinkFn = extern "C" fn(*mut c_void, std::ffi::c_int, *const c_void, *const std::ffi::c_char);

#[repr(C)]
struct LogCallbackCtx {
    sink: LogSinkFn,
    tx: Sender<LogEntry>,
    wake: Arc<dyn Fn() + Send + Sync>,
    verbose_wake: Arc<std::sync::atomic::AtomicBool>,
}

extern "C" fn log_sink(
    data: *mut c_void,
    level: std::ffi::c_int,
    ctx: *const c_void,
    msg: *const std::ffi::c_char,
) {
    if data.is_null() || msg.is_null() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let cb_ctx = unsafe { &*(data as *const LogCallbackCtx) };
        let lvl = match level {
            0 => LogLevel::Debug,
            2 => LogLevel::Notice,
            3 => LogLevel::Warning,
            4 => LogLevel::Error,
            _ => LogLevel::Debug,
        };
        let verbose = cb_ctx
            .verbose_wake
            .load(std::sync::atomic::Ordering::Relaxed);
        // Drop high-volume Debug/Notice logs unless the Messages dialog is open,
        // avoiding string allocations and UI-thread wakeups during playback.
        if !verbose && matches!(lvl, LogLevel::Debug | LogLevel::Notice) {
            return;
        }
        let message = unsafe { CStr::from_ptr(msg) }.to_string_lossy().into_owned();
        let mut module = String::new();
        let mut file = String::new();
        let mut line = 0u32;
        if !ctx.is_null() {
            let mut m: *const std::ffi::c_char = std::ptr::null();
            let mut f: *const std::ffi::c_char = std::ptr::null();
            let mut l: std::ffi::c_uint = 0;
            unsafe {
                libvlc_sys_local::libvlc_log_get_context(
                    ctx as *const libvlc_sys_local::libvlc_log_t,
                    &mut m,
                    &mut f,
                    &mut l,
                );
                if !m.is_null() {
                    module = CStr::from_ptr(m).to_string_lossy().into_owned();
                }
                if !f.is_null() {
                    file = CStr::from_ptr(f).to_string_lossy().into_owned();
                }
                line = l;
            }
        }
        if cb_ctx
            .tx
            .try_send(LogEntry {
                level: lvl,
                module,
                file,
                line,
                message,
            })
            .is_ok()
            && verbose
        {
            (cb_ctx.wake)();
        }
    }));
}

struct DialogCallbackCtx {
    tx: Sender<DialogEvent>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

fn cstr_opt(p: *const std::ffi::c_char) -> Option<String> {
    if p.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
    }
}

unsafe extern "C" fn dlg_error(
    data: *mut c_void,
    title: *const std::ffi::c_char,
    text: *const std::ffi::c_char,
) {
    if data.is_null() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let ctx = unsafe { &*(data as *const DialogCallbackCtx) };
        if ctx
            .tx
            .try_send(DialogEvent::Error {
                title: cstr_opt(title).unwrap_or_default(),
                text: cstr_opt(text).unwrap_or_default(),
            })
            .is_ok()
        {
            (ctx.wake)();
        }
    }));
}

unsafe extern "C" fn dlg_login(
    data: *mut c_void,
    id: *mut libvlc_sys_local::libvlc_dialog_id,
    title: *const std::ffi::c_char,
    text: *const std::ffi::c_char,
    default_username: *const std::ffi::c_char,
    ask_store: bool,
) {
    if data.is_null() || id.is_null() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let ctx = unsafe { &*(data as *const DialogCallbackCtx) };
        if ctx
            .tx
            .try_send(DialogEvent::Login {
                id: id as usize,
                title: cstr_opt(title).unwrap_or_default(),
                text: cstr_opt(text).unwrap_or_default(),
                default_username: cstr_opt(default_username).unwrap_or_default(),
                ask_store,
            })
            .is_ok()
        {
            (ctx.wake)();
        }
    }));
}

unsafe extern "C" fn dlg_question(
    data: *mut c_void,
    id: *mut libvlc_sys_local::libvlc_dialog_id,
    title: *const std::ffi::c_char,
    text: *const std::ffi::c_char,
    qtype: libvlc_sys_local::libvlc_dialog_question_type,
    cancel: *const std::ffi::c_char,
    action1: *const std::ffi::c_char,
    action2: *const std::ffi::c_char,
) {
    if data.is_null() || id.is_null() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let ctx = unsafe { &*(data as *const DialogCallbackCtx) };
        let severity = match qtype {
            x if x == libvlc_sys_local::libvlc_dialog_question_type_LIBVLC_DIALOG_QUESTION_WARNING => {
                DialogQuestionType::Warning
            }
            x if x == libvlc_sys_local::libvlc_dialog_question_type_LIBVLC_DIALOG_QUESTION_CRITICAL => {
                DialogQuestionType::Critical
            }
            _ => DialogQuestionType::Normal,
        };
        if ctx
            .tx
            .try_send(DialogEvent::Question {
                id: id as usize,
                title: cstr_opt(title).unwrap_or_default(),
                text: cstr_opt(text).unwrap_or_default(),
                severity,
                cancel_label: cstr_opt(cancel).unwrap_or_else(|| "Cancel".to_owned()),
                action1_label: cstr_opt(action1),
                action2_label: cstr_opt(action2),
            })
            .is_ok()
        {
            (ctx.wake)();
        }
    }));
}

unsafe extern "C" fn dlg_progress(
    data: *mut c_void,
    id: *mut libvlc_sys_local::libvlc_dialog_id,
    title: *const std::ffi::c_char,
    text: *const std::ffi::c_char,
    indeterminate: bool,
    position: f32,
    cancel: *const std::ffi::c_char,
) {
    if data.is_null() || id.is_null() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let ctx = unsafe { &*(data as *const DialogCallbackCtx) };
        if ctx
            .tx
            .try_send(DialogEvent::Progress {
                id: id as usize,
                title: cstr_opt(title).unwrap_or_default(),
                text: cstr_opt(text).unwrap_or_default(),
                indeterminate,
                position,
                cancel_label: cstr_opt(cancel),
            })
            .is_ok()
        {
            (ctx.wake)();
        }
    }));
}

unsafe extern "C" fn dlg_cancel(
    data: *mut c_void,
    id: *mut libvlc_sys_local::libvlc_dialog_id,
) {
    if data.is_null() || id.is_null() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let ctx = unsafe { &*(data as *const DialogCallbackCtx) };
        if ctx.tx.try_send(DialogEvent::Cancel { id: id as usize }).is_ok() {
            (ctx.wake)();
        }
    }));
}

unsafe extern "C" fn dlg_update_progress(
    data: *mut c_void,
    id: *mut libvlc_sys_local::libvlc_dialog_id,
    position: f32,
    text: *const std::ffi::c_char,
) {
    if data.is_null() || id.is_null() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let ctx = unsafe { &*(data as *const DialogCallbackCtx) };
        if ctx
            .tx
            .try_send(DialogEvent::UpdateProgress {
                id: id as usize,
                position,
                text: cstr_opt(text).unwrap_or_default(),
            })
            .is_ok()
        {
            (ctx.wake)();
        }
    }));
}

fn read_module_list(head: *mut libvlc_sys_local::libvlc_module_description_t) -> Vec<ModuleDescription> {
    let mut out = Vec::new();
    if head.is_null() {
        return out;
    }
    unsafe {
        let mut cur = head;
        while !cur.is_null() {
            let item = &*cur;
            out.push(ModuleDescription {
                name: cstr_opt(item.psz_name).unwrap_or_default(),
                short_name: cstr_opt(item.psz_shortname).unwrap_or_default(),
                long_name: cstr_opt(item.psz_longname).unwrap_or_default(),
                help: cstr_opt(item.psz_help).unwrap_or_default(),
            });
            cur = item.p_next;
        }
        libvlc_sys_local::libvlc_module_description_list_release(head);
    }
    out
}

pub struct VlcInstance {
    raw: NonNull<libvlc_sys_local::libvlc_instance_t>,
    log_ctx: Mutex<Option<*mut LogCallbackCtx>>,
    dialog_ctx: Mutex<Option<*mut DialogCallbackCtx>>,
    log_verbose_wake: Arc<std::sync::atomic::AtomicBool>,
}

// SAFETY: libvlc_instance_t is documented thread-safe and refcounted by libVLC.
// Raw callback context pointers are guarded by Mutex and unregistered before free.
unsafe impl Send for VlcInstance {}
unsafe impl Sync for VlcInstance {}

impl VlcInstance {
    pub fn new(args: &[String]) -> Result<Self, VlcError> {
        let c_args: Vec<CString> = args
            .iter()
            .map(|a| CString::new(a.as_str()))
            .collect::<Result<_, _>>()?;
        let ptrs: Vec<*const std::ffi::c_char> = c_args.iter().map(|s| s.as_ptr()).collect();

        // SAFETY: `ptrs` remains valid for the duration of `libvlc_new`, and `argc` matches its length.
        let raw = unsafe {
            libvlc_sys_local::libvlc_new(ptrs.len() as std::ffi::c_int, ptrs.as_ptr())
        };
        NonNull::new(raw)
            .map(|raw| Self {
                raw,
                log_ctx: Mutex::new(None),
                dialog_ctx: Mutex::new(None),
                log_verbose_wake: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            })
            .ok_or_else(|| VlcError::InstanceCreate(last_errmsg()))
    }

    pub fn new_str(args: &[&str]) -> Result<Self, VlcError> {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        Self::new(&owned)
    }

    pub(crate) fn as_ptr(&self) -> *mut libvlc_sys_local::libvlc_instance_t {
        self.raw.as_ptr()
    }

    pub fn version() -> String {
        cstr_opt(unsafe { libvlc_sys_local::libvlc_get_version() }).unwrap_or_default()
    }

    pub fn compiler() -> String {
        cstr_opt(unsafe { libvlc_sys_local::libvlc_get_compiler() }).unwrap_or_default()
    }

    pub fn changeset() -> String {
        cstr_opt(unsafe { libvlc_sys_local::libvlc_get_changeset() }).unwrap_or_default()
    }

    pub fn set_app_id(&self, id: &str, version: &str, icon: &str) -> Result<(), VlcError> {
        let cid = CString::new(id)?;
        let cv = CString::new(version)?;
        let ci = CString::new(icon)?;
        unsafe {
            libvlc_sys_local::libvlc_set_app_id(
                self.raw.as_ptr(),
                cid.as_ptr(),
                cv.as_ptr(),
                ci.as_ptr(),
            );
        }
        Ok(())
    }

    pub fn set_user_agent(&self, name: &str, http: &str) -> Result<(), VlcError> {
        let cn = CString::new(name)?;
        let ch = CString::new(http)?;
        unsafe {
            libvlc_sys_local::libvlc_set_user_agent(self.raw.as_ptr(), cn.as_ptr(), ch.as_ptr());
        }
        Ok(())
    }

    pub fn set_log_verbose_wake(&self, enabled: bool) {
        self.log_verbose_wake
            .store(enabled, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn set_log_callback(
        &self,
        capacity: usize,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Receiver<LogEntry> {
        let (tx, rx) = bounded(capacity.max(64));
        let ptr = Box::into_raw(Box::new(LogCallbackCtx {
            sink: log_sink,
            tx,
            wake: Arc::new(wake),
            verbose_wake: Arc::clone(&self.log_verbose_wake),
        }));
        if let Ok(mut guard) = self.log_ctx.lock() {
            if let Some(old) = guard.take() {
                unsafe {
                    libvlc_sys_local::libvlc_log_unset(self.raw.as_ptr());
                    drop(Box::from_raw(old));
                }
            }
            unsafe {
                libvlc_sys_local::rustplay_install_log_cb(self.raw.as_ptr(), ptr.cast());
            }
            *guard = Some(ptr);
        }
        rx
    }

    pub fn unset_log_callback(&self) {
        if let Ok(mut guard) = self.log_ctx.lock()
            && let Some(old) = guard.take()
        {
            unsafe {
                libvlc_sys_local::libvlc_log_unset(self.raw.as_ptr());
                drop(Box::from_raw(old));
            }
        }
    }

    pub fn set_dialog_callbacks(
        &self,
        capacity: usize,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Receiver<DialogEvent> {
        let (tx, rx) = bounded(capacity.max(32));
        let ptr = Box::into_raw(Box::new(DialogCallbackCtx {
            tx,
            wake: Arc::new(wake),
        }));
        let cbs = libvlc_sys_local::libvlc_dialog_cbs {
            pf_display_error: Some(dlg_error),
            pf_display_login: Some(dlg_login),
            pf_display_question: Some(dlg_question),
            pf_display_progress: Some(dlg_progress),
            pf_cancel: Some(dlg_cancel),
            pf_update_progress: Some(dlg_update_progress),
        };
        if let Ok(mut guard) = self.dialog_ctx.lock() {
            if let Some(old) = guard.take() {
                unsafe {
                    libvlc_sys_local::libvlc_dialog_set_callbacks(
                        self.raw.as_ptr(),
                        std::ptr::null(),
                        std::ptr::null_mut(),
                    );
                    drop(Box::from_raw(old));
                }
            }
            unsafe {
                libvlc_sys_local::libvlc_dialog_set_callbacks(
                    self.raw.as_ptr(),
                    &cbs,
                    ptr.cast(),
                );
            }
            *guard = Some(ptr);
        }
        rx
    }

    pub fn dialog_post_login(id: usize, username: &str, password: &str, store: bool) -> Result<(), VlcError> {
        if id == 0 {
            return Ok(());
        }
        let u = CString::new(username)?;
        let p = CString::new(password)?;
        let rc = unsafe {
            libvlc_sys_local::libvlc_dialog_post_login(
                id as *mut libvlc_sys_local::libvlc_dialog_id,
                u.as_ptr(),
                p.as_ptr(),
                store,
            )
        };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_dialog_post_login",
                detail: last_errmsg(),
            })
        }
    }

    pub fn dialog_post_action(id: usize, action: i32) -> Result<(), VlcError> {
        if id == 0 {
            return Ok(());
        }
        let rc = unsafe {
            libvlc_sys_local::libvlc_dialog_post_action(
                id as *mut libvlc_sys_local::libvlc_dialog_id,
                action,
            )
        };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_dialog_post_action",
                detail: last_errmsg(),
            })
        }
    }

    pub fn dialog_dismiss(id: usize) {
        if id != 0 {
            unsafe {
                libvlc_sys_local::libvlc_dialog_dismiss(
                    id as *mut libvlc_sys_local::libvlc_dialog_id,
                );
            }
        }
    }

    pub fn audio_filters(&self) -> Vec<ModuleDescription> {
        read_module_list(unsafe { libvlc_sys_local::libvlc_audio_filter_list_get(self.raw.as_ptr()) })
    }

    pub fn video_filters(&self) -> Vec<ModuleDescription> {
        read_module_list(unsafe { libvlc_sys_local::libvlc_video_filter_list_get(self.raw.as_ptr()) })
    }

    pub fn media_discoverers(&self, category: u32) -> Vec<DiscovererInfo> {
        let mut list: *mut *mut libvlc_sys_local::libvlc_media_discoverer_description_t =
            std::ptr::null_mut();
        let count = unsafe {
            libvlc_sys_local::libvlc_media_discoverer_list_get(
                self.raw.as_ptr(),
                category as libvlc_sys_local::libvlc_media_discoverer_category_t,
                &mut list,
            )
        };
        let mut out = Vec::new();
        if count > 0 && !list.is_null() {
            unsafe {
                for i in 0..count {
                    let entry = *list.add(i);
                    if !entry.is_null() {
                        out.push(DiscovererInfo {
                            name: cstr_opt((*entry).psz_name).unwrap_or_default(),
                            long_name: cstr_opt((*entry).psz_longname).unwrap_or_default(),
                            category: (*entry).i_cat as u32,
                        });
                    }
                }
                libvlc_sys_local::libvlc_media_discoverer_list_release(list, count);
            }
        }
        out
    }

    pub fn renderer_discoverers(&self) -> Vec<RendererDiscovererInfo> {
        let mut list: *mut *mut libvlc_sys_local::libvlc_rd_description_t = std::ptr::null_mut();
        let count = unsafe {
            libvlc_sys_local::libvlc_renderer_discoverer_list_get(self.raw.as_ptr(), &mut list)
        };
        let mut out = Vec::new();
        if count > 0 && !list.is_null() {
            unsafe {
                for i in 0..count {
                    let entry = *list.add(i);
                    if !entry.is_null() {
                        out.push(RendererDiscovererInfo {
                            name: cstr_opt((*entry).psz_name).unwrap_or_default(),
                            long_name: cstr_opt((*entry).psz_longname).unwrap_or_default(),
                        });
                    }
                }
                libvlc_sys_local::libvlc_renderer_discoverer_list_release(list, count);
            }
        }
        out
    }
}

impl Drop for VlcInstance {
    fn drop(&mut self) {
        self.unset_log_callback();
        if let Ok(mut guard) = self.dialog_ctx.lock()
            && let Some(old) = guard.take()
        {
            unsafe {
                libvlc_sys_local::libvlc_dialog_set_callbacks(
                    self.raw.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                );
                drop(Box::from_raw(old));
            }
        }
        // SAFETY: `self.raw` is a live owned reference released exactly once here.
        unsafe {
            libvlc_sys_local::libvlc_release(self.raw.as_ptr());
        }
    }
}
