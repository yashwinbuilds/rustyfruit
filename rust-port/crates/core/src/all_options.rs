use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VlcOptionSpec {
    pub category: String,
    pub name: String,
    pub kind: String,
    pub default_value: String,
    pub description: String,
}

/// Parses option declarations from VLC 3.0.24 `src/libvlc-module.c` (for F-099 "All" Preferences tree).
/// Also ships a compact built-in catalog when the reference source tree is absent at runtime.
pub fn builtin_core_options() -> Vec<VlcOptionSpec> {
    let items: &[(&str, &str, &str, &str, &str)] = &[
        ("Audio", "aout", "string", "", "Audio output module (wasapi, directsound, mmdevice, waveout, afile, dummy)"),
        ("Audio", "volume-step", "float", "12.8", "Audio volume step (12.8 = 5% of 256)"),
        ("Audio", "audio-time-stretch", "bool", "true", "Enable time stretching audio"),
        ("Audio", "audio-replay-gain-mode", "string", "none", "Replay gain mode (none, track, album)"),
        ("Audio", "audio-replay-gain-preamp", "float", "0.0", "Replay preamp (dB)"),
        ("Audio", "spdif", "bool", "false", "Use S/PDIF when available"),
        ("Audio", "audio-language", "string", "", "Preferred audio language ISO codes"),
        ("Audio", "audio-filter", "string", "", "Audio filters chain (comma-separated)"),
        ("Audio", "audio-visual", "string", "none", "Audio visualization (none, goom, visual, glspectrum)"),
        ("Video", "vout", "string", "", "Video output module (direct3d11, direct3d9, gl, wingdi, dummy)"),
        ("Video", "video-on-top", "bool", "false", "Always on top"),
        ("Video", "video-deco", "bool", "true", "Window decorations"),
        ("Video", "fullscreen", "bool", "false", "Start video in fullscreen"),
        ("Video", "deinterlace", "int", "-1", "Deinterlace (-1 auto, 0 off, 1 on)"),
        ("Video", "deinterlace-mode", "string", "auto", "Deinterlace mode"),
        ("Video", "aspect-ratio", "string", "", "Source aspect ratio"),
        ("Video", "crop", "string", "", "Video cropping"),
        ("Video", "snapshot-path", "string", "", "Video snapshot directory"),
        ("Video", "snapshot-prefix", "string", "vlcsnap-", "Video snapshot file prefix"),
        ("Video", "snapshot-format", "string", "png", "Video snapshot format (png, jpg, tiff)"),
        ("Video", "snapshot-sequential", "bool", "false", "Use sequential numbering for snapshots"),
        ("Video", "video-filter", "string", "", "Video filter module chain (colon-separated)"),
        ("Video", "mouse-hide-timeout", "int", "1000", "Hide cursor and fullscreen controller after N ms"),
        ("Subtitles / OSD", "spu", "bool", "true", "Enable subtitles"),
        ("Subtitles / OSD", "osd", "bool", "true", "Enable On Screen Display"),
        ("Subtitles / OSD", "video-title-show", "bool", "true", "Show media title on video start"),
        ("Subtitles / OSD", "video-title-position", "int", "8", "Title position (0 center..10 bottom-right)"),
        ("Subtitles / OSD", "sub-language", "string", "", "Preferred subtitle language"),
        ("Subtitles / OSD", "subsdec-encoding", "string", "", "Subtitle character encoding"),
        ("Subtitles / OSD", "sub-text-scale", "int", "100", "Subtitle text scaling factor (%)"),
        ("Subtitles / OSD", "sub-margin", "int", "0", "Force subtitle vertical position (px)"),
        ("Subtitles / OSD", "freetype-font", "string", "Arial", "Subtitle font family"),
        ("Subtitles / OSD", "freetype-fontsize", "int", "0", "Font size in pixels (0 = auto)"),
        ("Subtitles / OSD", "freetype-color", "int", "16777215", "Default text color (RGB int)"),
        ("Subtitles / OSD", "freetype-outline-thickness", "int", "4", "Outline thickness"),
        ("Subtitles / OSD", "freetype-background-opacity", "int", "0", "Background box opacity (0-255)"),
        ("Input / Codecs", "file-caching", "int", "1000", "File caching (ms)"),
        ("Input / Codecs", "network-caching", "int", "1000", "Network caching (ms)"),
        ("Input / Codecs", "disc-caching", "int", "300", "Disc caching (ms)"),
        ("Input / Codecs", "live-caching", "int", "300", "Live capture caching (ms)"),
        ("Input / Codecs", "avcodec-hw", "string", "any", "Hardware-accelerated decoding (any, d3d11va, dxva2, none)"),
        ("Input / Codecs", "avcodec-fast", "bool", "false", "Allow speed tricks"),
        ("Input / Codecs", "avcodec-skiploopfilter", "int", "0", "Skip loop filter for H.264 decoding (0..4)"),
        ("Input / Codecs", "rtsp-tcp", "bool", "false", "Use RTP over RTSP (TCP)"),
        ("Input / Codecs", "http-proxy", "string", "", "HTTP proxy URL"),
        ("Input / Codecs", "avi-index", "int", "0", "Repair AVI files (0 ask, 1 always, 2 never, 3 temp)"),
        ("Input / Codecs", "input-record-path", "string", "", "Record directory or filename"),
        ("Input / Codecs", "dvd", "string", "", "Default DVD device"),
        ("Input / Codecs", "metadata-network-access", "bool", "false", "Allow metadata network access"),
        ("Playlist", "recursive", "string", "collapse", "Subdirectory behavior (none, collapse, expand)"),
        ("Playlist", "ignore-filetypes", "string", "m3u,db,nfo,ini,jpg,jpeg,ljpg,gif,png,pgm,pgmyuv,pbm,pam,tga,bmp,pnm,xpm,xcf,pcx,tif,tiff,lbm,sfv,txt,sub,idx,srt,cue,ssa", "Ignored extensions"),
        ("Playlist", "play-and-exit", "bool", "false", "Play and exit"),
        ("Playlist", "play-and-pause", "bool", "false", "Pause on last frame of video"),
        ("Advanced", "extraintf", "string", "", "Extra interface modules (e.g. audioscrobbler)"),
        ("Advanced", "podcast-urls", "string", "", "Podcast URLs list (pipe-separated)"),
        ("Advanced", "vbi-opaque", "bool", "true", "Teletext text opaque background"),
    ];
    items
        .iter()
        .map(|&(cat, name, kind, def, desc)| VlcOptionSpec {
            category: cat.to_owned(),
            name: name.to_owned(),
            kind: kind.to_owned(),
            default_value: def.to_owned(),
            description: desc.to_owned(),
        })
        .collect()
}
