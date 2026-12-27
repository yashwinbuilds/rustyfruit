use rustplay_core::format::elide_left;
use rustplay_core::playback::RecentList;

use crate::MenuEntry;
use crate::app_state::AppState;

fn item(id: &str, label: &str, shortcut: &str, checked: bool, enabled: bool) -> MenuEntry {
    MenuEntry {
        id: id.into(),
        label: label.into(),
        shortcut: shortcut.into(),
        checked,
        separator: false,
        enabled,
    }
}

fn sep() -> MenuEntry {
    MenuEntry {
        id: "".into(),
        label: "".into(),
        shortcut: "".into(),
        checked: false,
        separator: true,
        enabled: false,
    }
}

/// Builds exact VLC 3.0.24 desktop menu entries (menus.cpp:326-1661).
pub fn build_menu_entries(st: &AppState, name: &str) -> Vec<MenuEntry> {
    match name {
        "media" => {
            let mut v = vec![
                item("media.open_file", "Open File...", "Ctrl+O", false, true),
                item("media.open_multi", "Open Multiple Files...", "Ctrl+Shift+O", false, true),
                item("media.open_folder", "Open Folder...", "Ctrl+F", false, true),
                item("media.open_disc", "Open Disc...", "Ctrl+D", false, true),
                item("media.open_net", "Open Network Stream...", "Ctrl+N", false, true),
                item("media.open_cap", "Open Capture Device...", "Ctrl+C", false, true),
                item("media.open_clip", "Open Location from Clipboard", "Ctrl+V", false, true),
                sep(),
            ];
            for (idx, r) in st.userdata.recents.items.iter().enumerate() {
                let sc = RecentList::shortcut_for_index(idx).unwrap_or_default();
                v.push(item(
                    &format!("recent.{idx}"),
                    &elide_left(&r.mrl, 34),
                    &sc,
                    false,
                    true,
                ));
            }
            if !st.userdata.recents.items.is_empty() {
                v.push(item("media.clear_recent", "Clear Recent Media", "", false, true));
                v.push(sep());
            }
            v.extend([
                item("media.save_playlist", "Save Playlist to File...", "Ctrl+Y", false, true),
                item("media.convert", "Convert / Save...", "Ctrl+R", false, true),
                item("media.stream", "Stream...", "Ctrl+S", false, true),
                sep(),
                item("media.quit_end", "Quit at the end of playlist", "", st.settings.play_and_exit, true),
                item("media.close_tray", "Close to tray", "", st.settings.close_to_tray, true),
                item("media.quit", "Quit", "Ctrl+Q", false, true),
            ]);
            v
        }
        "playback" => {
            let mut v = vec![
                item("pb.play_pause", if st.player.is_playing() { "Pause" } else { "Play" }, "Space", false, true),
                item("pb.stop", "Stop", "S", false, true),
                item("pb.prev", "Previous", "P", false, true),
                item("pb.next", "Next", "N", false, true),
                item("pb.record", if st.is_recording { "Stop Recording" } else { "Record" }, "Shift+R", st.is_recording, true),
                sep(),
                item("pb.faster", "Faster", "+", false, true),
                item("pb.faster_fine", "Faster (fine)", "]", false, true),
                item("pb.normal", "Normal Speed", "=", false, true),
                item("pb.slower_fine", "Slower (fine)", "[", false, true),
                item("pb.slower", "Slower", "-", false, true),
                sep(),
                item("pb.jump_fwd", "Jump Forward (10s)", "Alt+Right", false, true),
                item("pb.jump_back", "Jump Backward (10s)", "Alt+Left", false, true),
                item("pb.goto", "Jump to Specific Time...", "Ctrl+T", false, true),
                item("pb.frame", "Next Frame", "E", false, true),
                item("pb.ab_loop", &format!("A→B Loop ({})", st.ab_loop.label()), "Shift+L", st.ab_loop.a_ms.is_some(), true),
                item("pb.program_sid", "Program (SID)...", "X", false, true),
                sep(),
                item("pb.dvd_menu", "Disc Menu", "Shift+M", false, true),
                item("pb.bookmarks", "Custom Bookmarks...", "Ctrl+B", false, true),
            ];
            let titles = st.player.full_titles();
            let cur_title = st.player.title();
            if !titles.is_empty() {
                v.push(sep());
                for (i, t) in titles.iter().enumerate().take(12) {
                    v.push(item(&format!("title.{i}"), &format!("Title: {}", t.name), "", cur_title == i as i32, true));
                }
            }
            let ch_count = st.player.chapter_count();
            if ch_count > 0 {
                let cur_ch = st.player.chapter();
                v.push(sep());
                v.push(item("ch.prev", "Previous Chapter", "Shift+P", false, true));
                v.push(item("ch.next", "Next Chapter", "Shift+N", false, true));
                for c in 0..ch_count.min(12) {
                    v.push(item(&format!("chapter.{c}"), &format!("Chapter {}", c + 1), "", cur_ch == c, true));
                }
            }
            v.push(sep());
            v.push(item("render.local", "Renderer: <Local>", "", st.active_renderer_name.is_none(), true));
            for (idx, (rname, _)) in st.discovered_renderers.iter().enumerate() {
                let active = st.active_renderer_name.as_deref() == Some(rname.as_str());
                v.push(item(&format!("render.{idx}"), &format!("Cast: {rname}"), "", active, true));
            }
            v.push(item("render.scan", "Scan for Renderers...", "", false, true));
            v
        }
        "audio" => {
            let mut v = Vec::new();
            let cur_a = st.player.audio_track();
            for t in st.player.audio_tracks() {
                v.push(item(&format!("atrack.{}", t.id), &format!("Track: {}", t.name), "", cur_a == t.id, true));
            }
            if v.is_empty() {
                v.push(item("", "No audio tracks", "", false, false));
            }
            v.push(sep());
            let cur_dev = st.player.audio_device();
            for (idx, d) in st.player.audio_devices().into_iter().enumerate() {
                let checked = cur_dev.as_deref() == Some(d.device_id.as_str());
                v.push(item(&format!("adev.{idx}"), &format!("Device: {}", d.description), "", checked, true));
            }
            v.push(sep());
            let ch = st.player.audio_channel();
            v.extend([
                item("achan.1", "Stereo", "", ch == 1, true),
                item("achan.2", "Reverse Stereo", "", ch == 2, true),
                item("achan.3", "Left", "", ch == 3, true),
                item("achan.4", "Right", "", ch == 4, true),
                item("achan.5", "Dolby Surround", "", ch == 5, true),
                sep(),
                item("avis.none", "Visualization: Off", "", st.settings.audio_visual == "none", true),
                item("avis.goom", "Visualization: Goom", "", st.settings.audio_visual == "goom", true),
                item("avis.visual", "Visualization: Spectrometer", "", st.settings.audio_visual == "visual", true),
                item("avis.glspectrum", "Visualization: 3D Spectrum", "", st.settings.audio_visual == "glspectrum", true),
                sep(),
                item("audio.vol_up", "Increase Volume", "Ctrl+Up", false, true),
                item("audio.vol_down", "Decrease Volume", "Ctrl+Down", false, true),
                item("audio.mute", "Mute", "M", st.player.get_mute(), true),
            ]);
            v
        }
        "video" => {
            let mut v = Vec::new();
            let cur_v = st.player.video_track();
            for t in st.player.video_tracks() {
                v.push(item(&format!("vtrack.{}", t.id), &format!("Track: {}", t.name), "", cur_v == t.id, true));
            }
            if !v.is_empty() {
                v.push(sep());
            }
            v.extend([
                item("video.fs", "Fullscreen", "F11", st.host.is_fullscreen(), true),
                item("video.wallpaper", "Set as Wallpaper", "W", st.host.is_wallpaper(), true),
                item("video.ontop", "Always on Top", "", st.settings.window.always_on_top, true),
                sep(),
                item("zoom.0", "Zoom: Auto Fit", "O", st.current_scale.abs() < 0.001, true),
                item("zoom.in", "Zoom In (+25%)", "Alt+O", false, true),
                item("zoom.out", "Zoom Out (-25%)", "Alt+Shift+O", false, true),
                item("zoom.0.25", "Zoom: 1:4 Quarter", "Alt+1", (st.current_scale - 0.25).abs() < 0.01, true),
                item("zoom.0.5", "Zoom: 1:2 Half", "Alt+2", (st.current_scale - 0.5).abs() < 0.01, true),
                item("zoom.1.0", "Zoom: 1:1 Original", "Alt+3", (st.current_scale - 1.0).abs() < 0.01, true),
                item("zoom.1.5", "Zoom: 1.5x", "", (st.current_scale - 1.5).abs() < 0.01, true),
                item("zoom.2.0", "Zoom: 2:1 Double", "Alt+4", (st.current_scale - 2.0).abs() < 0.01, true),
                item("zoom.3.0", "Zoom: 3:1 Triple", "", (st.current_scale - 3.0).abs() < 0.01, true),
                sep(),
                item("ar.default", "Aspect: Default", "A", st.current_aspect.is_empty(), true),
                item("ar.16:9", "Aspect: 16:9", "", st.current_aspect == "16:9", true),
                item("ar.4:3", "Aspect: 4:3", "", st.current_aspect == "4:3", true),
                item("ar.1:1", "Aspect: 1:1", "", st.current_aspect == "1:1", true),
                item("ar.16:10", "Aspect: 16:10", "", st.current_aspect == "16:10", true),
                item("ar.2.35:1", "Aspect: 2.35:1", "", st.current_aspect == "2.35:1", true),
                item("ar.2.39:1", "Aspect: 2.39:1", "", st.current_aspect == "2.39:1", true),
                sep(),
                item("crop.default", "Crop: Default", "C", st.current_crop.is_empty(), true),
                item("crop.16:9", "Crop: 16:9", "", st.current_crop == "16:9", true),
                item("crop.4:3", "Crop: 4:3", "", st.current_crop == "4:3", true),
                item("crop.1:1", "Crop: 1:1", "", st.current_crop == "1:1", true),
                item("crop.2.35:1", "Crop: 2.35:1", "", st.current_crop == "2.35:1", true),
                sep(),
                item("deint.off", "Deinterlace: Off", "D", st.current_deinterlace.is_empty(), true),
                item("deint.auto", "Deinterlace: Auto", "", st.current_deinterlace == "auto", true),
                item("deint.blend", "Deinterlace: Blend", "", st.current_deinterlace == "blend", true),
                item("deint.yadif", "Deinterlace: Yadif", "", st.current_deinterlace == "yadif", true),
                item("deint.yadif2x", "Deinterlace: Yadif (2x)", "", st.current_deinterlace == "yadif2x", true),
                item("deint.bob", "Deinterlace: Bob", "", st.current_deinterlace == "bob", true),
                sep(),
                item("video.snapshot", "Take Snapshot", "Shift+S", false, true),
            ]);
            v
        }
        "subtitle" => {
            let mut v = vec![
                item("sub.add", "Add Subtitle File...", "", false, true),
                sep(),
            ];
            let cur_s = st.player.spu_track();
            let spu_tracks = st.player.spu_tracks();
            let had_spu = !spu_tracks.is_empty();
            for t in spu_tracks {
                v.push(item(&format!("strack.{}", t.id), &format!("Track: {}", t.name), "", cur_s == t.id, true));
            }
            if had_spu {
                v.push(sep());
            }
            v.extend([
                item("sub.scale_up", "Scale Text Up (+10%)", "Ctrl+Wheel Up", false, true),
                item("sub.scale_down", "Scale Text Down (-10%)", "Ctrl+Wheel Down", false, true),
                item("sub.scale_reset", "Reset Text Scale (100%)", "Ctrl+0", false, true),
                item("sub.teletext", "Toggle Teletext", "", st.has_vout && st.player.teletext() > 0, true),
            ]);
            v
        }
        "tools" => vec![
            item("tools.effects", "Effects and Filters...", "Ctrl+E", false, true),
            item("tools.sync", "Track Synchronization...", "", false, true),
            item("tools.mediainfo", "Media Information...", "Ctrl+I", false, true),
            item("tools.codecs", "Codec Information...", "Ctrl+J", false, true),
            sep(),
            item("tools.vlm", "VLM Configuration...", "Ctrl+Shift+W", false, true),
            item("tools.profiles", "Profile Editor...", "", false, true),
            item("tools.podcasts", "Podcast Configuration...", "", false, true),
            item("tools.messages", "Messages & Modules...", "Ctrl+M", false, true),
            sep(),
            item("tools.toolbar", "Customize Interface...", "", false, true),
            item("tools.prefs", "Preferences...", "Ctrl+P", false, true),
        ],
        "view" => vec![
            item("view.playlist", "Playlist", "Ctrl+L", st.settings.window.playlist_visible, true),
            item("view.minimal", "Minimal Interface", "Ctrl+H", st.settings.window.minimal_view, true),
            item("view.fs", "Fullscreen Interface", "F11", st.host.is_fullscreen(), true),
            item("view.adv", "Advanced Controls", "", st.settings.window.adv_controls_visible, true),
            item("view.status", "Status Bar", "", st.settings.window.status_bar_visible, true),
            item("view.ontop", "Always on Top", "", st.settings.window.always_on_top, true),
            sep(),
            item("view.theme", if matches!(st.settings.theme, rustplay_core::settings::ThemeMode::Dark) { "Switch to Light Theme" } else { "Switch to Dark Theme" }, "", false, true),
        ],
        "help" => vec![
            item("help.open", "Help / Shortcuts...", "F1", false, true),
            item("help.privacy", "Privacy Policy...", "", false, true),
            item("help.about", "About RustPlay...", "Shift+F1", false, true),
        ],
        "context" => {
            let mut v = vec![
                item("pb.play_pause", if st.player.is_playing() { "Pause" } else { "Play" }, "Space", false, true),
                item("pb.stop", "Stop", "S", false, true),
                item("pb.prev", "Previous", "P", false, true),
                item("pb.next", "Next", "N", false, true),
                item("pb.record", if st.is_recording { "Stop Recording" } else { "Record" }, "Shift+R", st.is_recording, true),
            ];
            if st.host.is_fullscreen() {
                v.push(item("video.fs", "Leave Fullscreen", "Esc", false, true));
            }
            v.extend([
                sep(),
                item("media.open_file", "Open File...", "Ctrl+O", false, true),
                item("tools.effects", "Effects and Filters...", "Ctrl+E", false, true),
                item("tools.mediainfo", "Media Information...", "Ctrl+I", false, true),
                item("tools.prefs", "Preferences...", "Ctrl+P", false, true),
                item("view.playlist", "Playlist", "Ctrl+L", st.settings.window.playlist_visible, true),
                sep(),
            ]);
            for (idx, it) in st.playlist.items.iter().enumerate().take(25) {
                v.push(item(
                    &format!("plplay.{idx}"),
                    &elide_left(it.display_title(), 30),
                    "",
                    st.playlist.current_index == Some(idx),
                    true,
                ));
            }
            if !st.playlist.items.is_empty() {
                v.push(sep());
            }
            v.push(item("media.quit", "Quit", "Ctrl+Q", false, true));
            v
        }
        _ => Vec::new(),
    }
}
