use std::ffi::{CStr, CString};
use std::ptr::NonNull;

use crate::error::{VlcError, last_errmsg};

pub struct VlcInstance {
    raw: NonNull<libvlc_sys_local::libvlc_instance_t>,
}

// SAFETY: libvlc_instance_t is documented thread-safe and refcounted by libVLC.
unsafe impl Send for VlcInstance {}
unsafe impl Sync for VlcInstance {}

impl VlcInstance {
    pub fn new(args: &[&str]) -> Result<Self, VlcError> {
        let c_args: Vec<CString> = args
            .iter()
            .map(|a| CString::new(*a))
            .collect::<Result<_, _>>()?;
        let ptrs: Vec<*const std::ffi::c_char> = c_args.iter().map(|s| s.as_ptr()).collect();

        // SAFETY: `ptrs` remains valid for the duration of `libvlc_new`, and `argc` matches its length.
        let raw = unsafe {
            libvlc_sys_local::libvlc_new(ptrs.len() as std::ffi::c_int, ptrs.as_ptr())
        };
        NonNull::new(raw)
            .map(|raw| Self { raw })
            .ok_or_else(|| VlcError::InstanceCreate(last_errmsg()))
    }

    pub(crate) fn as_ptr(&self) -> *mut libvlc_sys_local::libvlc_instance_t {
        self.raw.as_ptr()
    }

    pub fn version() -> String {
        // SAFETY: libvlc_get_version returns a static NUL-terminated string.
        unsafe {
            let p = libvlc_sys_local::libvlc_get_version();
            if p.is_null() {
                String::new()
            } else {
                CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        }
    }

    pub fn compiler() -> String {
        // SAFETY: libvlc_get_compiler returns a static NUL-terminated string.
        unsafe {
            let p = libvlc_sys_local::libvlc_get_compiler();
            if p.is_null() {
                String::new()
            } else {
                CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        }
    }

    pub fn changeset() -> String {
        // SAFETY: libvlc_get_changeset returns a static NUL-terminated string.
        unsafe {
            let p = libvlc_sys_local::libvlc_get_changeset();
            if p.is_null() {
                String::new()
            } else {
                CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        }
    }
}

impl Drop for VlcInstance {
    fn drop(&mut self) {
        // SAFETY: `self.raw` is a live owned reference released exactly once here.
        unsafe {
            libvlc_sys_local::libvlc_release(self.raw.as_ptr());
        }
    }
}
