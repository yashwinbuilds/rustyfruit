use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscKind {
    Dvd,
    Bluray,
    AudioCd,
    Vcd,
}

#[derive(Debug, Clone)]
pub struct DiscOpenRequest {
    pub kind: DiscKind,
    pub device: String,
    pub no_menus: bool,
    pub title: Option<u32>,
    pub chapter: Option<u32>,
    pub audio_track: Option<i32>,
    pub sub_track: Option<i32>,
}

pub fn build_disc_mrl_and_options(req: &DiscOpenRequest) -> (String, Vec<String>) {
    let dev = req.device.trim().trim_end_matches('\\');
    let dev_slash = if dev.len() == 2 && dev.ends_with(':') {
        format!("{dev}/")
    } else {
        dev.replace('\\', "/")
    };

    let mrl = match req.kind {
        DiscKind::Dvd => {
            let scheme = if req.no_menus { "dvdsimple" } else { "dvd" };
            let mut m = format!("{scheme}:///{dev_slash}");
            if let Some(t) = req.title {
                m.push_str(&format!("#{t}"));
                if let Some(c) = req.chapter {
                    m.push_str(&format!(":{c}"));
                }
            }
            m
        }
        DiscKind::Bluray => format!("bluray:///{dev_slash}"),
        DiscKind::AudioCd => {
            let mut m = format!("cdda:///{dev_slash}");
            if let Some(t) = req.title {
                m.push_str(&format!("#{t}"));
            }
            m
        }
        DiscKind::Vcd => format!("vcd:///{dev_slash}"),
    };

    let mut opts = Vec::new();
    if let Some(a) = req.audio_track
        && a >= 0
    {
        opts.push(format!(":audio-track={a}"));
    }
    if let Some(s) = req.sub_track
        && s >= 0
    {
        opts.push(format!(":sub-track={s}"));
    }
    if req.kind == DiscKind::Bluray && req.no_menus {
        opts.push(":bluray-menu=0".to_owned());
    }
    (mrl, opts)
}

#[derive(Debug, Clone)]
pub struct CaptureOpenRequest {
    pub desktop: bool,
    pub video_device: String,
    pub audio_device: String,
    pub video_size: String,
    pub screen_fps: f32,
}

pub fn build_capture_mrl_and_options(req: &CaptureOpenRequest) -> (String, Vec<String>) {
    let mut opts = Vec::new();
    if req.desktop {
        let fps = req.screen_fps.clamp(1.0, 120.0);
        opts.push(format!(":screen-fps={fps:.2}"));
        opts.push(":screen-caching=300".to_owned());
        ("screen://".to_owned(), opts)
    } else {
        if !req.video_device.trim().is_empty() {
            opts.push(format!(":dshow-vdev={}", req.video_device.trim()));
        }
        if !req.audio_device.trim().is_empty() {
            opts.push(format!(":dshow-adev={}", req.audio_device.trim()));
        }
        if !req.video_size.trim().is_empty() {
            opts.push(format!(":dshow-size={}", req.video_size.trim()));
        }
        ("dshow://".to_owned(), opts)
    }
}

pub fn build_open_more_options(
    caching_ms: u32,
    start_time_s: f64,
    stop_time_s: f64,
    extra_options: &str,
) -> Vec<String> {
    let mut opts = Vec::new();
    if caching_ms > 0 {
        opts.push(format!(":file-caching={caching_ms}"));
        opts.push(format!(":network-caching={caching_ms}"));
    }
    if start_time_s > 0.0 {
        opts.push(format!(":start-time={start_time_s:.3}"));
    }
    if stop_time_s > 0.0 {
        opts.push(format!(":stop-time={stop_time_s:.3}"));
    }
    for token in split_option_tokens(extra_options) {
        opts.push(token);
    }
    opts
}

pub fn split_option_tokens(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in raw.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            None => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn is_subtitle_ext(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "srt" | "ass" | "ssa" | "sub" | "idx" | "vtt" | "smi" | "rt" | "txt" | "psb" | "mpl2"
            | "usf" | "aqt" | "jss" | "pjs" | "cdg" | "sup"
    )
}

pub fn is_playlist_ext(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "m3u" | "m3u8" | "xspf" | "pls" | "asx" | "cue" | "b4s" | "vlc"
    )
}

/// Allowlist of playable video, audio, and playlist file extensions for folder scanning.
/// Prevents documents (`.pdf`, `.md`, `.xlsx`, `.html`), archives, and unrelated files from
/// polluting the playback queue when opening a folder like `Downloads`.
pub fn is_media_ext(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        // Video
        "mp4" | "m4v" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "f4v" | "webm"
            | "mpg" | "mpeg" | "mpe" | "m2v" | "mp2v" | "mp4v" | "vob" | "ogv" | "ogm"
            | "3gp" | "3g2" | "asf" | "ts" | "m2ts" | "mts" | "divx" | "rm" | "rmvb"
            | "dv" | "wtv" | "dvr-ms" | "mxf" | "amv"
            // Audio
            | "mp3" | "m4a" | "aac" | "flac" | "wav" | "ogg" | "oga" | "opus" | "wma"
            | "ac3" | "eac3" | "dts" | "aiff" | "aif" | "ape" | "wv" | "mpc" | "mka"
            | "amr" | "mid" | "midi" | "ra" | "spx" | "tta" | "caf" | "au" | "voc"
            | "mp2" | "xm" | "it" | "s3m" | "mod"
            // Playlists
            | "m3u" | "m3u8" | "xspf" | "pls" | "asx" | "cue" | "b4s" | "vlc"
    )
}

/// Checks if clipboard text looks like a playable URL or existing path (`dialogs/openurl.cpp`).
pub fn clipboard_candidate(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() || s.contains('\n') || s.len() > 2048 {
        return None;
    }
    if s.contains("://") || Path::new(s).exists() {
        Some(s.to_owned())
    } else {
        None
    }
}
