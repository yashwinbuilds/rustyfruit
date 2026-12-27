use std::ffi::{CStr, CString};

use crate::error::{VlcError, last_errmsg};
use crate::instance::VlcInstance;

pub struct Vlm;

impl Vlm {
    pub fn add_broadcast(
        instance: &VlcInstance,
        name: &str,
        input: &str,
        output: &str,
        options: &[String],
        enabled: bool,
        loop_media: bool,
    ) -> Result<(), VlcError> {
        let cn = CString::new(name)?;
        let ci = CString::new(input)?;
        let co = CString::new(output)?;
        let c_opts: Vec<CString> = options
            .iter()
            .map(|o| CString::new(o.as_str()))
            .collect::<Result<_, _>>()?;
        let opt_ptrs: Vec<*const std::ffi::c_char> = c_opts.iter().map(|s| s.as_ptr()).collect();
        let rc = unsafe {
            libvlc_sys_local::libvlc_vlm_add_broadcast(
                instance.as_ptr(),
                cn.as_ptr(),
                ci.as_ptr(),
                co.as_ptr(),
                opt_ptrs.len() as std::ffi::c_int,
                if opt_ptrs.is_empty() {
                    std::ptr::null()
                } else {
                    opt_ptrs.as_ptr()
                },
                i32::from(enabled),
                i32::from(loop_media),
            )
        };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_vlm_add_broadcast",
                detail: last_errmsg(),
            })
        }
    }

    pub fn add_vod(
        instance: &VlcInstance,
        name: &str,
        input: &str,
        options: &[String],
        enabled: bool,
        mux: Option<&str>,
    ) -> Result<(), VlcError> {
        let cn = CString::new(name)?;
        let ci = CString::new(input)?;
        let cm = mux.map(CString::new).transpose()?;
        let c_opts: Vec<CString> = options
            .iter()
            .map(|o| CString::new(o.as_str()))
            .collect::<Result<_, _>>()?;
        let opt_ptrs: Vec<*const std::ffi::c_char> = c_opts.iter().map(|s| s.as_ptr()).collect();
        let rc = unsafe {
            libvlc_sys_local::libvlc_vlm_add_vod(
                instance.as_ptr(),
                cn.as_ptr(),
                ci.as_ptr(),
                opt_ptrs.len() as std::ffi::c_int,
                if opt_ptrs.is_empty() {
                    std::ptr::null()
                } else {
                    opt_ptrs.as_ptr()
                },
                i32::from(enabled),
                cm.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            )
        };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_vlm_add_vod",
                detail: last_errmsg(),
            })
        }
    }

    pub fn del_media(instance: &VlcInstance, name: &str) -> Result<(), VlcError> {
        let cn = CString::new(name)?;
        let rc = unsafe { libvlc_sys_local::libvlc_vlm_del_media(instance.as_ptr(), cn.as_ptr()) };
        if rc == 0 { Ok(()) } else { Err(VlcError::OperationFailed { op: "libvlc_vlm_del_media", detail: last_errmsg() }) }
    }

    pub fn set_enabled(instance: &VlcInstance, name: &str, enabled: bool) -> Result<(), VlcError> {
        let cn = CString::new(name)?;
        let rc = unsafe {
            libvlc_sys_local::libvlc_vlm_set_enabled(instance.as_ptr(), cn.as_ptr(), i32::from(enabled))
        };
        if rc == 0 { Ok(()) } else { Err(VlcError::OperationFailed { op: "libvlc_vlm_set_enabled", detail: last_errmsg() }) }
    }

    pub fn play(instance: &VlcInstance, name: &str) -> Result<(), VlcError> {
        let cn = CString::new(name)?;
        let rc = unsafe { libvlc_sys_local::libvlc_vlm_play_media(instance.as_ptr(), cn.as_ptr()) };
        if rc == 0 { Ok(()) } else { Err(VlcError::OperationFailed { op: "libvlc_vlm_play_media", detail: last_errmsg() }) }
    }

    pub fn stop(instance: &VlcInstance, name: &str) -> Result<(), VlcError> {
        let cn = CString::new(name)?;
        let rc = unsafe { libvlc_sys_local::libvlc_vlm_stop_media(instance.as_ptr(), cn.as_ptr()) };
        if rc == 0 { Ok(()) } else { Err(VlcError::OperationFailed { op: "libvlc_vlm_stop_media", detail: last_errmsg() }) }
    }

    pub fn pause(instance: &VlcInstance, name: &str) -> Result<(), VlcError> {
        let cn = CString::new(name)?;
        let rc = unsafe { libvlc_sys_local::libvlc_vlm_pause_media(instance.as_ptr(), cn.as_ptr()) };
        if rc == 0 { Ok(()) } else { Err(VlcError::OperationFailed { op: "libvlc_vlm_pause_media", detail: last_errmsg() }) }
    }

    pub fn seek(instance: &VlcInstance, name: &str, pct: f32) -> Result<(), VlcError> {
        let cn = CString::new(name)?;
        let rc = unsafe {
            libvlc_sys_local::libvlc_vlm_seek_media(instance.as_ptr(), cn.as_ptr(), pct.clamp(0.0, 1.0))
        };
        if rc == 0 { Ok(()) } else { Err(VlcError::OperationFailed { op: "libvlc_vlm_seek_media", detail: last_errmsg() }) }
    }

    pub fn show(instance: &VlcInstance, name: &str) -> Option<String> {
        let cn = CString::new(name).ok()?;
        let p = unsafe { libvlc_sys_local::libvlc_vlm_show_media(instance.as_ptr(), cn.as_ptr()) };
        if p.is_null() {
            None
        } else {
            Some(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
        }
    }

    pub fn instance_position(instance: &VlcInstance, name: &str, idx: i32) -> f32 {
        let Ok(cn) = CString::new(name) else { return 0.0 };
        unsafe {
            libvlc_sys_local::libvlc_vlm_get_media_instance_position(
                instance.as_ptr(),
                cn.as_ptr(),
                idx,
            )
        }
    }

    pub fn instance_time_ms(instance: &VlcInstance, name: &str, idx: i32) -> i32 {
        let Ok(cn) = CString::new(name) else { return 0 };
        unsafe {
            libvlc_sys_local::libvlc_vlm_get_media_instance_time(
                instance.as_ptr(),
                cn.as_ptr(),
                idx,
            )
        }
    }

    pub fn instance_length_ms(instance: &VlcInstance, name: &str, idx: i32) -> i32 {
        let Ok(cn) = CString::new(name) else { return 0 };
        unsafe {
            libvlc_sys_local::libvlc_vlm_get_media_instance_length(
                instance.as_ptr(),
                cn.as_ptr(),
                idx,
            )
        }
    }

    pub fn release(instance: &VlcInstance) {
        unsafe { libvlc_sys_local::libvlc_vlm_release(instance.as_ptr()) };
    }
}
