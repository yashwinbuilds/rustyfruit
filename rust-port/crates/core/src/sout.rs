use serde::{Deserialize, Serialize};

/// Convert/Stream profile (`components/sout/profiles.hpp`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeProfile {
    pub name: String,
    pub mux: String,
    pub video_enable: bool,
    pub video_codec: String,
    pub video_bitrate: u32,
    pub video_width: u32,
    pub video_height: u32,
    pub video_framerate: u32,
    pub audio_enable: bool,
    pub audio_codec: String,
    pub audio_bitrate: u32,
    pub audio_channels: u32,
    pub audio_samplerate: u32,
    pub subtitle_enable: bool,
    pub subtitle_codec: String,
    pub custom_video: String,
}

impl TranscodeProfile {
    pub fn from_vlc_value(name: &str, spec: &str) -> Self {
        let mut p = Self {
            name: name.to_owned(),
            mux: "mp4".to_owned(),
            video_enable: false,
            video_codec: String::new(),
            video_bitrate: 0,
            video_width: 0,
            video_height: 0,
            video_framerate: 0,
            audio_enable: false,
            audio_codec: String::new(),
            audio_bitrate: 128,
            audio_channels: 2,
            audio_samplerate: 44100,
            subtitle_enable: false,
            subtitle_codec: String::new(),
            custom_video: String::new(),
        };
        for pair in spec.split(';') {
            if let Some((k, v)) = pair.split_once('=') {
                match k {
                    "muxer_mux" => p.mux = v.to_owned(),
                    "video_enable" => p.video_enable = v == "yes",
                    "video_codec" => p.video_codec = v.to_owned(),
                    "vcodec_bitrate" => p.video_bitrate = v.parse().unwrap_or(0),
                    "vcodec_width" => p.video_width = v.parse().unwrap_or(0),
                    "vcodec_height" => p.video_height = v.parse().unwrap_or(0),
                    "vcodec_framerate" => p.video_framerate = v.parse().unwrap_or(0),
                    "vcodec_custom" => {
                        p.custom_video = percent_encoding::percent_decode_str(v)
                            .decode_utf8_lossy()
                            .into_owned()
                    }
                    "audio_enable" => p.audio_enable = v == "yes",
                    "audio_codec" => p.audio_codec = v.to_owned(),
                    "acodec_bitrate" => p.audio_bitrate = v.parse().unwrap_or(128),
                    "acodec_channels" => p.audio_channels = v.parse().unwrap_or(2),
                    "acodec_samplerate" => p.audio_samplerate = v.parse().unwrap_or(44100),
                    "subtitles_enable" => p.subtitle_enable = v == "yes",
                    "subtitles_codec" => p.subtitle_codec = v.to_owned(),
                    _ => {}
                }
            }
        }
        p
    }
}

/// Exact 23 built-in profiles from VLC 3.0.24 `modules/gui/qt/components/sout/profiles.hpp`.
pub fn builtin_profiles() -> Vec<TranscodeProfile> {
    let raw: &[(&str, &str)] = &[
        ("Video - H.264 + MP3 (MP4)", "audio_enable=yes;audio_codec=mpga;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=0;vcodec_qp=0;vcodec_framerate=0;vcodec_width=0;vcodec_height=0;muxer_mux=mp4"),
        ("Video - VP80 + Vorbis (Webm)", "video_enable=yes;video_codec=VP80;vcodec_bitrate=2000;vcodec_framerate=0;vcodec_width=0;vcodec_height=0;audio_enable=yes;audio_codec=vorb;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;muxer_mux=webm"),
        ("Video - H.264 + MP3 (TS)", "audio_enable=yes;audio_codec=mpga;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=800;vcodec_qp=0;vcodec_framerate=0;vcodec_width=0;vcodec_height=0;muxer_mux=ts"),
        ("Video - H.265 + MP3 (MP4)", "audio_enable=yes;audio_codec=mpga;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=hevc;vcodec_bitrate=0;vcodec_framerate=0;vcodec_width=0;vcodec_height=0;muxer_mux=mp4"),
        ("Video - Theora + Vorbis (OGG)", "audio_enable=yes;audio_codec=vorb;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=theo;vcodec_bitrate=800;vcodec_framerate=0;vcodec_width=0;vcodec_height=0;muxer_mux=ogg"),
        ("Video - MPEG-2 + MPGA (TS)", "audio_enable=yes;audio_codec=mpga;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=mp2v;vcodec_bitrate=800;vcodec_framerate=0;vcodec_width=0;vcodec_height=0;muxer_mux=ts"),
        ("Video - Dirac + MP3 (TS)", "video_enable=yes;video_codec=drac;vcodec_bitrate=800;vcodec_framerate=0;vcodec_width=0;vcodec_height=0;audio_enable=yes;audio_codec=mpga;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;muxer_mux=ts"),
        ("Video - WMV + WMA (ASF)", "audio_enable=yes;audio_codec=wma2;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=WMV2;vcodec_bitrate=800;vcodec_framerate=0;vcodec_width=0;vcodec_height=0;muxer_mux=asf"),
        ("Video - DIV3 + MP3 (ASF)", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=DIV3;vcodec_bitrate=800;vcodec_framerate=0;vcodec_width=0;vcodec_height=0;muxer_mux=asf"),
        ("Audio - Vorbis (OGG)", "audio_enable=yes;audio_codec=vorb;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;muxer_mux=ogg"),
        ("Audio - MP3", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;muxer_mux=mp3"),
        ("Audio - FLAC", "audio_enable=yes;audio_codec=flac;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;muxer_mux=flac"),
        ("Audio - CD", "audio_enable=yes;audio_codec=s16l;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;muxer_mux=wav"),
        ("Video for MPEG4 720p TV/device", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=192;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=1500;vcodec_qp=0;vcodec_framerate=0;vcodec_width=1280;vcodec_height=720;muxer_mux=mp4"),
        ("Video for MPEG4 1080p TV/device", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=192;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=3500;vcodec_qp=0;vcodec_framerate=0;vcodec_width=1920;vcodec_height=1080;muxer_mux=mp4"),
        ("Video for DivX compatible player", "video_enable=yes;video_codec=DIV3;vcodec_bitrate=900;vcodec_framerate=0;vcodec_width=720;vcodec_height=576;audio_enable=yes;audio_codec=mp3;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;muxer_mux=avi"),
        ("Video for iPod SD", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=600;vcodec_qp=0;vcodec_framerate=0;vcodec_width=320;vcodec_height=180;muxer_mux=mp4"),
        ("Video for iPod HD/iPhone/PSP", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=700;vcodec_qp=0;vcodec_framerate=0;vcodec_width=480;vcodec_height=272;muxer_mux=mp4"),
        ("Video for Android SD Low", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=24;acodec_channels=1;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=56;vcodec_qp=0;vcodec_framerate=12;vcodec_width=176;vcodec_height=144;vcodec_custom=profile%3Dbaseline;muxer_mux=mp4"),
        ("Video for Android SD High", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=500;vcodec_qp=0;vcodec_framerate=0;vcodec_width=480;vcodec_height=360;vcodec_custom=profile%3Dbaseline;muxer_mux=mp4"),
        ("Video for Android HD", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=192;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=2000;vcodec_qp=0;vcodec_framerate=0;vcodec_width=1280;vcodec_height=720;vcodec_custom=profile%3Dbaseline;muxer_mux=mp4"),
        ("Video for Youtube SD", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=800;vcodec_qp=0;vcodec_framerate=0;vcodec_width=640;vcodec_height=480;muxer_mux=mp4"),
        ("Video for Youtube HD", "audio_enable=yes;audio_codec=mp3;acodec_bitrate=128;acodec_channels=2;acodec_samplerate=44100;video_enable=yes;video_codec=h264;vcodec_bitrate=1500;vcodec_qp=0;vcodec_framerate=0;vcodec_width=1280;vcodec_height=720;muxer_mux=mp4"),
    ];
    raw.iter()
        .map(|(n, s)| TranscodeProfile::from_vlc_value(n, s))
        .collect()
}

/// Safe sout string escaper (fixes Q-011 backslash/quote injection).
pub fn escape_sout_value(val: &str) -> String {
    val.replace('\\', "\\\\").replace('\'', "\\'")
}

fn transcode_segment(p: &TranscodeProfile, deinterlace: bool) -> String {
    let mut parts = Vec::new();
    if p.video_enable && !p.video_codec.is_empty() {
        parts.push(format!("vcodec={}", p.video_codec));
        if p.video_bitrate > 0 {
            parts.push(format!("vb={}", p.video_bitrate));
        }
        if p.video_width > 0 {
            parts.push(format!("width={}", p.video_width));
        }
        if p.video_height > 0 {
            parts.push(format!("height={}", p.video_height));
        }
        if p.video_framerate > 0 {
            parts.push(format!("fps={}", p.video_framerate));
        }
        if deinterlace {
            parts.push("deinterlace".to_owned());
        }
        if !p.custom_video.trim().is_empty() {
            parts.push(format!("venc=x264{{{}}}", p.custom_video.trim()));
        }
    } else if !p.video_enable {
        parts.push("vcodec=none".to_owned());
    }
    if p.audio_enable && !p.audio_codec.is_empty() {
        parts.push(format!("acodec={}", p.audio_codec));
        if p.audio_bitrate > 0 {
            parts.push(format!("ab={}", p.audio_bitrate));
        }
        if p.audio_channels > 0 {
            parts.push(format!("channels={}", p.audio_channels));
        }
        if p.audio_samplerate > 0 {
            parts.push(format!("samplerate={}", p.audio_samplerate));
        }
    } else if !p.audio_enable {
        parts.push("acodec=none".to_owned());
    }
    if p.subtitle_enable && !p.subtitle_codec.is_empty() {
        parts.push(format!("scodec={}", p.subtitle_codec));
    }
    format!("transcode{{{}}}", parts.join(","))
}

pub fn build_convert_sout(
    profile: &TranscodeProfile,
    dst_file: &str,
    display_locally: bool,
    deinterlace: bool,
    dump_raw: bool,
) -> Vec<String> {
    if dump_raw {
        return vec![
            ":demux=dump".to_owned(),
            format!(":demuxdump-file={dst_file}"),
        ];
    }
    let tc = transcode_segment(profile, deinterlace);
    let file_dst = format!(
        "std{{access=file,mux={},dst='{}'}}",
        profile.mux,
        escape_sout_value(dst_file)
    );
    let chain = if display_locally {
        format!("#{tc}:duplicate{{dst=display,dst={file_dst}}}")
    } else {
        format!("#{tc}:{file_dst}")
    };
    vec![format!(":sout={chain}"), ":sout-keep".to_owned()]
}

#[derive(Debug, Clone)]
pub enum StreamTarget {
    File { path: String },
    Http { port: u16, path: String },
    Rtsp { port: u16, path: String },
    Udp { host: String, port: u16 },
    RtpTs { host: String, port: u16 },
    Mmsh { port: u16 },
    Rist { host: String, port: u16 },
}

pub fn build_stream_sout(
    profile: Option<&TranscodeProfile>,
    targets: &[StreamTarget],
    display_locally: bool,
    stream_all: bool,
) -> Vec<String> {
    let mux = profile.map(|p| p.mux.as_str()).unwrap_or("ts");
    let mut dsts = Vec::new();
    if display_locally {
        dsts.push("dst=display".to_owned());
    }
    for t in targets {
        let seg = match t {
            StreamTarget::File { path } => format!(
                "std{{access=file,mux={mux},dst='{}'}}",
                escape_sout_value(path)
            ),
            StreamTarget::Http { port, path } => format!(
                "std{{access=http,mux={mux},dst=:{port}{}}}",
                if path.starts_with('/') { path.clone() } else { format!("/{path}") }
            ),
            StreamTarget::Rtsp { port, path } => format!(
                "rtp{{sdp=rtsp://:{port}{}}}",
                if path.starts_with('/') { path.clone() } else { format!("/{path}") }
            ),
            StreamTarget::Udp { host, port } => format!("std{{access=udp,mux={mux},dst={host}:{port}}}"),
            StreamTarget::RtpTs { host, port } => format!("rtp{{mux=ts,dst={host},port={port}}}"),
            StreamTarget::Mmsh { port } => format!("std{{access=mmsh,mux=asfh,dst=:{port}}}"),
            StreamTarget::Rist { host, port } => format!("std{{access=rist,mux=ts,dst={host}:{port}}}"),
        };
        dsts.push(format!("dst={seg}"));
    }
    let out_stage = if dsts.len() == 1 {
        dsts[0].strip_prefix("dst=").unwrap_or(&dsts[0]).to_owned()
    } else {
        format!("duplicate{{{}}}", dsts.join(","))
    };
    let chain = match profile {
        Some(p) => format!("#{}:{out_stage}", transcode_segment(p, false)),
        None => format!("#{out_stage}"),
    };
    let mut opts = vec![format!(":sout={chain}"), ":sout-keep".to_owned()];
    if stream_all {
        opts.push(":sout-all".to_owned());
    }
    opts
}

/// F-109 recording toggle via `:sout=#duplicate{dst=display,dst=std{...}}` (re-buffers cleanly at current timestamp).
pub fn build_record_sout(dst_file: &str, mux: &str, start_time_ms: i64) -> Vec<String> {
    let mut opts = vec![
        format!(
            ":sout=#duplicate{{dst=display,dst=std{{access=file,mux={mux},dst='{}'}}}}",
            escape_sout_value(dst_file)
        ),
        ":sout-keep".to_owned(),
    ];
    if start_time_ms > 1000 {
        opts.push(format!(":start-time={:.3}", start_time_ms as f64 / 1000.0));
    }
    opts
}
