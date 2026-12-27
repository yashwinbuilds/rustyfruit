use std::ffi::{CStr, CString};
use std::path::Path;
use std::ptr::NonNull;

use crate::error::{VlcError, last_errmsg};
use crate::instance::VlcInstance;

pub struct Media {
    raw: NonNull<libvlc_sys_local::libvlc_media_t>,
}

// SAFETY: libvlc_media_t is refcounted and safe to transfer across threads.
unsafe impl Send for Media {}

impl Media {
    pub fn from_path(instance: &VlcInstance, path: &Path) -> Result<Self, VlcError> {
        let s = path.to_string_lossy();
        let c = CString::new(s.as_ref())?;
        // SAFETY: `instance` and `c` are valid for the call.
        let raw = unsafe { libvlc_sys_local::libvlc_media_new_path(instance.as_ptr(), c.as_ptr()) };
        NonNull::new(raw)
            .map(|raw| Self { raw })
            .ok_or_else(|| VlcError::MediaCreate(s.into_owned(), last_errmsg()))
    }

    pub fn from_location(instance: &VlcInstance, mrl: &str) -> Result<Self, VlcError> {
        let c = CString::new(mrl)?;
        // SAFETY: `instance` and `c` are valid for the call.
        let raw =
            unsafe { libvlc_sys_local::libvlc_media_new_location(instance.as_ptr(), c.as_ptr()) };
        NonNull::new(raw)
            .map(|raw| Self { raw })
            .ok_or_else(|| VlcError::MediaCreate(mrl.to_owned(), last_errmsg()))
    }

    pub fn add_option(&self, option: &str) -> Result<(), VlcError> {
        let c = CString::new(option)?;
        // SAFETY: `self.raw` and `c` are valid.
        unsafe { libvlc_sys_local::libvlc_media_add_option(self.raw.as_ptr(), c.as_ptr()) };
        Ok(())
    }

    pub fn mrl(&self) -> Option<String> {
        // SAFETY: `libvlc_media_get_mrl` returns heap memory freed with `libvlc_free`.
        unsafe {
            let p = libvlc_sys_local::libvlc_media_get_mrl(self.raw.as_ptr());
            if p.is_null() {
                return None;
            }
            let out = CStr::from_ptr(p).to_string_lossy().into_owned();
            libvlc_sys_local::libvlc_free(p.cast());
            Some(out)
        }
    }

    pub fn duration_ms(&self) -> i64 {
        // SAFETY: `self.raw` is valid.
        unsafe { libvlc_sys_local::libvlc_media_get_duration(self.raw.as_ptr()) }
    }

    pub(crate) fn as_ptr(&self) -> *mut libvlc_sys_local::libvlc_media_t {
        self.raw.as_ptr()
    }
}

impl Drop for Media {
    fn drop(&mut self) {
        // SAFETY: `self.raw` is released exactly once.
        unsafe {
            libvlc_sys_local::libvlc_media_release(self.raw.as_ptr());
        }
    }
}
