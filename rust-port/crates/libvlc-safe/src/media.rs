use std::ffi::{CStr, CString};
use std::path::Path;
use std::ptr::NonNull;

use crate::error::{VlcError, last_errmsg};
use crate::instance::VlcInstance;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaKey {
    Title,
    Artist,
    Genre,
    Copyright,
    Album,
    TrackNumber,
    Description,
    Rating,
    Date,
    Setting,
    Url,
    Language,
    NowPlaying,
    Publisher,
    EncodedBy,
    ArtworkUrl,
    TrackId,
    TrackTotal,
    Director,
    Season,
    Episode,
    ShowName,
    Actors,
    AlbumArtist,
    DiscNumber,
    DiscTotal,
}

impl MetaKey {
    fn to_raw(self) -> libvlc_sys_local::libvlc_meta_t {
        match self {
            MetaKey::Title => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Title,
            MetaKey::Artist => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Artist,
            MetaKey::Genre => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Genre,
            MetaKey::Copyright => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Copyright,
            MetaKey::Album => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Album,
            MetaKey::TrackNumber => libvlc_sys_local::libvlc_meta_t_libvlc_meta_TrackNumber,
            MetaKey::Description => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Description,
            MetaKey::Rating => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Rating,
            MetaKey::Date => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Date,
            MetaKey::Setting => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Setting,
            MetaKey::Url => libvlc_sys_local::libvlc_meta_t_libvlc_meta_URL,
            MetaKey::Language => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Language,
            MetaKey::NowPlaying => libvlc_sys_local::libvlc_meta_t_libvlc_meta_NowPlaying,
            MetaKey::Publisher => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Publisher,
            MetaKey::EncodedBy => libvlc_sys_local::libvlc_meta_t_libvlc_meta_EncodedBy,
            MetaKey::ArtworkUrl => libvlc_sys_local::libvlc_meta_t_libvlc_meta_ArtworkURL,
            MetaKey::TrackId => libvlc_sys_local::libvlc_meta_t_libvlc_meta_TrackID,
            MetaKey::TrackTotal => libvlc_sys_local::libvlc_meta_t_libvlc_meta_TrackTotal,
            MetaKey::Director => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Director,
            MetaKey::Season => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Season,
            MetaKey::Episode => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Episode,
            MetaKey::ShowName => libvlc_sys_local::libvlc_meta_t_libvlc_meta_ShowName,
            MetaKey::Actors => libvlc_sys_local::libvlc_meta_t_libvlc_meta_Actors,
            MetaKey::AlbumArtist => libvlc_sys_local::libvlc_meta_t_libvlc_meta_AlbumArtist,
            MetaKey::DiscNumber => libvlc_sys_local::libvlc_meta_t_libvlc_meta_DiscNumber,
            MetaKey::DiscTotal => libvlc_sys_local::libvlc_meta_t_libvlc_meta_DiscTotal,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct MediaStats {
    pub read_bytes: i32,
    pub input_bitrate: f32,
    pub demux_read_bytes: i32,
    pub demux_bitrate: f32,
    pub demux_corrupted: i32,
    pub demux_discontinuity: i32,
    pub decoded_video: i32,
    pub decoded_audio: i32,
    pub displayed_pictures: i32,
    pub lost_pictures: i32,
    pub played_abuffers: i32,
    pub lost_abuffers: i32,
    pub sent_packets: i32,
    pub sent_bytes: i32,
    pub send_bitrate: f32,
}

#[derive(Debug, Clone)]
pub enum TrackKindInfo {
    Audio { channels: u32, rate: u32 },
    Video {
        width: u32,
        height: u32,
        fps_num: u32,
        fps_den: u32,
        sar_num: u32,
        sar_den: u32,
        projection: u32,
    },
    Subtitle { encoding: String },
    Unknown,
}

#[derive(Debug, Clone)]
pub struct MediaTrackInfo {
    pub id: i32,
    pub codec_name: String,
    pub fourcc: String,
    pub bitrate: u32,
    pub language: String,
    pub description: String,
    pub detail: TrackKindInfo,
}

#[derive(Debug, Clone)]
pub struct SubitemInfo {
    pub mrl: String,
    pub title: String,
    pub duration_ms: i64,
}

pub struct Media {
    raw: NonNull<libvlc_sys_local::libvlc_media_t>,
}

// SAFETY: libvlc_media_t is refcounted and safe to transfer across threads.
unsafe impl Send for Media {}

fn fourcc_to_string(fc: u32) -> String {
    let bytes = fc.to_le_bytes();
    bytes
        .iter()
        .map(|&b| {
            if b.is_ascii_graphic() || b == b' ' {
                b as char
            } else {
                '.'
            }
        })
        .collect()
}

impl Media {
    pub fn from_path(instance: &VlcInstance, path: &Path) -> Result<Self, VlcError> {
        let s = path.to_string_lossy();
        let c = CString::new(s.as_ref())?;
        let raw = unsafe { libvlc_sys_local::libvlc_media_new_path(instance.as_ptr(), c.as_ptr()) };
        NonNull::new(raw)
            .map(|raw| Self { raw })
            .ok_or_else(|| VlcError::MediaCreate(s.into_owned(), last_errmsg()))
    }

    pub fn from_location(instance: &VlcInstance, mrl: &str) -> Result<Self, VlcError> {
        let c = CString::new(mrl)?;
        let raw =
            unsafe { libvlc_sys_local::libvlc_media_new_location(instance.as_ptr(), c.as_ptr()) };
        NonNull::new(raw)
            .map(|raw| Self { raw })
            .ok_or_else(|| VlcError::MediaCreate(mrl.to_owned(), last_errmsg()))
    }

    pub fn from_raw_retained(ptr: *mut libvlc_sys_local::libvlc_media_t) -> Option<Self> {
        NonNull::new(ptr).map(|raw| {
            unsafe { libvlc_sys_local::libvlc_media_retain(raw.as_ptr()) };
            Self { raw }
        })
    }

    pub fn add_option(&self, option: &str) -> Result<(), VlcError> {
        let c = CString::new(option)?;
        unsafe { libvlc_sys_local::libvlc_media_add_option(self.raw.as_ptr(), c.as_ptr()) };
        Ok(())
    }

    pub fn add_subtitle_slave(&self, uri: &str, priority: u32) -> Result<(), VlcError> {
        let c = CString::new(uri)?;
        let rc = unsafe {
            libvlc_sys_local::libvlc_media_slaves_add(
                self.raw.as_ptr(),
                libvlc_sys_local::libvlc_media_slave_type_t_libvlc_media_slave_type_subtitle,
                priority,
                c.as_ptr(),
            )
        };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_media_slaves_add",
                detail: last_errmsg(),
            })
        }
    }

    pub fn mrl(&self) -> Option<String> {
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
        unsafe { libvlc_sys_local::libvlc_media_get_duration(self.raw.as_ptr()) }
    }

    pub fn meta(&self, key: MetaKey) -> Option<String> {
        unsafe {
            let p = libvlc_sys_local::libvlc_media_get_meta(self.raw.as_ptr(), key.to_raw());
            if p.is_null() {
                return None;
            }
            let out = CStr::from_ptr(p).to_string_lossy().into_owned();
            libvlc_sys_local::libvlc_free(p.cast());
            Some(out)
        }
    }

    pub fn set_meta(&self, key: MetaKey, value: &str) -> Result<(), VlcError> {
        let c = CString::new(value)?;
        unsafe {
            libvlc_sys_local::libvlc_media_set_meta(self.raw.as_ptr(), key.to_raw(), c.as_ptr());
        }
        Ok(())
    }

    pub fn save_meta(&self) -> bool {
        unsafe { libvlc_sys_local::libvlc_media_save_meta(self.raw.as_ptr()) != 0 }
    }

    pub fn parse_async(&self, parse_network: bool, fetch_network: bool, timeout_ms: i32) -> Result<(), VlcError> {
        let mut flags = libvlc_sys_local::libvlc_media_parse_flag_t_libvlc_media_parse_local
            | libvlc_sys_local::libvlc_media_parse_flag_t_libvlc_media_fetch_local;
        if parse_network {
            flags |= libvlc_sys_local::libvlc_media_parse_flag_t_libvlc_media_parse_network;
        }
        if fetch_network {
            flags |= libvlc_sys_local::libvlc_media_parse_flag_t_libvlc_media_fetch_network;
        }
        let rc = unsafe {
            libvlc_sys_local::libvlc_media_parse_with_options(
                self.raw.as_ptr(),
                flags as libvlc_sys_local::libvlc_media_parse_flag_t,
                timeout_ms,
            )
        };
        if rc == 0 {
            Ok(())
        } else {
            Err(VlcError::OperationFailed {
                op: "libvlc_media_parse_with_options",
                detail: last_errmsg(),
            })
        }
    }

    pub fn is_parsed(&self) -> bool {
        let st = unsafe { libvlc_sys_local::libvlc_media_get_parsed_status(self.raw.as_ptr()) };
        st == libvlc_sys_local::libvlc_media_parsed_status_t_libvlc_media_parsed_status_done
    }

    pub fn stats(&self) -> Option<MediaStats> {
        let mut raw: libvlc_sys_local::libvlc_media_stats_t = unsafe { std::mem::zeroed() };
        let ok = unsafe { libvlc_sys_local::libvlc_media_get_stats(self.raw.as_ptr(), &mut raw) };
        if ok != 0 {
            Some(MediaStats {
                read_bytes: raw.i_read_bytes,
                input_bitrate: raw.f_input_bitrate,
                demux_read_bytes: raw.i_demux_read_bytes,
                demux_bitrate: raw.f_demux_bitrate,
                demux_corrupted: raw.i_demux_corrupted,
                demux_discontinuity: raw.i_demux_discontinuity,
                decoded_video: raw.i_decoded_video,
                decoded_audio: raw.i_decoded_audio,
                displayed_pictures: raw.i_displayed_pictures,
                lost_pictures: raw.i_lost_pictures,
                played_abuffers: raw.i_played_abuffers,
                lost_abuffers: raw.i_lost_abuffers,
                sent_packets: raw.i_sent_packets,
                sent_bytes: raw.i_sent_bytes,
                send_bitrate: raw.f_send_bitrate,
            })
        } else {
            None
        }
    }

    pub fn tracks(&self) -> Vec<MediaTrackInfo> {
        let mut raw_ptr: *mut *mut libvlc_sys_local::libvlc_media_track_t = std::ptr::null_mut();
        let count =
            unsafe { libvlc_sys_local::libvlc_media_tracks_get(self.raw.as_ptr(), &mut raw_ptr) };
        let mut out = Vec::new();
        if count > 0 && !raw_ptr.is_null() {
            unsafe {
                for i in 0..count as usize {
                    let tp = *raw_ptr.add(i);
                    if tp.is_null() {
                        continue;
                    }
                    let t = &*tp;
                    let cdesc = libvlc_sys_local::libvlc_media_get_codec_description(
                        t.i_type, t.i_codec,
                    );
                    let codec_name = if cdesc.is_null() {
                        fourcc_to_string(t.i_codec)
                    } else {
                        CStr::from_ptr(cdesc).to_string_lossy().into_owned()
                    };
                    let language = if t.psz_language.is_null() {
                        String::new()
                    } else {
                        CStr::from_ptr(t.psz_language).to_string_lossy().into_owned()
                    };
                    let description = if t.psz_description.is_null() {
                        String::new()
                    } else {
                        CStr::from_ptr(t.psz_description)
                            .to_string_lossy()
                            .into_owned()
                    };
                    let detail = match t.i_type {
                        x if x
                            == libvlc_sys_local::libvlc_track_type_t_libvlc_track_audio =>
                        {
                            let a = t.__bindgen_anon_1.audio;
                            if a.is_null() {
                                TrackKindInfo::Unknown
                            } else {
                                TrackKindInfo::Audio {
                                    channels: (*a).i_channels,
                                    rate: (*a).i_rate,
                                }
                            }
                        }
                        x if x
                            == libvlc_sys_local::libvlc_track_type_t_libvlc_track_video =>
                        {
                            let v = t.__bindgen_anon_1.video;
                            if v.is_null() {
                                TrackKindInfo::Unknown
                            } else {
                                TrackKindInfo::Video {
                                    width: (*v).i_width,
                                    height: (*v).i_height,
                                    fps_num: (*v).i_frame_rate_num,
                                    fps_den: (*v).i_frame_rate_den,
                                    sar_num: (*v).i_sar_num,
                                    sar_den: (*v).i_sar_den,
                                    projection: (*v).i_projection as u32,
                                }
                            }
                        }
                        x if x
                            == libvlc_sys_local::libvlc_track_type_t_libvlc_track_text =>
                        {
                            let s = t.__bindgen_anon_1.subtitle;
                            let encoding = if s.is_null() || (*s).psz_encoding.is_null() {
                                String::new()
                            } else {
                                CStr::from_ptr((*s).psz_encoding)
                                    .to_string_lossy()
                                    .into_owned()
                            };
                            TrackKindInfo::Subtitle { encoding }
                        }
                        _ => TrackKindInfo::Unknown,
                    };
                    out.push(MediaTrackInfo {
                        id: t.i_id,
                        codec_name,
                        fourcc: fourcc_to_string(t.i_codec),
                        bitrate: t.i_bitrate,
                        language,
                        description,
                        detail,
                    });
                }
                libvlc_sys_local::libvlc_media_tracks_release(raw_ptr, count);
            }
        }
        out
    }

    pub fn subitems(&self) -> Vec<SubitemInfo> {
        let mut out = Vec::new();
        unsafe {
            let list = libvlc_sys_local::libvlc_media_subitems(self.raw.as_ptr());
            if list.is_null() {
                return out;
            }
            libvlc_sys_local::libvlc_media_list_lock(list);
            let count = libvlc_sys_local::libvlc_media_list_count(list);
            for i in 0..count {
                let item = libvlc_sys_local::libvlc_media_list_item_at_index(list, i);
                if !item.is_null() {
                    let m = Media {
                        raw: NonNull::new_unchecked(item),
                    };
                    if let Some(mrl) = m.mrl() {
                        out.push(SubitemInfo {
                            title: m.meta(MetaKey::Title).unwrap_or_default(),
                            duration_ms: m.duration_ms(),
                            mrl,
                        });
                    }
                    // `m` drops and releases item ref.
                }
            }
            libvlc_sys_local::libvlc_media_list_unlock(list);
            libvlc_sys_local::libvlc_media_list_release(list);
        }
        out
    }

    pub(crate) fn as_ptr(&self) -> *mut libvlc_sys_local::libvlc_media_t {
        self.raw.as_ptr()
    }
}

impl Drop for Media {
    fn drop(&mut self) {
        unsafe {
            libvlc_sys_local::libvlc_media_release(self.raw.as_ptr());
        }
    }
}
