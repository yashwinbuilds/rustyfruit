use std::path::Path;

/// Format milliseconds as `MM:SS` or `HH:MM:SS` (negative shows `-` prefix).
pub fn format_time_ms(ms: i64) -> String {
    let neg = ms < 0;
    let total_secs = ms.saturating_abs() / 1000;
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    let prefix = if neg { "-" } else { "" };
    if h > 0 {
        format!("{prefix}{h:02}:{m:02}:{s:02}")
    } else {
        format!("{prefix}{m:02}:{s:02}")
    }
}

/// Format elapsed/remaining time label matching VLC `controller.cpp:493-498`.
pub fn format_time_label(time_ms: i64, length_ms: i64, show_remaining: bool) -> String {
    let total = format_time_ms(length_ms.max(0));
    if show_remaining && length_ms > 0 {
        let rem = (length_ms - time_ms).max(0);
        format!("-{} / {}", format_time_ms(rem), total)
    } else {
        format!("{} / {}", format_time_ms(time_ms.max(0)), total)
    }
}

/// Format window title matching VLC `$Z` default (`input-title-format`).
pub fn format_window_title(
    pattern: &str,
    title: Option<&str>,
    artist: Option<&str>,
    album: Option<&str>,
    fallback_name: Option<&str>,
) -> String {
    let t = title.filter(|s| !s.trim().is_empty());
    let a = artist.filter(|s| !s.trim().is_empty());
    let al = album.filter(|s| !s.trim().is_empty());
    let fb = fallback_name.filter(|s| !s.trim().is_empty());

    let z_val = match (a, t, fb) {
        (Some(art), Some(tit), _) => format!("{art} - {tit}"),
        (None, Some(tit), _) => tit.to_owned(),
        (_, None, Some(name)) => name.to_owned(),
        _ => String::new(),
    };

    let base = if pattern.is_empty() || pattern == "$Z" {
        z_val
    } else {
        pattern
            .replace("$Z", &z_val)
            .replace("$t", t.unwrap_or(""))
            .replace("$a", a.unwrap_or(""))
            .replace("$b", al.unwrap_or(""))
            .replace("$N", fb.unwrap_or(""))
    };
    let trimmed = base.trim();
    if trimmed.is_empty() {
        "RustPlay".to_owned()
    } else {
        format!("{trimmed} - RustPlay")
    }
}

/// VLC default `volume-step` is 12.8 out of 256 (exactly 5%).
pub fn step_volume(current_pct: i32, steps: i32, max_pct: i32) -> i32 {
    let max = max_pct.clamp(60, 300);
    (current_pct + steps * 5).clamp(0, max)
}

/// Left-elide long MRL/paths cleanly on UTF-8 char boundaries (`menus.cpp` recent list).
pub fn elide_left(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars || max_chars < 4 {
        return text.to_owned();
    }
    let skip = count - (max_chars - 3);
    let tail: String = text.chars().skip(skip).collect();
    format!("...{tail}")
}

/// Clamp seek jump offset cleanly inside `[0, length_ms]` when length is known.
pub fn clamp_jump(time_ms: i64, length_ms: i64, delta_ms: i64) -> i64 {
    let next = time_ms.saturating_add(delta_ms).max(0);
    if length_ms > 0 {
        next.min(length_ms)
    } else {
        next
    }
}

/// VLC playback rate steps matching `input_manager.cpp:895-924`.
const RATE_TABLE: &[f32] = &[
    0.03, 0.06, 0.12, 0.25, 0.33, 0.50, 0.67, 0.75, 0.80, 0.90, 1.00, 1.10, 1.25, 1.50, 1.75,
    2.00, 3.00, 4.00, 8.00, 16.00, 32.00, 64.00,
];

pub fn step_rate(current: f32, faster: bool, fine: bool) -> f32 {
    if fine {
        let delta = if faster { 0.10 } else { -0.10 };
        return ((current + delta) * 100.0).round().clamp(3.0, 6400.0) / 100.0;
    }
    if faster {
        RATE_TABLE
            .iter()
            .copied()
            .find(|&r| r > current + 0.005)
            .unwrap_or(64.0)
    } else {
        RATE_TABLE
            .iter()
            .rev()
            .copied()
            .find(|&r| r < current - 0.005)
            .unwrap_or(0.03)
    }
}

/// Properly percent-encode local file paths (handles spaces, brackets, Unicode/Telugu/Kannada).
pub fn path_to_file_uri(path: &Path) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let cleaned = abs.to_string_lossy();
    let stripped = cleaned.strip_prefix(r"\\?\").unwrap_or(&cleaned);
    let normalized = Path::new(stripped);
    if let Ok(u) = url::Url::from_file_path(normalized) {
        u.into()
    } else {
        let slash = stripped.replace('\\', "/");
        let encoded =
            percent_encoding::utf8_percent_encode(&slash, percent_encoding::CONTROLS).to_string();
        format!("file:///{}", encoded.replace(' ', "%20"))
    }
}

/// Build snapshot filename (`snapshot-prefix`, timestamp or sequential).
pub fn build_snapshot_filename(
    dir: &Path,
    prefix: &str,
    format: &str,
    sequential: bool,
    seq_num: u32,
) -> std::path::PathBuf {
    let ext = match format.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => "jpg",
        "tiff" | "tif" => "tiff",
        _ => "png",
    };
    let name = if sequential {
        format!("{prefix}{seq_num:05}.{ext}")
    } else {
        let now = chrono::Local::now().format("%Y-%m-%d-%Hh%Mm%Ss");
        format!("{prefix}{now}-{seq_num:03}.{ext}")
    };
    dir.join(name)
}
