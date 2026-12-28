use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::hotkeys::{HotkeyEntry, default_hotkeys};
use crate::i18n::Language;
use crate::playback::ContinuePlaybackMode;
use crate::sout::TranscodeProfile;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotifyMode {
    Never,
    #[default]
    Minimized,
    Always,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WheelMode {
    #[default]
    Volume,
    Seek,
    Ignore,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioFxSettings {
    pub eq_enabled: bool,
    pub eq_preset_index: i32,
    pub eq_preamp: f32,
    pub eq_bands: [f32; 10],
    pub eq_two_pass: bool,
    pub compressor_enabled: bool,
    pub compressor_rms_peak: f32,
    pub compressor_attack: f32,
    pub compressor_release: f32,
    pub compressor_threshold: f32,
    pub compressor_ratio: f32,
    pub compressor_knee: f32,
    pub compressor_makeup_gain: f32,
    pub spatializer_enabled: bool,
    pub spatializer_roomsize: f32,
    pub spatializer_width: f32,
    pub spatializer_wet: f32,
    pub spatializer_dry: f32,
    pub spatializer_damp: f32,
    pub stereo_widen_enabled: bool,
    pub stereo_widen_delay: f32,
    pub stereo_widen_feedback: f32,
    pub stereo_widen_crossfeed: f32,
    pub stereo_widen_dry_mix: f32,
    pub norm_enabled: bool,
    pub norm_max_level: f32,
    pub pitch_enabled: bool,
    pub pitch_semitones: f32,
}

impl Default for AudioFxSettings {
    fn default() -> Self {
        Self {
            eq_enabled: false,
            eq_preset_index: 0,
            eq_preamp: 12.0,
            eq_bands: [0.0; 10],
            eq_two_pass: false,
            compressor_enabled: false,
            compressor_rms_peak: 0.2,
            compressor_attack: 25.0,
            compressor_release: 100.0,
            compressor_threshold: -11.0,
            compressor_ratio: 4.0,
            compressor_knee: 5.0,
            compressor_makeup_gain: 7.0,
            spatializer_enabled: false,
            spatializer_roomsize: 0.85,
            spatializer_width: 1.0,
            spatializer_wet: 0.4,
            spatializer_dry: 0.5,
            spatializer_damp: 0.5,
            stereo_widen_enabled: false,
            stereo_widen_delay: 20.0,
            stereo_widen_feedback: 0.3,
            stereo_widen_crossfeed: 0.3,
            stereo_widen_dry_mix: 0.8,
            norm_enabled: false,
            norm_max_level: 2.0,
            pitch_enabled: false,
            pitch_semitones: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoFxSettings {
    pub adjust_enabled: bool,
    pub contrast: f32,
    pub brightness: f32,
    pub hue: i32,
    pub saturation: f32,
    pub gamma: f32,
    pub sharpen_enabled: bool,
    pub sharpen_sigma: f32,
    pub gradfun_enabled: bool,
    pub grain_enabled: bool,
    pub sepia_enabled: bool,
    pub sepia_intensity: i32,
    pub invert_enabled: bool,
    pub posterize_enabled: bool,
    pub cartoon_enabled: bool,
    pub mirror_enabled: bool,
    pub psychedelic_enabled: bool,
    pub ripple_enabled: bool,
    pub wave_enabled: bool,
    pub anaglyph_enabled: bool,
    pub motiondetect_enabled: bool,
    pub gaussianblur_enabled: bool,
    pub gaussianblur_sigma: f32,
    pub motionblur_enabled: bool,
    pub antiflicker_enabled: bool,
    pub hqdn3d_enabled: bool,
    pub colorthres_enabled: bool,
    pub extract_enabled: bool,
    pub gradient_enabled: bool,
    pub transform_enabled: bool,
    pub transform_type: String,
    pub rotate_enabled: bool,
    pub rotate_angle: f32,
    pub puzzle_enabled: bool,
    pub magnify_enabled: bool,
    pub clone_enabled: bool,
    pub wall_enabled: bool,
    pub erase_enabled: bool,
    pub marquee_enabled: bool,
    pub marquee_text: String,
    pub marquee_position: i32,
    pub marquee_opacity: i32,
    pub logo_enabled: bool,
    pub logo_file: String,
    pub logo_opacity: i32,
    pub logo_position: i32,
}

impl Default for VideoFxSettings {
    fn default() -> Self {
        Self {
            adjust_enabled: false,
            contrast: 1.0,
            brightness: 1.0,
            hue: 0,
            saturation: 1.0,
            gamma: 1.0,
            sharpen_enabled: false,
            sharpen_sigma: 0.05,
            gradfun_enabled: false,
            grain_enabled: false,
            sepia_enabled: false,
            sepia_intensity: 120,
            invert_enabled: false,
            posterize_enabled: false,
            cartoon_enabled: false,
            mirror_enabled: false,
            psychedelic_enabled: false,
            ripple_enabled: false,
            wave_enabled: false,
            anaglyph_enabled: false,
            motiondetect_enabled: false,
            gaussianblur_enabled: false,
            gaussianblur_sigma: 2.0,
            motionblur_enabled: false,
            antiflicker_enabled: false,
            hqdn3d_enabled: false,
            colorthres_enabled: false,
            extract_enabled: false,
            gradient_enabled: false,
            transform_enabled: false,
            transform_type: "90".to_owned(),
            rotate_enabled: false,
            rotate_angle: 0.0,
            puzzle_enabled: false,
            magnify_enabled: false,
            clone_enabled: false,
            wall_enabled: false,
            erase_enabled: false,
            marquee_enabled: false,
            marquee_text: String::new(),
            marquee_position: 0,
            marquee_opacity: 255,
            logo_enabled: false,
            logo_file: String::new(),
            logo_opacity: 255,
            logo_position: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolbarLayout {
    pub main_buttons: Vec<String>,
    pub fsc_buttons: Vec<String>,
}

impl Default for ToolbarLayout {
    fn default() -> Self {
        Self {
            main_buttons: vec![
                "open", "play_pause", "prev", "stop", "next", "fullscreen", "playlist", "ab_loop",
                "snapshot", "record",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
            fsc_buttons: vec!["play_pause", "prev", "stop", "next", "exit_fullscreen"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowState {
    pub width: u32,
    pub height: u32,
    pub playlist_visible: bool,
    pub playlist_docked: bool,
    pub status_bar_visible: bool,
    pub adv_controls_visible: bool,
    pub minimal_view: bool,
    pub always_on_top: bool,
    pub fsc_full_width: bool,
    pub last_dir: String,
    pub last_playlist_ext: String,
    pub net_mrls: Vec<String>,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            width: 980,
            height: 620,
            playlist_visible: false,
            playlist_docked: true,
            status_bar_visible: true,
            adv_controls_visible: false,
            minimal_view: false,
            always_on_top: false,
            fsc_full_width: false,
            last_dir: String::new(),
            last_playlist_ext: "xspf".to_owned(),
            net_mrls: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    // First-run & privacy (Q-013: no VideoLAN updater polling!)
    pub first_run_done: bool,
    pub metadata_network_access: bool,

    // Interface
    pub language: Language,
    pub theme: ThemeMode,
    pub embed_video: bool,
    pub auto_resize_video: bool,
    pub show_fsc: bool,
    pub mouse_hide_timeout_ms: u32,
    pub systray_enabled: bool,
    pub close_to_tray: bool,
    pub notify_mode: NotifyMode,
    pub pause_minimized: bool,
    pub play_and_pause: bool,
    pub play_and_exit: bool,
    pub one_instance: bool,
    pub playlist_enqueue: bool,
    pub recent_enabled: bool,
    pub recent_filter_regex: String,
    pub continue_mode: ContinuePlaybackMode,
    pub input_title_format: String,
    pub max_volume: i32,
    pub remember_volume: bool,
    pub default_volume: i32,

    // Audio
    pub audio_enabled: bool,
    pub aout_module: String,
    pub spdif: bool,
    pub audio_language: String,
    pub replay_gain_mode: String,
    pub audio_time_stretch: bool,
    pub audio_visual: String,
    pub lastfm_enabled: bool,
    pub lastfm_username: String,
    pub lastfm_password: String,
    pub acoustid_api_key: String,

    // Video
    pub video_enabled: bool,
    pub start_fullscreen: bool,
    pub window_deco: bool,
    pub vout_module: String,
    pub deinterlace_mode: String,
    pub aspect_ratio: String,
    pub snapshot_dir: String,
    pub snapshot_prefix: String,
    pub snapshot_format: String,
    pub snapshot_sequential: bool,

    // Subtitles & OSD
    pub osd_enabled: bool,
    pub video_title_show: bool,
    pub video_title_position: i32,
    pub spu_enabled: bool,
    pub sub_encoding: String,
    pub sub_language: String,
    pub sub_text_scale: i32,
    pub sub_margin: i32,
    pub sub_font: String,
    pub sub_font_size: i32,
    pub sub_color: u32,
    pub sub_outline_thickness: i32,
    pub sub_bg_opacity: i32,
    pub vbi_opaque: bool,

    // Input & Codecs
    pub default_dvd_device: String,
    pub record_dir: String,
    pub http_proxy: String,
    pub avi_index_mode: i32,
    pub rtsp_tcp: bool,
    pub avcodec_hw: String,
    pub avcodec_fast: bool,
    pub avcodec_skip_loop_filter: i32,
    #[serde(default)]
    pub low_end_mode: bool,
    pub file_caching_ms: u32,
    pub network_caching_ms: u32,
    pub disc_caching_ms: u32,
    pub live_caching_ms: u32,
    pub ignore_filetypes: String,
    pub recursive_mode: String,

    // Hotkeys & Wheel
    pub hotkeys: Vec<HotkeyEntry>,
    pub wheel_y_mode: WheelMode,
    pub wheel_x_mode: WheelMode,
    pub disable_volume_keys: bool,

    // FX, Podcasts, Custom profiles, All options, Toolbar, Window
    pub audio_fx: AudioFxSettings,
    pub video_fx: VideoFxSettings,
    pub podcast_urls: Vec<String>,
    pub custom_profiles: Vec<TranscodeProfile>,
    pub extra_vlc_options: BTreeMap<String, String>,
    pub toolbar: ToolbarLayout,
    pub window: WindowState,
}

/// Redact secrets in Debug formatting so credentials are never printed in logs.
impl fmt::Debug for AppSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppSettings")
            .field("language", &self.language)
            .field("theme", &self.theme)
            .field("lastfm_enabled", &self.lastfm_enabled)
            .field("lastfm_password", &if self.lastfm_password.is_empty() { "" } else { "<redacted>" })
            .field("acoustid_api_key", &if self.acoustid_api_key.is_empty() { "" } else { "<redacted>" })
            .field("extra_vlc_options_len", &self.extra_vlc_options.len())
            .finish()
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            first_run_done: false,
            metadata_network_access: false,
            language: Language::En,
            theme: ThemeMode::Dark,
            embed_video: true,
            auto_resize_video: false,
            show_fsc: true,
            mouse_hide_timeout_ms: 1000,
            systray_enabled: true,
            close_to_tray: false,
            notify_mode: NotifyMode::Minimized,
            pause_minimized: false,
            play_and_pause: false,
            play_and_exit: false,
            one_instance: true,
            playlist_enqueue: false,
            recent_enabled: true,
            recent_filter_regex: String::new(),
            continue_mode: ContinuePlaybackMode::Ask,
            input_title_format: "$Z".to_owned(),
            max_volume: 200,
            remember_volume: true,
            default_volume: 100,
            audio_enabled: true,
            aout_module: String::new(),
            spdif: false,
            audio_language: String::new(),
            replay_gain_mode: "none".to_owned(),
            audio_time_stretch: true,
            audio_visual: "none".to_owned(),
            lastfm_enabled: false,
            lastfm_username: String::new(),
            lastfm_password: String::new(),
            acoustid_api_key: String::new(),
            video_enabled: true,
            start_fullscreen: false,
            window_deco: true,
            vout_module: String::new(),
            deinterlace_mode: "auto".to_owned(),
            aspect_ratio: String::new(),
            snapshot_dir: String::new(),
            snapshot_prefix: "rustplay-snap-".to_owned(),
            snapshot_format: "png".to_owned(),
            snapshot_sequential: false,
            osd_enabled: true,
            video_title_show: true,
            video_title_position: 8,
            spu_enabled: true,
            sub_encoding: String::new(),
            sub_language: String::new(),
            sub_text_scale: 100,
            sub_margin: 0,
            sub_font: "Arial".to_owned(),
            sub_font_size: 0,
            sub_color: 0x00FF_FFFF,
            sub_outline_thickness: 4,
            sub_bg_opacity: 0,
            vbi_opaque: true,
            default_dvd_device: String::new(),
            record_dir: String::new(),
            http_proxy: String::new(),
            avi_index_mode: 0,
            rtsp_tcp: false,
            avcodec_hw: "any".to_owned(),
            avcodec_fast: false,
            avcodec_skip_loop_filter: 0,
            low_end_mode: false,
            file_caching_ms: 1000,
            network_caching_ms: 1000,
            disc_caching_ms: 300,
            live_caching_ms: 300,
            ignore_filetypes: "m3u,db,nfo,ini,jpg,jpeg,ljpg,gif,png,pgm,pgmyuv,pbm,pam,tga,bmp,pnm,xpm,xcf,pcx,tif,tiff,lbm,sfv,txt,sub,idx,srt,cue,ssa".to_owned(),
            recursive_mode: "collapse".to_owned(),
            hotkeys: default_hotkeys(),
            wheel_y_mode: WheelMode::Volume,
            wheel_x_mode: WheelMode::Seek,
            disable_volume_keys: false,
            audio_fx: AudioFxSettings::default(),
            video_fx: VideoFxSettings::default(),
            podcast_urls: Vec::new(),
            custom_profiles: Vec::new(),
            extra_vlc_options: BTreeMap::new(),
            toolbar: ToolbarLayout::default(),
            window: WindowState::default(),
        }
    }
}

/// Matches VLC `simple_preferences.cpp:726, 1118` (`Q-004`): C integer division `10/3 == 3`.
pub fn caching_network_from_file(file_caching_ms: u32) -> u32 {
    file_caching_ms.saturating_mul(3)
}

pub fn build_libvlc_args(s: &AppSettings) -> Vec<String> {
    let mut args = vec!["--quiet".to_owned()];

    if !s.audio_enabled {
        args.push("--no-audio".to_owned());
    } else if !s.aout_module.is_empty() {
        args.push(format!("--aout={}", s.aout_module));
    }
    if s.spdif {
        args.push("--spdif".to_owned());
    }
    if !s.audio_language.trim().is_empty() {
        args.push(format!("--audio-language={}", s.audio_language.trim()));
    }
    args.push(format!("--audio-replay-gain-mode={}", s.replay_gain_mode));
    if !s.audio_time_stretch {
        args.push("--no-audio-time-stretch".to_owned());
    }
    if s.audio_visual != "none" && !s.audio_visual.is_empty() {
        args.push(format!("--audio-visual={}", s.audio_visual));
    }
    if s.lastfm_enabled && !s.lastfm_username.trim().is_empty() {
        args.push("--extraintf=audioscrobbler".to_owned());
        args.push(format!("--lastfm-username={}", s.lastfm_username.trim()));
        if !s.lastfm_password.is_empty() {
            args.push(format!("--lastfm-password={}", s.lastfm_password));
        }
    }

    if !s.video_enabled {
        args.push("--no-video".to_owned());
    } else if !s.vout_module.is_empty() {
        args.push(format!("--vout={}", s.vout_module));
    }
    if !s.osd_enabled {
        args.push("--no-osd".to_owned());
    }
    if !s.video_title_show {
        args.push("--no-video-title-show".to_owned());
    } else {
        args.push(format!("--video-title-position={}", s.video_title_position));
    }
    if !s.spu_enabled {
        args.push("--no-spu".to_owned());
    }
    if !s.sub_encoding.trim().is_empty() {
        args.push(format!("--subsdec-encoding={}", s.sub_encoding.trim()));
    }
    if !s.sub_language.trim().is_empty() {
        args.push(format!("--sub-language={}", s.sub_language.trim()));
    }
    args.push(format!("--sub-text-scale={}", s.sub_text_scale.clamp(10, 500)));
    if s.sub_margin != 0 {
        args.push(format!("--sub-margin={}", s.sub_margin));
    }
    if !s.sub_font.trim().is_empty() {
        args.push(format!("--freetype-font={}", s.sub_font.trim()));
    }
    if s.sub_font_size > 0 {
        args.push(format!("--freetype-fontsize={}", s.sub_font_size));
    }
    args.push(format!("--freetype-color={}", s.sub_color));
    args.push(format!("--freetype-outline-thickness={}", s.sub_outline_thickness));
    args.push(format!("--freetype-background-opacity={}", s.sub_bg_opacity.clamp(0, 255)));
    if !s.vbi_opaque {
        args.push("--no-vbi-opaque".to_owned());
    }

    if !s.snapshot_dir.trim().is_empty() {
        args.push(format!("--snapshot-path={}", s.snapshot_dir.trim()));
    }
    if !s.snapshot_prefix.trim().is_empty() {
        args.push(format!("--snapshot-prefix={}", s.snapshot_prefix.trim()));
    }
    args.push(format!("--snapshot-format={}", s.snapshot_format));
    if s.snapshot_sequential {
        args.push("--snapshot-sequential".to_owned());
    }

    if !s.default_dvd_device.trim().is_empty() {
        args.push(format!("--dvd={}", s.default_dvd_device.trim()));
    }
    if !s.record_dir.trim().is_empty() {
        args.push(format!("--input-record-path={}", s.record_dir.trim()));
    }
    if !s.http_proxy.trim().is_empty() {
        args.push(format!("--http-proxy={}", s.http_proxy.trim()));
    }
    args.push(format!("--avi-index={}", s.avi_index_mode));
    if s.rtsp_tcp {
        args.push("--rtsp-tcp".to_owned());
    }
    args.push(format!("--avcodec-hw={}", s.avcodec_hw));
    if s.avcodec_fast || s.low_end_mode {
        args.push("--avcodec-fast".to_owned());
    }
    let skip_loop = if s.low_end_mode && s.avcodec_skip_loop_filter == 0 {
        1
    } else {
        s.avcodec_skip_loop_filter
    };
    args.push(format!("--avcodec-skiploopfilter={skip_loop}"));
    if s.low_end_mode {
        args.push("--drop-late-frames".to_owned());
        args.push("--skip-frames".to_owned());
    }
    args.push(format!("--file-caching={}", s.file_caching_ms));
    args.push(format!("--network-caching={}", s.network_caching_ms));
    args.push(format!("--disc-caching={}", s.disc_caching_ms));
    args.push(format!("--live-caching={}", s.live_caching_ms));
    if s.audio_fx.eq_two_pass {
        args.push("--equalizer-2pass".to_owned());
    }
    if !s.podcast_urls.is_empty() {
        args.push(format!("--podcast-urls={}", s.podcast_urls.join("|")));
    }

    let af = audio_filter_chain(&s.audio_fx);
    if !af.is_empty() {
        args.push(format!("--audio-filter={}", af.join(",")));
    }

    // "All" Preferences overrides (F-099)
    for (k, v) in &s.extra_vlc_options {
        let key = k.trim().trim_start_matches('-');
        if !key.is_empty() {
            args.push(format!("--{key}={v}"));
        }
    }

    args
}

pub fn audio_filter_chain(fx: &AudioFxSettings) -> Vec<&'static str> {
    let mut chain = Vec::new();
    if fx.compressor_enabled {
        chain.push("compressor");
    }
    if fx.spatializer_enabled {
        chain.push("spatializer");
    }
    if fx.stereo_widen_enabled {
        chain.push("stereo_widen");
    }
    if fx.norm_enabled {
        chain.push("normvol");
    }
    if fx.pitch_enabled {
        chain.push("scaletempo_pitch");
    }
    chain
}

pub fn video_filter_chain(fx: &VideoFxSettings) -> Vec<&'static str> {
    let mut chain = Vec::new();
    if fx.sharpen_enabled { chain.push("sharpen"); }
    if fx.gradfun_enabled { chain.push("gradfun"); }
    if fx.grain_enabled { chain.push("grain"); }
    if fx.sepia_enabled { chain.push("sepia"); }
    if fx.invert_enabled { chain.push("invert"); }
    if fx.posterize_enabled { chain.push("posterize"); }
    if fx.cartoon_enabled { chain.push("cartoon"); }
    if fx.mirror_enabled { chain.push("mirror"); }
    if fx.psychedelic_enabled { chain.push("psychedelic"); }
    if fx.ripple_enabled { chain.push("ripple"); }
    if fx.wave_enabled { chain.push("wave"); }
    if fx.anaglyph_enabled { chain.push("anaglyph"); }
    if fx.motiondetect_enabled { chain.push("motiondetect"); }
    if fx.gaussianblur_enabled { chain.push("gaussianblur"); }
    if fx.motionblur_enabled { chain.push("motionblur"); }
    if fx.antiflicker_enabled { chain.push("antiflicker"); }
    if fx.hqdn3d_enabled { chain.push("hqdn3d"); }
    if fx.colorthres_enabled { chain.push("colorthres"); }
    if fx.extract_enabled { chain.push("extract"); }
    if fx.gradient_enabled { chain.push("gradient"); }
    if fx.transform_enabled { chain.push("transform"); }
    if fx.rotate_enabled { chain.push("rotate"); }
    if fx.puzzle_enabled { chain.push("puzzle"); }
    if fx.magnify_enabled { chain.push("magnify"); }
    if fx.clone_enabled { chain.push("clone"); }
    if fx.wall_enabled { chain.push("wall"); }
    if fx.erase_enabled { chain.push("erase"); }
    chain
}

/// Per-media reload options for F-068/F-071/F-074/F-075/F-090 so toggles apply seamlessly at timestamp.
pub fn build_media_fx_options(s: &AppSettings, program_sid: Option<u32>) -> Vec<String> {
    let mut opts = Vec::new();
    let af = audio_filter_chain(&s.audio_fx);
    if !af.is_empty() {
        opts.push(format!(":audio-filter={}", af.join(",")));
        if s.audio_fx.compressor_enabled {
            opts.push(format!(":compressor-rms-peak={:.2}", s.audio_fx.compressor_rms_peak));
            opts.push(format!(":compressor-attack={:.1}", s.audio_fx.compressor_attack));
            opts.push(format!(":compressor-release={:.1}", s.audio_fx.compressor_release));
            opts.push(format!(":compressor-threshold={:.1}", s.audio_fx.compressor_threshold));
            opts.push(format!(":compressor-ratio={:.1}", s.audio_fx.compressor_ratio));
            opts.push(format!(":compressor-knee={:.1}", s.audio_fx.compressor_knee));
            opts.push(format!(":compressor-makeup-gain={:.1}", s.audio_fx.compressor_makeup_gain));
        }
        if s.audio_fx.spatializer_enabled {
            opts.push(format!(":spatializer-roomsize={:.2}", s.audio_fx.spatializer_roomsize));
            opts.push(format!(":spatializer-width={:.2}", s.audio_fx.spatializer_width));
            opts.push(format!(":spatializer-wet={:.2}", s.audio_fx.spatializer_wet));
            opts.push(format!(":spatializer-dry={:.2}", s.audio_fx.spatializer_dry));
            opts.push(format!(":spatializer-damp={:.2}", s.audio_fx.spatializer_damp));
        }
        if s.audio_fx.stereo_widen_enabled {
            opts.push(format!(":stereo-widen-delay={:.1}", s.audio_fx.stereo_widen_delay));
            opts.push(format!(":stereo-widen-feedback={:.2}", s.audio_fx.stereo_widen_feedback));
            opts.push(format!(":stereo-widen-crossfeed={:.2}", s.audio_fx.stereo_widen_crossfeed));
            opts.push(format!(":stereo-widen-dry-mix={:.2}", s.audio_fx.stereo_widen_dry_mix));
        }
        if s.audio_fx.norm_enabled {
            opts.push(format!(":norm-max-level={:.2}", s.audio_fx.norm_max_level));
        }
        if s.audio_fx.pitch_enabled {
            opts.push(format!(":scaletempo-pitch={:.1}", s.audio_fx.pitch_semitones));
        }
    }
    let vf = video_filter_chain(&s.video_fx);
    if !vf.is_empty() {
        opts.push(format!(":video-filter={}", vf.join(":")));
        if s.video_fx.sharpen_enabled {
            opts.push(format!(":sharpen-sigma={:.2}", s.video_fx.sharpen_sigma));
        }
        if s.video_fx.sepia_enabled {
            opts.push(format!(":sepia-intensity={}", s.video_fx.sepia_intensity));
        }
        if s.video_fx.gaussianblur_enabled {
            opts.push(format!(":gaussianblur-sigma={:.1}", s.video_fx.gaussianblur_sigma));
        }
        if s.video_fx.transform_enabled {
            opts.push(format!(":transform-type={}", s.video_fx.transform_type));
        }
        if s.video_fx.rotate_enabled {
            opts.push(format!(":rotate-angle={:.1}", s.video_fx.rotate_angle));
        }
    }
    opts.push(format!(":sub-text-scale={}", s.sub_text_scale.clamp(10, 500)));
    opts.push(format!(":sub-margin={}", s.sub_margin));
    if s.audio_visual != "none" && !s.audio_visual.is_empty() {
        opts.push(format!(":audio-visual={}", s.audio_visual));
    }
    if let Some(sid) = program_sid {
        opts.push(format!(":program={sid}"));
    }
    opts
}
