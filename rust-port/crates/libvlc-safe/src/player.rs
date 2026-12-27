use std::ffi::c_void;
use std::ptr::NonNull;
use std::sync::Arc;

use crossbeam_channel::{Receiver, Sender, bounded};

use crate::error::{VlcError, last_errmsg};
use crate::instance::VlcInstance;
use crate::media::Media;

/// Plain owned event data sent out of libVLC callbacks.
/// Never contains raw pointers; callbacks never call back into libVLC.
#[derive(Debug, Clone)]
pub enum PlayerEvent {
    Opening,
    Buffering(f32),
    Playing,
    Paused,
    Stopped,
    EndReached,
    EncounteredError,
    TimeChanged(i64),
    PositionChanged(f32),
    LengthChanged(i64),
    SeekableChanged(bool),
    PausableChanged(bool),
    VoutChanged(i32),
    VolumeChanged(f32),
    Muted,
    Unmuted,
    TitleChanged(i32),
    ChapterChanged(i32),
}

struct EventCallbackCtx {
    tx: Sender<PlayerEvent>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

const SUBSCRIBED_EVENTS: &[libvlc_sys_local::libvlc_event_e] = &[
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerOpening,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerBuffering,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerPlaying,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerPaused,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerStopped,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerEndReached,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerEncounteredError,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerTimeChanged,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerPositionChanged,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerLengthChanged,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerSeekableChanged,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerPausableChanged,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerVout,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerAudioVolume,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerMuted,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerUnmuted,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerTitleChanged,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerChapterChanged,
];

unsafe extern "C" fn event_trampoline(
    event: *const libvlc_sys_local::libvlc_event_t,
    user_data: *mut c_void,
) {
    if event.is_null() || user_data.is_null() {
        return;
    }
    // SAFETY: `user_data` points to `EventCallbackCtx` kept alive until all events are detached.
    // We never unwind across C and never call back into libVLC.
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let ev = unsafe { &*event };
        let ctx = unsafe { &*(user_data as *const EventCallbackCtx) };
        let mapped = unsafe {
            match ev.type_ as u32 {
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerOpening => {
                    Some(PlayerEvent::Opening)
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerBuffering => {
                    Some(PlayerEvent::Buffering(ev.u.media_player_buffering.new_cache))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerPlaying => {
                    Some(PlayerEvent::Playing)
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerPaused => {
                    Some(PlayerEvent::Paused)
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerStopped => {
                    Some(PlayerEvent::Stopped)
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerEndReached => {
                    Some(PlayerEvent::EndReached)
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerEncounteredError => {
                    Some(PlayerEvent::EncounteredError)
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerTimeChanged => {
                    Some(PlayerEvent::TimeChanged(
                        ev.u.media_player_time_changed.new_time,
                    ))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerPositionChanged => {
                    Some(PlayerEvent::PositionChanged(
                        ev.u.media_player_position_changed.new_position,
                    ))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerLengthChanged => {
                    Some(PlayerEvent::LengthChanged(
                        ev.u.media_player_length_changed.new_length,
                    ))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerSeekableChanged => {
                    Some(PlayerEvent::SeekableChanged(
                        ev.u.media_player_seekable_changed.new_seekable != 0,
                    ))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerPausableChanged => {
                    Some(PlayerEvent::PausableChanged(
                        ev.u.media_player_pausable_changed.new_pausable != 0,
                    ))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerVout => {
                    Some(PlayerEvent::VoutChanged(ev.u.media_player_vout.new_count))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerAudioVolume => {
                    Some(PlayerEvent::VolumeChanged(
                        ev.u.media_player_audio_volume.volume,
                    ))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerMuted => {
                    Some(PlayerEvent::Muted)
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerUnmuted => {
                    Some(PlayerEvent::Unmuted)
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerTitleChanged => {
                    Some(PlayerEvent::TitleChanged(
                        ev.u.media_player_title_changed.new_title,
                    ))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerChapterChanged => {
                    Some(PlayerEvent::ChapterChanged(
                        ev.u.media_player_chapter_changed.new_chapter,
                    ))
                }
                _ => None,
            }
        };
        if let Some(pe) = mapped {
            // Non-blocking send on bounded channel: never stalls libVLC internal threads.
            if ctx.tx.try_send(pe).is_ok() {
                (ctx.wake)();
            }
        }
    }));
}

struct AttachedEvents {
    em: *mut libvlc_sys_local::libvlc_event_manager_t,
    ctx_ptr: *mut EventCallbackCtx,
    attached_types: Vec<libvlc_sys_local::libvlc_event_e>,
}

impl Drop for AttachedEvents {
    fn drop(&mut self) {
        // SAFETY: Detach all events synchronously before freeing `ctx_ptr`.
        // libVLC guarantees no callback is running after `libvlc_event_detach` returns.
        unsafe {
            for &ev_type in &self.attached_types {
                libvlc_sys_local::libvlc_event_detach(
                    self.em,
                    ev_type as libvlc_sys_local::libvlc_event_type_t,
                    Some(event_trampoline),
                    self.ctx_ptr.cast(),
                );
            }
            drop(Box::from_raw(self.ctx_ptr));
        }
    }
}

pub struct MediaPlayer {
    raw: NonNull<libvlc_sys_local::libvlc_media_player_t>,
    events: Option<AttachedEvents>,
}

// SAFETY: `libvlc_media_player_t` is internally synchronized by libVLC.
// `AttachedEvents` is detached before `libvlc_media_player_release`.
unsafe impl Send for MediaPlayer {}

impl MediaPlayer {
    pub fn new(instance: &VlcInstance) -> Result<Self, VlcError> {
        // SAFETY: `instance` is valid.
        let raw = unsafe { libvlc_sys_local::libvlc_media_player_new(instance.as_ptr()) };
        NonNull::new(raw)
            .map(|raw| Self { raw, events: None })
            .ok_or(VlcError::PlayerCreate)
    }

    pub fn attach_events(
        &mut self,
        capacity: usize,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Receiver<PlayerEvent>, VlcError> {
        // Detach any prior subscription cleanly first.
        self.events = None;

        // SAFETY: event manager borrows `self.raw` and stays valid until player release.
        let em = unsafe { libvlc_sys_local::libvlc_media_player_event_manager(self.raw.as_ptr()) };
        if em.is_null() {
            return Err(VlcError::OperationFailed {
                op: "libvlc_media_player_event_manager",
                detail: last_errmsg(),
            });
        }

        let (tx, rx) = bounded(capacity.max(32));
        let ctx_ptr = Box::into_raw(Box::new(EventCallbackCtx {
            tx,
            wake: Arc::new(wake),
        }));
        let mut attached = AttachedEvents {
            em,
            ctx_ptr,
            attached_types: Vec::with_capacity(SUBSCRIBED_EVENTS.len()),
        };

        for &ev_type in SUBSCRIBED_EVENTS {
            // SAFETY: `em` and `ctx_ptr` remain live while `attached` exists.
            let rc = unsafe {
                libvlc_sys_local::libvlc_event_attach(
                    em,
                    ev_type as libvlc_sys_local::libvlc_event_type_t,
                    Some(event_trampoline),
                    ctx_ptr.cast(),
                )
            };
            if rc != 0 {
                // `attached` Drop will detach everything already attached and free `ctx_ptr`.
                return Err(VlcError::OperationFailed {
                    op: "libvlc_event_attach",
                    detail: last_errmsg(),
                });
            }
            attached.attached_types.push(ev_type);
        }

        self.events = Some(attached);
        Ok(rx)
    }

    pub fn set_media(&self, media: &Media) {
        // SAFETY: libVLC retains `media` internally.
        unsafe { libvlc_sys_local::libvlc_media_player_set_media(self.raw.as_ptr(), media.as_ptr()) };
    }

    /// Sets the native Win32 child HWND that libVLC renders video into.
    ///
    /// # Safety contract
    /// The caller must keep `hwnd` alive until `clear_hwnd()` or `stop()` + `Drop` completes.
    #[cfg(windows)]
    pub fn set_video_host(&self, host: &crate::win32_host::VideoHost) {
        unsafe {
            libvlc_sys_local::libvlc_media_player_set_hwnd(self.raw.as_ptr(), host.hwnd());
            // Let our Win32VideoHost wndproc own mouse & keyboard events consistently.
            libvlc_sys_local::libvlc_video_set_key_input(self.raw.as_ptr(), 0);
            libvlc_sys_local::libvlc_video_set_mouse_input(self.raw.as_ptr(), 0);
        }
    }

    #[cfg(windows)]
    pub fn clear_hwnd(&self) {
        unsafe {
            libvlc_sys_local::libvlc_media_player_set_hwnd(self.raw.as_ptr(), std::ptr::null_mut());
        }
    }

    pub fn play(&self) -> Result<(), VlcError> {
        let rc = unsafe { libvlc_sys_local::libvlc_media_player_play(self.raw.as_ptr()) };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_media_player_play",
                detail: last_errmsg(),
            })
        }
    }

    pub fn pause(&self) {
        unsafe { libvlc_sys_local::libvlc_media_player_pause(self.raw.as_ptr()) };
    }

    pub fn set_pause(&self, do_pause: bool) {
        unsafe {
            libvlc_sys_local::libvlc_media_player_set_pause(
                self.raw.as_ptr(),
                if do_pause { 1 } else { 0 },
            )
        };
    }

    pub fn stop(&self) {
        unsafe { libvlc_sys_local::libvlc_media_player_stop(self.raw.as_ptr()) };
    }

    pub fn is_playing(&self) -> bool {
        unsafe { libvlc_sys_local::libvlc_media_player_is_playing(self.raw.as_ptr()) != 0 }
    }

    pub fn get_time_ms(&self) -> i64 {
        unsafe { libvlc_sys_local::libvlc_media_player_get_time(self.raw.as_ptr()) }
    }

    pub fn set_time_ms(&self, ms: i64) {
        unsafe { libvlc_sys_local::libvlc_media_player_set_time(self.raw.as_ptr(), ms.max(0)) };
    }

    pub fn get_length_ms(&self) -> i64 {
        unsafe { libvlc_sys_local::libvlc_media_player_get_length(self.raw.as_ptr()) }
    }

    pub fn get_position(&self) -> f32 {
        unsafe { libvlc_sys_local::libvlc_media_player_get_position(self.raw.as_ptr()) }
    }

    pub fn set_position(&self, pos: f32) {
        let clamped = pos.clamp(0.0, 1.0);
        unsafe { libvlc_sys_local::libvlc_media_player_set_position(self.raw.as_ptr(), clamped) };
    }

    pub fn is_seekable(&self) -> bool {
        unsafe { libvlc_sys_local::libvlc_media_player_is_seekable(self.raw.as_ptr()) != 0 }
    }

    pub fn get_volume(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_audio_get_volume(self.raw.as_ptr()) }
    }

    pub fn set_volume(&self, volume: i32) -> Result<(), VlcError> {
        let rc = unsafe {
            libvlc_sys_local::libvlc_audio_set_volume(self.raw.as_ptr(), volume.clamp(0, 300))
        };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_audio_set_volume",
                detail: last_errmsg(),
            })
        }
    }

    pub fn get_mute(&self) -> bool {
        unsafe { libvlc_sys_local::libvlc_audio_get_mute(self.raw.as_ptr()) > 0 }
    }

    pub fn set_mute(&self, mute: bool) {
        unsafe {
            libvlc_sys_local::libvlc_audio_set_mute(self.raw.as_ptr(), if mute { 1 } else { 0 })
        };
    }

    pub fn toggle_mute(&self) {
        unsafe { libvlc_sys_local::libvlc_audio_toggle_mute(self.raw.as_ptr()) };
    }

    pub fn get_video_size(&self) -> Option<(u32, u32)> {
        let mut w = 0u32;
        let mut h = 0u32;
        let rc = unsafe {
            libvlc_sys_local::libvlc_video_get_size(self.raw.as_ptr(), 0, &mut w, &mut h)
        };
        if rc == 0 { Some((w, h)) } else { None }
    }

    pub fn has_vout(&self) -> bool {
        unsafe { libvlc_sys_local::libvlc_media_player_has_vout(self.raw.as_ptr()) > 0 }
    }

    pub fn add_subtitle_slave(&self, uri: &str, select: bool) -> Result<(), VlcError> {
        let c = std::ffi::CString::new(uri)?;
        let rc = unsafe {
            libvlc_sys_local::libvlc_media_player_add_slave(
                self.raw.as_ptr(),
                libvlc_sys_local::libvlc_media_slave_type_t_libvlc_media_slave_type_subtitle,
                c.as_ptr(),
                select,
            )
        };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_media_player_add_slave",
                detail: last_errmsg(),
            })
        }
    }
}

impl Drop for MediaPlayer {
    fn drop(&mut self) {
        // Detach events first so no callback runs during stop/release.
        self.events = None;
        unsafe {
            libvlc_sys_local::libvlc_media_player_stop(self.raw.as_ptr());
            #[cfg(windows)]
            libvlc_sys_local::libvlc_media_player_set_hwnd(
                self.raw.as_ptr(),
                std::ptr::null_mut(),
            );
            libvlc_sys_local::libvlc_media_player_release(self.raw.as_ptr());
        }
    }
}
