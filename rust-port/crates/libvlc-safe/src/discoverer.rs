use std::ffi::{CStr, CString, c_void};
use std::ptr::NonNull;
use std::sync::Arc;

use crossbeam_channel::{Receiver, Sender, bounded};

use crate::error::{VlcError, last_errmsg};
use crate::instance::VlcInstance;
use crate::media::{Media, MetaKey, SubitemInfo};

pub struct RendererItem {
    raw: NonNull<libvlc_sys_local::libvlc_renderer_item_t>,
}

// SAFETY: libvlc_renderer_item_t is internally refcounted by libVLC.
unsafe impl Send for RendererItem {}
unsafe impl Sync for RendererItem {}

impl Clone for RendererItem {
    fn clone(&self) -> Self {
        let held = unsafe { libvlc_sys_local::libvlc_renderer_item_hold(self.raw.as_ptr()) };
        Self {
            raw: NonNull::new(held).expect("hold returned non-null"),
        }
    }
}

impl RendererItem {
    pub fn name(&self) -> String {
        unsafe {
            let p = libvlc_sys_local::libvlc_renderer_item_name(self.raw.as_ptr());
            if p.is_null() {
                String::new()
            } else {
                CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        }
    }

    pub fn kind(&self) -> String {
        unsafe {
            let p = libvlc_sys_local::libvlc_renderer_item_type(self.raw.as_ptr());
            if p.is_null() {
                String::new()
            } else {
                CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        }
    }

    pub fn flags(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_renderer_item_flags(self.raw.as_ptr()) }
    }

    pub(crate) fn as_ptr(&self) -> *mut libvlc_sys_local::libvlc_renderer_item_t {
        self.raw.as_ptr()
    }
}

impl Drop for RendererItem {
    fn drop(&mut self) {
        unsafe {
            libvlc_sys_local::libvlc_renderer_item_release(self.raw.as_ptr());
        }
    }
}

#[derive(Debug, Clone)]
pub enum RendererEvent {
    Added { name: String, kind: String, flags: i32, raw_ptr: usize },
    Deleted { name: String, raw_ptr: usize },
}

struct RdCtx {
    tx: Sender<RendererEvent>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

unsafe extern "C" fn rd_event_cb(
    ev: *const libvlc_sys_local::libvlc_event_t,
    data: *mut c_void,
) {
    if ev.is_null() || data.is_null() {
        return;
    }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let ev = unsafe { &*ev };
        let ctx = unsafe { &*(data as *const RdCtx) };
        let mapped = unsafe {
            match ev.type_ as u32 {
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_RendererDiscovererItemAdded => {
                    let item = ev.u.renderer_discoverer_item_added.item;
                    if item.is_null() {
                        None
                    } else {
                        let name_p = libvlc_sys_local::libvlc_renderer_item_name(item);
                        let type_p = libvlc_sys_local::libvlc_renderer_item_type(item);
                        let name = if name_p.is_null() {
                            String::new()
                        } else {
                            CStr::from_ptr(name_p).to_string_lossy().into_owned()
                        };
                        let kind = if type_p.is_null() {
                            String::new()
                        } else {
                            CStr::from_ptr(type_p).to_string_lossy().into_owned()
                        };
                        let flags = libvlc_sys_local::libvlc_renderer_item_flags(item);
                        let held = libvlc_sys_local::libvlc_renderer_item_hold(item);
                        Some(RendererEvent::Added {
                            name,
                            kind,
                            flags,
                            raw_ptr: held as usize,
                        })
                    }
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_RendererDiscovererItemDeleted => {
                    let item = ev.u.renderer_discoverer_item_deleted.item;
                    if item.is_null() {
                        None
                    } else {
                        let name_p = libvlc_sys_local::libvlc_renderer_item_name(item);
                        let name = if name_p.is_null() {
                            String::new()
                        } else {
                            CStr::from_ptr(name_p).to_string_lossy().into_owned()
                        };
                        Some(RendererEvent::Deleted {
                            name,
                            raw_ptr: item as usize,
                        })
                    }
                }
                _ => None,
            }
        };
        if let Some(m) = mapped
            && ctx.tx.try_send(m).is_ok()
        {
            (ctx.wake)();
        }
    }));
}

pub fn renderer_item_from_held_ptr(raw_ptr: usize) -> Option<RendererItem> {
    NonNull::new(raw_ptr as *mut libvlc_sys_local::libvlc_renderer_item_t)
        .map(|raw| RendererItem { raw })
}

pub struct RendererDiscoverer {
    raw: NonNull<libvlc_sys_local::libvlc_renderer_discoverer_t>,
    ctx: *mut RdCtx,
}

unsafe impl Send for RendererDiscoverer {}

impl RendererDiscoverer {
    pub fn start(
        instance: &VlcInstance,
        name: &str,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<(Self, Receiver<RendererEvent>), VlcError> {
        let cname = CString::new(name)?;
        let raw = unsafe {
            libvlc_sys_local::libvlc_renderer_discoverer_new(instance.as_ptr(), cname.as_ptr())
        };
        let raw = NonNull::new(raw).ok_or_else(|| VlcError::OperationFailed {
            op: "libvlc_renderer_discoverer_new",
            detail: last_errmsg(),
        })?;
        let (tx, rx) = bounded(64);
        let ctx = Box::into_raw(Box::new(RdCtx {
            tx,
            wake: Arc::new(wake),
        }));
        unsafe {
            let em = libvlc_sys_local::libvlc_renderer_discoverer_event_manager(raw.as_ptr());
            libvlc_sys_local::libvlc_event_attach(
                em,
                libvlc_sys_local::libvlc_event_e_libvlc_RendererDiscovererItemAdded
                    as libvlc_sys_local::libvlc_event_type_t,
                Some(rd_event_cb),
                ctx.cast(),
            );
            libvlc_sys_local::libvlc_event_attach(
                em,
                libvlc_sys_local::libvlc_event_e_libvlc_RendererDiscovererItemDeleted
                    as libvlc_sys_local::libvlc_event_type_t,
                Some(rd_event_cb),
                ctx.cast(),
            );
            let rc = libvlc_sys_local::libvlc_renderer_discoverer_start(raw.as_ptr());
            if rc != 0 {
                libvlc_sys_local::libvlc_event_detach(
                    em,
                    libvlc_sys_local::libvlc_event_e_libvlc_RendererDiscovererItemAdded
                        as libvlc_sys_local::libvlc_event_type_t,
                    Some(rd_event_cb),
                    ctx.cast(),
                );
                libvlc_sys_local::libvlc_event_detach(
                    em,
                    libvlc_sys_local::libvlc_event_e_libvlc_RendererDiscovererItemDeleted
                        as libvlc_sys_local::libvlc_event_type_t,
                    Some(rd_event_cb),
                    ctx.cast(),
                );
                drop(Box::from_raw(ctx));
                libvlc_sys_local::libvlc_renderer_discoverer_release(raw.as_ptr());
                return Err(VlcError::OperationFailed {
                    op: "libvlc_renderer_discoverer_start",
                    detail: last_errmsg(),
                });
            }
        }
        Ok((Self { raw, ctx }, rx))
    }
}

impl Drop for RendererDiscoverer {
    fn drop(&mut self) {
        unsafe {
            libvlc_sys_local::libvlc_renderer_discoverer_stop(self.raw.as_ptr());
            let em = libvlc_sys_local::libvlc_renderer_discoverer_event_manager(self.raw.as_ptr());
            libvlc_sys_local::libvlc_event_detach(
                em,
                libvlc_sys_local::libvlc_event_e_libvlc_RendererDiscovererItemAdded
                    as libvlc_sys_local::libvlc_event_type_t,
                Some(rd_event_cb),
                self.ctx.cast(),
            );
            libvlc_sys_local::libvlc_event_detach(
                em,
                libvlc_sys_local::libvlc_event_e_libvlc_RendererDiscovererItemDeleted
                    as libvlc_sys_local::libvlc_event_type_t,
                Some(rd_event_cb),
                self.ctx.cast(),
            );
            drop(Box::from_raw(self.ctx));
            libvlc_sys_local::libvlc_renderer_discoverer_release(self.raw.as_ptr());
        }
    }
}

pub struct MediaDiscoverer {
    raw: NonNull<libvlc_sys_local::libvlc_media_discoverer_t>,
}

unsafe impl Send for MediaDiscoverer {}

impl MediaDiscoverer {
    pub fn start(instance: &VlcInstance, name: &str) -> Result<Self, VlcError> {
        let cname = CString::new(name)?;
        let raw = unsafe {
            libvlc_sys_local::libvlc_media_discoverer_new(instance.as_ptr(), cname.as_ptr())
        };
        let raw = NonNull::new(raw).ok_or_else(|| VlcError::OperationFailed {
            op: "libvlc_media_discoverer_new",
            detail: last_errmsg(),
        })?;
        let rc = unsafe { libvlc_sys_local::libvlc_media_discoverer_start(raw.as_ptr()) };
        if rc != 0 {
            unsafe { libvlc_sys_local::libvlc_media_discoverer_release(raw.as_ptr()) };
            return Err(VlcError::OperationFailed {
                op: "libvlc_media_discoverer_start",
                detail: last_errmsg(),
            });
        }
        Ok(Self { raw })
    }

    pub fn items(&self) -> Vec<SubitemInfo> {
        let mut out = Vec::new();
        unsafe {
            let list = libvlc_sys_local::libvlc_media_discoverer_media_list(self.raw.as_ptr());
            if list.is_null() {
                return out;
            }
            libvlc_sys_local::libvlc_media_list_lock(list);
            let count = libvlc_sys_local::libvlc_media_list_count(list);
            for i in 0..count {
                let item = libvlc_sys_local::libvlc_media_list_item_at_index(list, i);
                if !item.is_null() {
                    if let Some(m) = Media::from_raw_retained(item)
                        && let Some(mrl) = m.mrl()
                    {
                        out.push(SubitemInfo {
                            title: m.meta(MetaKey::Title).unwrap_or_default(),
                            duration_ms: m.duration_ms(),
                            mrl,
                        });
                    }
                    libvlc_sys_local::libvlc_media_release(item);
                }
            }
            libvlc_sys_local::libvlc_media_list_unlock(list);
            libvlc_sys_local::libvlc_media_list_release(list);
        }
        out
    }
}

impl Drop for MediaDiscoverer {
    fn drop(&mut self) {
        unsafe {
            libvlc_sys_local::libvlc_media_discoverer_stop(self.raw.as_ptr());
            libvlc_sys_local::libvlc_media_discoverer_release(self.raw.as_ptr());
        }
    }
}

pub fn media_library_items(instance: &VlcInstance) -> Vec<SubitemInfo> {
    let mut out = Vec::new();
    unsafe {
        let ml = libvlc_sys_local::libvlc_media_library_new(instance.as_ptr());
        if ml.is_null() {
            return out;
        }
        if libvlc_sys_local::libvlc_media_library_load(ml) == 0 {
            let list = libvlc_sys_local::libvlc_media_library_media_list(ml);
            if !list.is_null() {
                libvlc_sys_local::libvlc_media_list_lock(list);
                let count = libvlc_sys_local::libvlc_media_list_count(list);
                for i in 0..count {
                    let item = libvlc_sys_local::libvlc_media_list_item_at_index(list, i);
                    if !item.is_null() {
                        if let Some(m) = Media::from_raw_retained(item)
                            && let Some(mrl) = m.mrl()
                        {
                            out.push(SubitemInfo {
                                title: m.meta(MetaKey::Title).unwrap_or_default(),
                                duration_ms: m.duration_ms(),
                                mrl,
                            });
                        }
                        libvlc_sys_local::libvlc_media_release(item);
                    }
                }
                libvlc_sys_local::libvlc_media_list_unlock(list);
                libvlc_sys_local::libvlc_media_list_release(list);
            }
        }
        libvlc_sys_local::libvlc_media_library_release(ml);
    }
    out
}
