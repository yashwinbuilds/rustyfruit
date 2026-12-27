#![allow(
    non_upper_case_globals,
    non_camel_case_types,
    non_snake_case,
    dead_code,
    clippy::all
)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

// Defined in src/log_shim.c (compiled via build.rs).
unsafe extern "C" {
    pub fn rustplay_install_log_cb(
        p_instance: *mut libvlc_instance_t,
        data: *mut ::std::os::raw::c_void,
    );
}
