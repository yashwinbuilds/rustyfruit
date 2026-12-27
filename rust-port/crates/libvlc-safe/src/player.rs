use std::ffi::{CStr, CString, c_void};
use std::path::Path;
use std::ptr::NonNull;
use std::sync::Arc;

use crossbeam_channel::{Receiver, Sender, bounded};

use crate::discoverer::RendererItem;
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
    EsAdded { kind: i32, id: i32 },
    EsDeleted { kind: i32, id: i32 },
    EsSelected { kind: i32, id: i32 },
}

#[derive(Debug, Clone)]
pub struct TrackEntry {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct AudioDeviceEntry {
    pub device_id: String,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct TitleEntry {
    pub duration_ms: i64,
    pub name: String,
    pub is_menu: bool,
    pub is_interactive: bool,
}

#[derive(Debug, Clone)]
pub struct ChapterEntry {
    pub time_offset_ms: i64,
    pub duration_ms: i64,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigateMode {
    Activate,
    Up,
    Down,
    Left,
    Right,
    Popup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdjustOption {
    Enable,
    Contrast,
    Brightness,
    Hue,
    Saturation,
    Gamma,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarqueeOption {
    Enable,
    Text,
    Color,
    Opacity,
    Position,
    Refresh,
    Size,
    Timeout,
    X,
    Y,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogoOption {
    Enable,
    File,
    X,
    Y,
    Delay,
    Repeat,
    Opacity,
    Position,
}

pub struct Equalizer {
    raw: NonNull<libvlc_sys_local::libvlc_equalizer_t>,
}

unsafe impl Send for Equalizer {}

impl Equalizer {
    pub fn preset_count() -> u32 {
        unsafe { libvlc_sys_local::libvlc_audio_equalizer_get_preset_count() }
    }

    pub fn preset_name(index: u32) -> Option<String> {
        unsafe {
            let p = libvlc_sys_local::libvlc_audio_equalizer_get_preset_name(index);
            if p.is_null() {
                None
            } else {
                Some(CStr::from_ptr(p).to_string_lossy().into_owned())
            }
        }
    }

    pub fn band_count() -> u32 {
        unsafe { libvlc_sys_local::libvlc_audio_equalizer_get_band_count() }
    }

    pub fn band_frequency(index: u32) -> f32 {
        unsafe { libvlc_sys_local::libvlc_audio_equalizer_get_band_frequency(index) }
    }

    pub fn new() -> Result<Self, VlcError> {
        let raw = unsafe { libvlc_sys_local::libvlc_audio_equalizer_new() };
        NonNull::new(raw)
            .map(|raw| Self { raw })
            .ok_or_else(|| VlcError::OperationFailed {
                op: "libvlc_audio_equalizer_new",
                detail: last_errmsg(),
            })
    }

    pub fn from_preset(index: u32) -> Result<Self, VlcError> {
        let raw = unsafe { libvlc_sys_local::libvlc_audio_equalizer_new_from_preset(index) };
        NonNull::new(raw)
            .map(|raw| Self { raw })
            .ok_or_else(|| VlcError::OperationFailed {
                op: "libvlc_audio_equalizer_new_from_preset",
                detail: last_errmsg(),
            })
    }

    pub fn preamp(&self) -> f32 {
        unsafe { libvlc_sys_local::libvlc_audio_equalizer_get_preamp(self.raw.as_ptr()) }
    }

    pub fn set_preamp(&self, db: f32) -> bool {
        unsafe {
            libvlc_sys_local::libvlc_audio_equalizer_set_preamp(
                self.raw.as_ptr(),
                db.clamp(-20.0, 20.0),
            ) == 0
        }
    }

    pub fn band_amp(&self, index: u32) -> f32 {
        unsafe { libvlc_sys_local::libvlc_audio_equalizer_get_amp_at_index(self.raw.as_ptr(), index) }
    }

    pub fn set_band_amp(&self, index: u32, db: f32) -> bool {
        unsafe {
            libvlc_sys_local::libvlc_audio_equalizer_set_amp_at_index(
                self.raw.as_ptr(),
                db.clamp(-20.0, 20.0),
                index,
            ) == 0
        }
    }
}

impl Drop for Equalizer {
    fn drop(&mut self) {
        unsafe { libvlc_sys_local::libvlc_audio_equalizer_release(self.raw.as_ptr()) };
    }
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
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerESAdded,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerESDeleted,
    libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerESSelected,
];

unsafe extern "C" fn event_trampoline(
    event: *const libvlc_sys_local::libvlc_event_t,
    user_data: *mut c_void,
) {
    if event.is_null() || user_data.is_null() {
        return;
    }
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
                    Some(PlayerEvent::TimeChanged(ev.u.media_player_time_changed.new_time))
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
                    Some(PlayerEvent::VolumeChanged(ev.u.media_player_audio_volume.volume))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerMuted => {
                    Some(PlayerEvent::Muted)
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerUnmuted => {
                    Some(PlayerEvent::Unmuted)
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerTitleChanged => {
                    Some(PlayerEvent::TitleChanged(ev.u.media_player_title_changed.new_title))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerChapterChanged => {
                    Some(PlayerEvent::ChapterChanged(
                        ev.u.media_player_chapter_changed.new_chapter,
                    ))
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerESAdded => {
                    Some(PlayerEvent::EsAdded {
                        kind: ev.u.media_player_es_changed.i_type,
                        id: ev.u.media_player_es_changed.i_id,
                    })
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerESDeleted => {
                    Some(PlayerEvent::EsDeleted {
                        kind: ev.u.media_player_es_changed.i_type,
                        id: ev.u.media_player_es_changed.i_id,
                    })
                }
                x if x == libvlc_sys_local::libvlc_event_e_libvlc_MediaPlayerESSelected => {
                    Some(PlayerEvent::EsSelected {
                        kind: ev.u.media_player_es_changed.i_type,
                        id: ev.u.media_player_es_changed.i_id,
                    })
                }
                _ => None,
            }
        };
        if let Some(pe) = mapped
            && ctx.tx.try_send(pe).is_ok()
        {
            (ctx.wake)();
        }
    }));
}

fn read_track_desc_list(
    head: *mut libvlc_sys_local::libvlc_track_description_t,
) -> Vec<TrackEntry> {
    let mut out = Vec::new();
    if head.is_null() {
        return out;
    }
    unsafe {
        let mut cur = head;
        while !cur.is_null() {
            let entry = &*cur;
            let name = if entry.psz_name.is_null() {
                String::new()
            } else {
                CStr::from_ptr(entry.psz_name).to_string_lossy().into_owned()
            };
            out.push(TrackEntry {
                id: entry.i_id,
                name,
            });
            cur = entry.p_next;
        }
        libvlc_sys_local::libvlc_track_description_list_release(head);
    }
    out
}

struct AttachedEvents {
    em: *mut libvlc_sys_local::libvlc_event_manager_t,
    ctx_ptr: *mut EventCallbackCtx,
    attached_types: Vec<libvlc_sys_local::libvlc_event_e>,
}

impl Drop for AttachedEvents {
    fn drop(&mut self) {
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

unsafe impl Send for MediaPlayer {}

impl MediaPlayer {
    pub fn new(instance: &VlcInstance) -> Result<Self, VlcError> {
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
        self.events = None;
        let em = unsafe { libvlc_sys_local::libvlc_media_player_event_manager(self.raw.as_ptr()) };
        if em.is_null() {
            return Err(VlcError::OperationFailed {
                op: "libvlc_media_player_event_manager",
                detail: last_errmsg(),
            });
        }
        let (tx, rx) = bounded(capacity.max(64));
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
            let rc = unsafe {
                libvlc_sys_local::libvlc_event_attach(
                    em,
                    ev_type as libvlc_sys_local::libvlc_event_type_t,
                    Some(event_trampoline),
                    ctx_ptr.cast(),
                )
            };
            if rc != 0 {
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
        unsafe { libvlc_sys_local::libvlc_media_player_set_media(self.raw.as_ptr(), media.as_ptr()) };
    }

    pub fn current_media(&self) -> Option<Media> {
        let ptr = unsafe { libvlc_sys_local::libvlc_media_player_get_media(self.raw.as_ptr()) };
        // `libvlc_media_player_get_media` returns a retained reference.
        NonNull::new(ptr)
            .and_then(|raw| Media::from_raw_retained(raw.as_ptr()))
            .inspect(|_| {
                unsafe { libvlc_sys_local::libvlc_media_release(ptr) };
            })
    }

    #[cfg(windows)]
    pub fn set_video_host(&self, host: &crate::win32_host::VideoHost) {
        unsafe {
            libvlc_sys_local::libvlc_media_player_set_hwnd(self.raw.as_ptr(), host.hwnd());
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
            libvlc_sys_local::libvlc_media_player_set_pause(self.raw.as_ptr(), i32::from(do_pause));
        }
    }

    pub fn stop(&self) {
        unsafe { libvlc_sys_local::libvlc_media_player_stop(self.raw.as_ptr()) };
    }

    pub fn is_playing(&self) -> bool {
        unsafe { libvlc_sys_local::libvlc_media_player_is_playing(self.raw.as_ptr()) != 0 }
    }

    pub fn is_seekable(&self) -> bool {
        unsafe { libvlc_sys_local::libvlc_media_player_is_seekable(self.raw.as_ptr()) != 0 }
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
        unsafe {
            libvlc_sys_local::libvlc_media_player_set_position(
                self.raw.as_ptr(),
                pos.clamp(0.0, 1.0),
            );
        }
    }

    pub fn rate(&self) -> f32 {
        unsafe { libvlc_sys_local::libvlc_media_player_get_rate(self.raw.as_ptr()) }
    }

    pub fn set_rate(&self, rate: f32) -> Result<(), VlcError> {
        let rc = unsafe {
            libvlc_sys_local::libvlc_media_player_set_rate(self.raw.as_ptr(), rate.clamp(0.03, 64.0))
        };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_media_player_set_rate",
                detail: last_errmsg(),
            })
        }
    }

    pub fn next_frame(&self) {
        unsafe { libvlc_sys_local::libvlc_media_player_next_frame(self.raw.as_ptr()) };
    }

    pub fn set_fullscreen_flag(&self, fs: bool) {
        unsafe { libvlc_sys_local::libvlc_set_fullscreen(self.raw.as_ptr(), i32::from(fs)) };
    }

    pub fn get_fullscreen_flag(&self) -> bool {
        unsafe { libvlc_sys_local::libvlc_get_fullscreen(self.raw.as_ptr()) != 0 }
    }

    // --- Audio ---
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
        unsafe { libvlc_sys_local::libvlc_audio_set_mute(self.raw.as_ptr(), i32::from(mute)) };
    }

    pub fn toggle_mute(&self) {
        unsafe { libvlc_sys_local::libvlc_audio_toggle_mute(self.raw.as_ptr()) };
    }

    pub fn audio_tracks(&self) -> Vec<TrackEntry> {
        read_track_desc_list(unsafe {
            libvlc_sys_local::libvlc_audio_get_track_description(self.raw.as_ptr())
        })
    }

    pub fn audio_track(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_audio_get_track(self.raw.as_ptr()) }
    }

    pub fn set_audio_track(&self, id: i32) -> bool {
        unsafe { libvlc_sys_local::libvlc_audio_set_track(self.raw.as_ptr(), id) == 0 }
    }

    pub fn audio_devices(&self) -> Vec<AudioDeviceEntry> {
        let mut out = Vec::new();
        unsafe {
            let head = libvlc_sys_local::libvlc_audio_output_device_enum(self.raw.as_ptr());
            let mut cur = head;
            while !cur.is_null() {
                let d = &*cur;
                let device_id = if d.psz_device.is_null() {
                    String::new()
                } else {
                    CStr::from_ptr(d.psz_device).to_string_lossy().into_owned()
                };
                let description = if d.psz_description.is_null() {
                    device_id.clone()
                } else {
                    CStr::from_ptr(d.psz_description)
                        .to_string_lossy()
                        .into_owned()
                };
                out.push(AudioDeviceEntry {
                    device_id,
                    description,
                });
                cur = d.p_next;
            }
            if !head.is_null() {
                libvlc_sys_local::libvlc_audio_output_device_list_release(head);
            }
        }
        out
    }

    pub fn audio_device(&self) -> Option<String> {
        unsafe {
            let p = libvlc_sys_local::libvlc_audio_output_device_get(self.raw.as_ptr());
            if p.is_null() {
                return None;
            }
            let out = CStr::from_ptr(p).to_string_lossy().into_owned();
            libvlc_sys_local::libvlc_free(p.cast());
            Some(out)
        }
    }

    pub fn set_audio_device(&self, module: Option<&str>, device_id: &str) -> Result<(), VlcError> {
        let cm = module.map(CString::new).transpose()?;
        let cd = CString::new(device_id)?;
        unsafe {
            libvlc_sys_local::libvlc_audio_output_device_set(
                self.raw.as_ptr(),
                cm.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                cd.as_ptr(),
            );
        }
        Ok(())
    }

    pub fn audio_channel(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_audio_get_channel(self.raw.as_ptr()) }
    }

    pub fn set_audio_channel(&self, channel: i32) -> bool {
        unsafe { libvlc_sys_local::libvlc_audio_set_channel(self.raw.as_ptr(), channel) == 0 }
    }

    pub fn audio_delay_us(&self) -> i64 {
        unsafe { libvlc_sys_local::libvlc_audio_get_delay(self.raw.as_ptr()) }
    }

    pub fn set_audio_delay_us(&self, delay_us: i64) -> bool {
        unsafe { libvlc_sys_local::libvlc_audio_set_delay(self.raw.as_ptr(), delay_us) == 0 }
    }

    pub fn set_equalizer(&self, eq: Option<&Equalizer>) -> bool {
        let p = eq.map_or(std::ptr::null_mut(), |e| e.raw.as_ptr());
        unsafe { libvlc_sys_local::libvlc_media_player_set_equalizer(self.raw.as_ptr(), p) == 0 }
    }

    // --- Video ---
    pub fn has_vout(&self) -> bool {
        unsafe { libvlc_sys_local::libvlc_media_player_has_vout(self.raw.as_ptr()) > 0 }
    }

    pub fn get_video_size(&self) -> Option<(u32, u32)> {
        let mut w = 0u32;
        let mut h = 0u32;
        let rc = unsafe {
            libvlc_sys_local::libvlc_video_get_size(self.raw.as_ptr(), 0, &mut w, &mut h)
        };
        if rc == 0 { Some((w, h)) } else { None }
    }

    pub fn video_tracks(&self) -> Vec<TrackEntry> {
        read_track_desc_list(unsafe {
            libvlc_sys_local::libvlc_video_get_track_description(self.raw.as_ptr())
        })
    }

    pub fn video_track(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_video_get_track(self.raw.as_ptr()) }
    }

    pub fn set_video_track(&self, id: i32) -> bool {
        unsafe { libvlc_sys_local::libvlc_video_set_track(self.raw.as_ptr(), id) == 0 }
    }

    pub fn scale(&self) -> f32 {
        unsafe { libvlc_sys_local::libvlc_video_get_scale(self.raw.as_ptr()) }
    }

    pub fn set_scale(&self, factor: f32) {
        unsafe { libvlc_sys_local::libvlc_video_set_scale(self.raw.as_ptr(), factor.max(0.0)) };
    }

    pub fn aspect_ratio(&self) -> Option<String> {
        unsafe {
            let p = libvlc_sys_local::libvlc_video_get_aspect_ratio(self.raw.as_ptr());
            if p.is_null() {
                return None;
            }
            let out = CStr::from_ptr(p).to_string_lossy().into_owned();
            libvlc_sys_local::libvlc_free(p.cast());
            Some(out)
        }
    }

    pub fn set_aspect_ratio(&self, ratio: Option<&str>) -> Result<(), VlcError> {
        let cr = ratio
            .filter(|s| !s.is_empty())
            .map(CString::new)
            .transpose()?;
        unsafe {
            libvlc_sys_local::libvlc_video_set_aspect_ratio(
                self.raw.as_ptr(),
                cr.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            );
        }
        Ok(())
    }

    pub fn crop_geometry(&self) -> Option<String> {
        unsafe {
            let p = libvlc_sys_local::libvlc_video_get_crop_geometry(self.raw.as_ptr());
            if p.is_null() {
                return None;
            }
            let out = CStr::from_ptr(p).to_string_lossy().into_owned();
            libvlc_sys_local::libvlc_free(p.cast());
            Some(out)
        }
    }

    pub fn set_crop_geometry(&self, geom: Option<&str>) -> Result<(), VlcError> {
        let cg = geom
            .filter(|s| !s.is_empty())
            .map(CString::new)
            .transpose()?;
        unsafe {
            libvlc_sys_local::libvlc_video_set_crop_geometry(
                self.raw.as_ptr(),
                cg.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            );
        }
        Ok(())
    }

    pub fn set_deinterlace(&self, mode: Option<&str>) -> Result<(), VlcError> {
        let cm = mode
            .filter(|s| !s.is_empty())
            .map(CString::new)
            .transpose()?;
        unsafe {
            libvlc_sys_local::libvlc_video_set_deinterlace(
                self.raw.as_ptr(),
                cm.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            );
        }
        Ok(())
    }

    pub fn take_snapshot(&self, filepath: &Path, width: u32, height: u32) -> Result<(), VlcError> {
        let c = CString::new(filepath.to_string_lossy().as_ref())?;
        let rc = unsafe {
            libvlc_sys_local::libvlc_video_take_snapshot(
                self.raw.as_ptr(),
                0,
                c.as_ptr(),
                width,
                height,
            )
        };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_video_take_snapshot",
                detail: last_errmsg(),
            })
        }
    }

    fn adjust_raw(opt: AdjustOption) -> u32 {
        match opt {
            AdjustOption::Enable => libvlc_sys_local::libvlc_video_adjust_option_t_libvlc_adjust_Enable,
            AdjustOption::Contrast => libvlc_sys_local::libvlc_video_adjust_option_t_libvlc_adjust_Contrast,
            AdjustOption::Brightness => libvlc_sys_local::libvlc_video_adjust_option_t_libvlc_adjust_Brightness,
            AdjustOption::Hue => libvlc_sys_local::libvlc_video_adjust_option_t_libvlc_adjust_Hue,
            AdjustOption::Saturation => libvlc_sys_local::libvlc_video_adjust_option_t_libvlc_adjust_Saturation,
            AdjustOption::Gamma => libvlc_sys_local::libvlc_video_adjust_option_t_libvlc_adjust_Gamma,
        }
    }

    pub fn adjust_int(&self, opt: AdjustOption) -> i32 {
        unsafe { libvlc_sys_local::libvlc_video_get_adjust_int(self.raw.as_ptr(), Self::adjust_raw(opt)) }
    }

    pub fn set_adjust_int(&self, opt: AdjustOption, val: i32) {
        unsafe { libvlc_sys_local::libvlc_video_set_adjust_int(self.raw.as_ptr(), Self::adjust_raw(opt), val) };
    }

    pub fn adjust_float(&self, opt: AdjustOption) -> f32 {
        unsafe { libvlc_sys_local::libvlc_video_get_adjust_float(self.raw.as_ptr(), Self::adjust_raw(opt)) }
    }

    pub fn set_adjust_float(&self, opt: AdjustOption, val: f32) {
        unsafe { libvlc_sys_local::libvlc_video_set_adjust_float(self.raw.as_ptr(), Self::adjust_raw(opt), val) };
    }

    fn marquee_raw(opt: MarqueeOption) -> u32 {
        match opt {
            MarqueeOption::Enable => libvlc_sys_local::libvlc_video_marquee_option_t_libvlc_marquee_Enable,
            MarqueeOption::Text => libvlc_sys_local::libvlc_video_marquee_option_t_libvlc_marquee_Text,
            MarqueeOption::Color => libvlc_sys_local::libvlc_video_marquee_option_t_libvlc_marquee_Color,
            MarqueeOption::Opacity => libvlc_sys_local::libvlc_video_marquee_option_t_libvlc_marquee_Opacity,
            MarqueeOption::Position => libvlc_sys_local::libvlc_video_marquee_option_t_libvlc_marquee_Position,
            MarqueeOption::Refresh => libvlc_sys_local::libvlc_video_marquee_option_t_libvlc_marquee_Refresh,
            MarqueeOption::Size => libvlc_sys_local::libvlc_video_marquee_option_t_libvlc_marquee_Size,
            MarqueeOption::Timeout => libvlc_sys_local::libvlc_video_marquee_option_t_libvlc_marquee_Timeout,
            MarqueeOption::X => libvlc_sys_local::libvlc_video_marquee_option_t_libvlc_marquee_X,
            MarqueeOption::Y => libvlc_sys_local::libvlc_video_marquee_option_t_libvlc_marquee_Y,
        }
    }

    pub fn set_marquee_int(&self, opt: MarqueeOption, val: i32) {
        unsafe { libvlc_sys_local::libvlc_video_set_marquee_int(self.raw.as_ptr(), Self::marquee_raw(opt), val) };
    }

    pub fn set_marquee_string(&self, opt: MarqueeOption, val: &str) -> Result<(), VlcError> {
        let c = CString::new(val)?;
        unsafe { libvlc_sys_local::libvlc_video_set_marquee_string(self.raw.as_ptr(), Self::marquee_raw(opt), c.as_ptr()) };
        Ok(())
    }

    fn logo_raw(opt: LogoOption) -> u32 {
        match opt {
            LogoOption::Enable => libvlc_sys_local::libvlc_video_logo_option_t_libvlc_logo_enable,
            LogoOption::File => libvlc_sys_local::libvlc_video_logo_option_t_libvlc_logo_file,
            LogoOption::X => libvlc_sys_local::libvlc_video_logo_option_t_libvlc_logo_x,
            LogoOption::Y => libvlc_sys_local::libvlc_video_logo_option_t_libvlc_logo_y,
            LogoOption::Delay => libvlc_sys_local::libvlc_video_logo_option_t_libvlc_logo_delay,
            LogoOption::Repeat => libvlc_sys_local::libvlc_video_logo_option_t_libvlc_logo_repeat,
            LogoOption::Opacity => libvlc_sys_local::libvlc_video_logo_option_t_libvlc_logo_opacity,
            LogoOption::Position => libvlc_sys_local::libvlc_video_logo_option_t_libvlc_logo_position,
        }
    }

    pub fn set_logo_int(&self, opt: LogoOption, val: i32) {
        unsafe { libvlc_sys_local::libvlc_video_set_logo_int(self.raw.as_ptr(), Self::logo_raw(opt), val) };
    }

    pub fn set_logo_string(&self, opt: LogoOption, val: &str) -> Result<(), VlcError> {
        let c = CString::new(val)?;
        unsafe { libvlc_sys_local::libvlc_video_set_logo_string(self.raw.as_ptr(), Self::logo_raw(opt), c.as_ptr()) };
        Ok(())
    }

    pub fn update_viewpoint(
        &self,
        yaw: f32,
        pitch: f32,
        roll: f32,
        fov: f32,
        absolute: bool,
    ) -> bool {
        unsafe {
            let vp = libvlc_sys_local::libvlc_video_new_viewpoint();
            if vp.is_null() {
                return false;
            }
            (*vp).f_yaw = yaw;
            (*vp).f_pitch = pitch;
            (*vp).f_roll = roll;
            (*vp).f_field_of_view = fov;
            let rc = libvlc_sys_local::libvlc_video_update_viewpoint(self.raw.as_ptr(), vp, absolute);
            libvlc_sys_local::libvlc_free(vp.cast());
            rc == 0
        }
    }

    // --- Subtitles & Teletext ---
    pub fn spu_tracks(&self) -> Vec<TrackEntry> {
        read_track_desc_list(unsafe {
            libvlc_sys_local::libvlc_video_get_spu_description(self.raw.as_ptr())
        })
    }

    pub fn spu_track(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_video_get_spu(self.raw.as_ptr()) }
    }

    pub fn set_spu_track(&self, id: i32) -> bool {
        unsafe { libvlc_sys_local::libvlc_video_set_spu(self.raw.as_ptr(), id) == 0 }
    }

    pub fn spu_delay_us(&self) -> i64 {
        unsafe { libvlc_sys_local::libvlc_video_get_spu_delay(self.raw.as_ptr()) }
    }

    pub fn set_spu_delay_us(&self, delay_us: i64) -> bool {
        unsafe { libvlc_sys_local::libvlc_video_set_spu_delay(self.raw.as_ptr(), delay_us) == 0 }
    }

    pub fn add_subtitle_slave(&self, uri: &str, select: bool) -> Result<(), VlcError> {
        let c = CString::new(uri)?;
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

    pub fn teletext(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_video_get_teletext(self.raw.as_ptr()) }
    }

    pub fn set_teletext(&self, page: i32) {
        unsafe { libvlc_sys_local::libvlc_video_set_teletext(self.raw.as_ptr(), page) };
    }

    // --- Titles, Chapters, Navigation ---
    pub fn title_count(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_media_player_get_title_count(self.raw.as_ptr()) }
    }

    pub fn title(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_media_player_get_title(self.raw.as_ptr()) }
    }

    pub fn set_title(&self, title: i32) {
        unsafe { libvlc_sys_local::libvlc_media_player_set_title(self.raw.as_ptr(), title) };
    }

    pub fn full_titles(&self) -> Vec<TitleEntry> {
        let mut ptr: *mut *mut libvlc_sys_local::libvlc_title_description_t = std::ptr::null_mut();
        let count = unsafe {
            libvlc_sys_local::libvlc_media_player_get_full_title_descriptions(
                self.raw.as_ptr(),
                &mut ptr,
            )
        };
        let mut out = Vec::new();
        if count > 0 && !ptr.is_null() {
            unsafe {
                for i in 0..count as usize {
                    let tp = *ptr.add(i);
                    if tp.is_null() {
                        continue;
                    }
                    let t = &*tp;
                    let name = if t.psz_name.is_null() {
                        format!("Title {}", i + 1)
                    } else {
                        CStr::from_ptr(t.psz_name).to_string_lossy().into_owned()
                    };
                    out.push(TitleEntry {
                        duration_ms: t.i_duration,
                        name,
                        is_menu: (t.i_flags & libvlc_sys_local::libvlc_title_menu) != 0,
                        is_interactive: (t.i_flags & libvlc_sys_local::libvlc_title_interactive) != 0,
                    });
                }
                libvlc_sys_local::libvlc_title_descriptions_release(ptr, count as u32);
            }
        }
        out
    }

    pub fn chapter_count(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_media_player_get_chapter_count(self.raw.as_ptr()) }
    }

    pub fn chapter(&self) -> i32 {
        unsafe { libvlc_sys_local::libvlc_media_player_get_chapter(self.raw.as_ptr()) }
    }

    pub fn set_chapter(&self, ch: i32) {
        unsafe { libvlc_sys_local::libvlc_media_player_set_chapter(self.raw.as_ptr(), ch) };
    }

    pub fn next_chapter(&self) {
        unsafe { libvlc_sys_local::libvlc_media_player_next_chapter(self.raw.as_ptr()) };
    }

    pub fn prev_chapter(&self) {
        unsafe { libvlc_sys_local::libvlc_media_player_previous_chapter(self.raw.as_ptr()) };
    }

    pub fn full_chapters(&self, title_index: i32) -> Vec<ChapterEntry> {
        let mut ptr: *mut *mut libvlc_sys_local::libvlc_chapter_description_t = std::ptr::null_mut();
        let count = unsafe {
            libvlc_sys_local::libvlc_media_player_get_full_chapter_descriptions(
                self.raw.as_ptr(),
                title_index,
                &mut ptr,
            )
        };
        let mut out = Vec::new();
        if count > 0 && !ptr.is_null() {
            unsafe {
                for i in 0..count as usize {
                    let cp = *ptr.add(i);
                    if cp.is_null() {
                        continue;
                    }
                    let c = &*cp;
                    let name = if c.psz_name.is_null() {
                        format!("Chapter {}", i + 1)
                    } else {
                        CStr::from_ptr(c.psz_name).to_string_lossy().into_owned()
                    };
                    out.push(ChapterEntry {
                        time_offset_ms: c.i_time_offset,
                        duration_ms: c.i_duration,
                        name,
                    });
                }
                libvlc_sys_local::libvlc_chapter_descriptions_release(ptr, count as u32);
            }
        }
        out
    }

    pub fn navigate(&self, mode: NavigateMode) {
        let raw = match mode {
            NavigateMode::Activate => libvlc_sys_local::libvlc_navigate_mode_t_libvlc_navigate_activate,
            NavigateMode::Up => libvlc_sys_local::libvlc_navigate_mode_t_libvlc_navigate_up,
            NavigateMode::Down => libvlc_sys_local::libvlc_navigate_mode_t_libvlc_navigate_down,
            NavigateMode::Left => libvlc_sys_local::libvlc_navigate_mode_t_libvlc_navigate_left,
            NavigateMode::Right => libvlc_sys_local::libvlc_navigate_mode_t_libvlc_navigate_right,
            NavigateMode::Popup => libvlc_sys_local::libvlc_navigate_mode_t_libvlc_navigate_popup,
        };
        unsafe { libvlc_sys_local::libvlc_media_player_navigate(self.raw.as_ptr(), raw) };
    }

    // --- Renderer ---
    pub fn set_renderer(&self, item: Option<&RendererItem>) -> Result<(), VlcError> {
        let ptr = item.map_or(std::ptr::null_mut(), |i| i.as_ptr());
        let rc = unsafe { libvlc_sys_local::libvlc_media_player_set_renderer(self.raw.as_ptr(), ptr) };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_media_player_set_renderer",
                detail: last_errmsg(),
            })
        }
    }
}

impl Drop for MediaPlayer {
    fn drop(&mut self) {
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
