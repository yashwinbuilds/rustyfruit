use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyCombo {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// Normalized key name (e.g. `"F"`, `"Space"`, `"Left"`, `"F1"`, `"+"`, `"WheelUp"`).
    pub key: String,
}

impl KeyCombo {
    pub fn parse(spec: &str) -> Option<Self> {
        let primary = spec.split('\t').next()?.trim();
        if primary.is_empty() {
            return None;
        }
        let mut ctrl = false;
        let mut alt = false;
        let mut shift = false;
        let parts: Vec<&str> = if primary == "+" {
            vec!["+"]
        } else {
            primary.split('+').collect()
        };
        if parts.is_empty() {
            return None;
        }
        let key_raw = parts[parts.len() - 1].trim();
        for p in &parts[..parts.len() - 1] {
            match p.trim().to_ascii_lowercase().as_str() {
                "ctrl" => ctrl = true,
                "alt" => alt = true,
                "shift" => shift = true,
                _ => {}
            }
        }
        let key = if key_raw.len() == 1 {
            key_raw.to_ascii_uppercase()
        } else {
            key_raw.to_owned()
        };
        Some(Self {
            ctrl,
            alt,
            shift,
            key,
        })
    }

    pub fn format(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(&self.key);
        parts.join("+")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeyEntry {
    pub action: String,
    pub description: String,
    pub binding: String,
}

/// Complete default Windows hotkeys from VLC 3.0.24 `src/libvlc-module.c:2346-2729` + `Shift+L` (`Q-008`).
pub fn default_hotkeys() -> Vec<HotkeyEntry> {
    let rows: &[(&str, &str, &str)] = &[
        ("key-toggle-fullscreen", "Fullscreen", "F"),
        ("key-leave-fullscreen", "Exit fullscreen", "Esc"),
        ("key-play-pause", "Play/Pause", "Space"),
        ("key-pause", "Pause only", "Browser Stop"),
        ("key-play", "Play only", "Browser Refresh"),
        ("key-faster", "Faster", "+"),
        ("key-slower", "Slower", "-"),
        ("key-rate-normal", "Normal rate", "="),
        ("key-rate-faster-fine", "Faster (fine)", "]"),
        ("key-rate-slower-fine", "Slower (fine)", "["),
        ("key-next", "Next", "N"),
        ("key-prev", "Previous", "P"),
        ("key-stop", "Stop", "S"),
        ("key-position", "Position", "T"),
        ("key-jump-extrashort", "Very short backwards jump (3s)", "Shift+Left"),
        ("key-jump+extrashort", "Very short forward jump (3s)", "Shift+Right"),
        ("key-jump-short", "Short backwards jump (10s)", "Alt+Left"),
        ("key-jump+short", "Short forward jump (10s)", "Alt+Right"),
        ("key-jump-medium", "Medium backwards jump (60s)", "Ctrl+Left"),
        ("key-jump+medium", "Medium forward jump (60s)", "Ctrl+Right"),
        ("key-jump-long", "Long backwards jump (300s)", "Ctrl+Alt+Left"),
        ("key-jump+long", "Long forward jump (300s)", "Ctrl+Alt+Right"),
        ("key-frame-next", "Next frame", "E"),
        ("key-nav-activate", "Activate", "Enter"),
        ("key-nav-up", "Navigate up", "Up"),
        ("key-nav-down", "Navigate down", "Down"),
        ("key-nav-left", "Navigate left", "Left"),
        ("key-nav-right", "Navigate right", "Right"),
        ("key-disc-menu", "Go to the DVD menu", "Shift+M"),
        ("key-title-prev", "Previous title", "Shift+O"),
        ("key-title-next", "Next title", "Shift+B"),
        ("key-chapter-prev", "Previous chapter", "Shift+P"),
        ("key-chapter-next", "Next chapter", "Shift+N"),
        ("key-quit", "Quit", "Ctrl+Q"),
        ("key-vol-up", "Volume up", "Ctrl+Up"),
        ("key-vol-down", "Volume down", "Ctrl+Down"),
        ("key-vol-mute", "Mute", "M"),
        ("key-subdelay-up", "Subtitle delay up", "H"),
        ("key-subdelay-down", "Subtitle delay down", "G"),
        ("key-subsync-markaudio", "Sub sync: bookmark audio", "Shift+H"),
        ("key-subsync-marksub", "Sub sync: bookmark subtitle", "Shift+J"),
        ("key-subsync-apply", "Sub sync: synchronize", "Shift+K"),
        ("key-subsync-reset", "Sub sync: reset", "Ctrl+Shift+K"),
        ("key-subpos-up", "Move subtitles up", ""),
        ("key-subpos-down", "Move subtitles down", ""),
        ("key-audiodelay-up", "Audio delay up", "K"),
        ("key-audiodelay-down", "Audio delay down", "J"),
        ("key-audio-track", "Cycle audio track", "B"),
        ("key-audiodevice-cycle", "Cycle audio device", "Shift+A"),
        ("key-subtitle-revtrack", "Cycle subtitle track (reverse)", "Alt+V"),
        ("key-subtitle-track", "Cycle subtitle track", "V"),
        ("key-subtitle-toggle", "Toggle subtitles", "Shift+V"),
        ("key-program-sid-next", "Cycle program SID", "X"),
        ("key-program-sid-prev", "Cycle program SID (reverse)", "Shift+X"),
        ("key-aspect-ratio", "Cycle source aspect ratio", "A"),
        ("key-crop", "Cycle video crop", "C"),
        ("key-toggle-autoscale", "Toggle autoscaling", "O"),
        ("key-incr-scalefactor", "Increase scale factor", "Alt+O"),
        ("key-decr-scalefactor", "Decrease scale factor", "Alt+Shift+O"),
        ("key-deinterlace", "Toggle deinterlacing", "D"),
        ("key-deinterlace-mode", "Cycle deinterlace modes", "Shift+D"),
        ("key-intf-show", "Show controller in fullscreen", "I"),
        ("key-intf-boss", "Boss key", ""),
        ("key-intf-popup-menu", "Context menu", "Menu"),
        ("key-snapshot", "Take video snapshot", "Shift+S"),
        ("key-record", "Record", "Shift+R"),
        ("key-zoom", "Zoom", "Z"),
        ("key-unzoom", "Un-Zoom", "Shift+Z"),
        ("key-wallpaper", "Toggle wallpaper mode", "W"),
        ("key-crop-top", "Crop one pixel from top", "Alt+R"),
        ("key-uncrop-top", "Uncrop one pixel from top", "Alt+Shift+R"),
        ("key-crop-left", "Crop one pixel from left", "Alt+D"),
        ("key-uncrop-left", "Uncrop one pixel from left", "Alt+Shift+D"),
        ("key-crop-bottom", "Crop one pixel from bottom", "Alt+C"),
        ("key-uncrop-bottom", "Uncrop one pixel from bottom", "Alt+Shift+C"),
        ("key-crop-right", "Crop one pixel from right", "Alt+F"),
        ("key-uncrop-right", "Uncrop one pixel from right", "Alt+Shift+F"),
        ("key-random", "Random", "R"),
        ("key-loop", "Normal/Loop/Repeat", "L"),
        ("key-ab-loop", "A→B Loop (Q-008)", "Shift+L"),
        ("key-viewpoint-fov-in", "Shrink 360° viewpoint FOV", "Page Up"),
        ("key-viewpoint-fov-out", "Expand 360° viewpoint FOV", "Page Down"),
        ("key-viewpoint-roll-clock", "Roll 360° clockwise", ""),
        ("key-viewpoint-roll-anticlock", "Roll 360° counter-clockwise", ""),
        ("key-zoom-quarter", "1:4 Quarter", "Alt+1"),
        ("key-zoom-half", "1:2 Half", "Alt+2"),
        ("key-zoom-original", "1:1 Original", "Alt+3"),
        ("key-zoom-double", "2:1 Double", "Alt+4"),
        ("key-set-bookmark1", "Set playlist bookmark 1", "Ctrl+F1"),
        ("key-set-bookmark2", "Set playlist bookmark 2", "Ctrl+F2"),
        ("key-set-bookmark3", "Set playlist bookmark 3", "Ctrl+F3"),
        ("key-set-bookmark4", "Set playlist bookmark 4", "Ctrl+F4"),
        ("key-set-bookmark5", "Set playlist bookmark 5", "Ctrl+F5"),
        ("key-set-bookmark6", "Set playlist bookmark 6", "Ctrl+F6"),
        ("key-set-bookmark7", "Set playlist bookmark 7", "Ctrl+F7"),
        ("key-set-bookmark8", "Set playlist bookmark 8", "Ctrl+F8"),
        ("key-set-bookmark9", "Set playlist bookmark 9", "Ctrl+F9"),
        ("key-set-bookmark10", "Set playlist bookmark 10", "Ctrl+F10"),
        ("key-play-bookmark1", "Play playlist bookmark 1", "F1"),
        ("key-play-bookmark2", "Play playlist bookmark 2", "F2"),
        ("key-play-bookmark3", "Play playlist bookmark 3", "F3"),
        ("key-play-bookmark4", "Play playlist bookmark 4", "F4"),
        ("key-play-bookmark5", "Play playlist bookmark 5", "F5"),
        ("key-play-bookmark6", "Play playlist bookmark 6", "F6"),
        ("key-play-bookmark7", "Play playlist bookmark 7", "F7"),
        ("key-play-bookmark8", "Play playlist bookmark 8", "F8"),
        ("key-play-bookmark9", "Play playlist bookmark 9", "F9"),
        ("key-play-bookmark10", "Play playlist bookmark 10", "F10"),
        ("key-clear-playlist", "Clear the playlist", "Ctrl+W"),
        ("key-subtitle-text-scale-normal", "Reset subtitles text scale", "Ctrl+0"),
        ("key-subtitle-text-scale-up", "Scale up subtitles text (Q-002)", "Ctrl+Mouse Wheel Up"),
        ("key-subtitle-text-scale-down", "Scale down subtitles text (Q-002)", "Ctrl+Mouse Wheel Down"),
    ];
    rows.iter()
        .map(|&(action, description, binding)| HotkeyEntry {
            action: action.to_owned(),
            description: description.to_owned(),
            binding: binding.to_owned(),
        })
        .collect()
}

pub fn vk_to_key_name(vk: u16) -> Option<String> {
    Some(match vk {
        0x20 => "Space".to_owned(),
        0x08 => "Backspace".to_owned(),
        0x2E => "Delete".to_owned(),
        0x1B => "Esc".to_owned(),
        0x0D => "Enter".to_owned(),
        0x21 => "Page Up".to_owned(),
        0x22 => "Page Down".to_owned(),
        0x25 => "Left".to_owned(),
        0x26 => "Up".to_owned(),
        0x27 => "Right".to_owned(),
        0x28 => "Down".to_owned(),
        0x5D => "Menu".to_owned(),
        0xBA => ";".to_owned(),
        0xBB => "=".to_owned(),
        0xBC => ",".to_owned(),
        0xBD => "-".to_owned(),
        0xBE => ".".to_owned(),
        0xBF => "/".to_owned(),
        0xDB => "[".to_owned(),
        0xDD => "]".to_owned(),
        0x6B => "+".to_owned(),
        0x6D => "-".to_owned(),
        0x70..=0x7B => format!("F{}", vk - 0x6F),
        0x30..=0x39 => (vk as u8 as char).to_string(),
        0x41..=0x5A => (vk as u8 as char).to_string(),
        _ => return None,
    })
}

pub fn find_action_for_key(
    table: &[HotkeyEntry],
    ctrl: bool,
    alt: bool,
    shift: bool,
    key_name: &str,
) -> Option<String> {
    // Handle '+' coming from Shift+= on US keyboards.
    let target_key = if key_name == "=" && shift && !ctrl && !alt {
        "+"
    } else {
        key_name
    };
    let effective_shift = if target_key == "+" { false } else { shift };

    for e in table {
        let Some(combo) = KeyCombo::parse(&e.binding) else {
            continue;
        };
        if combo.ctrl == ctrl
            && combo.alt == alt
            && combo.shift == effective_shift
            && combo.key.eq_ignore_ascii_case(target_key)
        {
            return Some(e.action.clone());
        }
    }
    None
}

pub fn detect_conflicts(table: &[HotkeyEntry]) -> Vec<(String, String, String)> {
    let mut conflicts = Vec::new();
    for i in 0..table.len() {
        let Some(ci) = KeyCombo::parse(&table[i].binding) else {
            continue;
        };
        for j in (i + 1)..table.len() {
            let Some(cj) = KeyCombo::parse(&table[j].binding) else {
                continue;
            };
            if ci == cj {
                conflicts.push((
                    ci.format(),
                    table[i].action.clone(),
                    table[j].action.clone(),
                ));
            }
        }
    }
    conflicts
}
