use thiserror::Error;

#[derive(Debug, Error)]
pub enum VlcError {
    #[error("failed to create libVLC instance: {0}")]
    InstanceCreate(String),
    #[error("failed to create media from {0}: {1}")]
    MediaCreate(String, String),
    #[error("failed to create media player")]
    PlayerCreate,
    #[error("libVLC operation failed ({op}): {detail}")]
    OperationFailed { op: &'static str, detail: String },
    #[error("string contains interior NUL byte")]
    InteriorNul(#[from] std::ffi::NulError),
    #[error("unsupported window handle")]
    UnsupportedWindowHandle,
    #[error("Win32 error in {op}: code {code}")]
    Win32 { op: &'static str, code: u32 },
}

pub(crate) fn last_errmsg() -> String {
    // SAFETY: libvlc_errmsg returns either NULL or a thread-local NUL-terminated UTF-8 string.
    unsafe {
        let p = libvlc_sys_local::libvlc_errmsg();
        if p.is_null() {
            "unknown libVLC error".to_owned()
        } else {
            std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}
