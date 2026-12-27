use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlaylistItem {
    pub id: u64,
    pub mrl: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub track_number: String,
    pub description: String,
    pub rating: String,
    pub cover_url: String,
    pub disc_number: String,
    pub date: String,
    pub duration_ms: i64,
    pub options: Vec<String>,
}

impl PlaylistItem {
    pub fn display_title(&self) -> &str {
        if !self.title.trim().is_empty() {
            &self.title
        } else if let Some(name) = self.mrl.rsplit(['/', '\\']).next()
            && !name.is_empty()
        {
            name
        } else {
            &self.mrl
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn cycle(self) -> Self {
        match self {
            RepeatMode::Off => RepeatMode::All,
            RepeatMode::All => RepeatMode::One,
            RepeatMode::One => RepeatMode::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            RepeatMode::Off => "Loop: Off",
            RepeatMode::All => "Loop: All",
            RepeatMode::One => "Loop: One",
        }
    }
}

/// All 13 VLC playlist sort columns from `components/playlist/sorting.h:31-137`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Title,
    Duration,
    Artist,
    Genre,
    Album,
    TrackNumber,
    Description,
    Uri,
    Id,
    Rating,
    Cover,
    DiscNumber,
    Date,
}

impl SortColumn {
    pub fn all() -> &'static [SortColumn] {
        &[
            SortColumn::Title,
            SortColumn::Duration,
            SortColumn::Artist,
            SortColumn::Genre,
            SortColumn::Album,
            SortColumn::TrackNumber,
            SortColumn::Description,
            SortColumn::Uri,
            SortColumn::Id,
            SortColumn::Rating,
            SortColumn::Cover,
            SortColumn::DiscNumber,
            SortColumn::Date,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            SortColumn::Title => "Title",
            SortColumn::Duration => "Duration",
            SortColumn::Artist => "Artist",
            SortColumn::Genre => "Genre",
            SortColumn::Album => "Album",
            SortColumn::TrackNumber => "Track #",
            SortColumn::Description => "Description",
            SortColumn::Uri => "URI",
            SortColumn::Id => "ID",
            SortColumn::Rating => "Rating",
            SortColumn::Cover => "Cover",
            SortColumn::DiscNumber => "Disc #",
            SortColumn::Date => "Date",
        }
    }
}

#[derive(Debug, Default)]
pub struct Playlist {
    pub items: Vec<PlaylistItem>,
    pub current_index: Option<usize>,
    pub repeat: RepeatMode,
    pub random: bool,
    next_id: u64,
    rng_state: u64,
}

impl Playlist {
    pub fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        Self {
            next_id: 1,
            rng_state: seed | 1,
            ..Self::default()
        }
    }

    pub fn add(&mut self, mut item: PlaylistItem) -> usize {
        item.id = self.next_id;
        self.next_id += 1;
        self.items.push(item);
        self.items.len() - 1
    }

    pub fn replace_single(&mut self, item: PlaylistItem) -> usize {
        self.items.clear();
        let idx = self.add(item);
        self.current_index = Some(idx);
        idx
    }

    pub fn remove(&mut self, index: usize) {
        if index >= self.items.len() {
            return;
        }
        self.items.remove(index);
        self.current_index = match self.current_index {
            None => None,
            Some(_) if self.items.is_empty() => None,
            Some(cur) if cur == index => Some(index.min(self.items.len() - 1)),
            Some(cur) if cur > index => Some(cur - 1),
            Some(cur) => Some(cur),
        };
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.current_index = None;
    }

    pub fn move_item(&mut self, from: usize, to: usize) {
        if from >= self.items.len() || to >= self.items.len() || from == to {
            return;
        }
        let cur_id = self.current().map(|i| i.id);
        let item = self.items.remove(from);
        self.items.insert(to, item);
        if let Some(id) = cur_id {
            self.current_index = self.items.iter().position(|i| i.id == id);
        }
    }

    pub fn current(&self) -> Option<&PlaylistItem> {
        self.current_index.and_then(|i| self.items.get(i))
    }

    pub fn current_mut(&mut self) -> Option<&mut PlaylistItem> {
        self.current_index.and_then(|i| self.items.get_mut(i))
    }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x
    }

    pub fn advance_next(&mut self, manual: bool) -> Option<usize> {
        let len = self.items.len();
        if len == 0 {
            return None;
        }
        if !manual && self.repeat == RepeatMode::One {
            return self.current_index.or(Some(0));
        }
        if self.random && len > 1 {
            let cur = self.current_index.unwrap_or(0);
            let mut next = (self.next_rand() as usize) % len;
            if next == cur {
                next = (cur + 1) % len;
            }
            self.current_index = Some(next);
            return Some(next);
        }
        let next = match self.current_index {
            None => 0,
            Some(i) if i + 1 < len => i + 1,
            Some(_) if self.repeat == RepeatMode::All || manual => 0,
            Some(_) => return None,
        };
        self.current_index = Some(next);
        Some(next)
    }

    pub fn advance_prev(&mut self) -> Option<usize> {
        let len = self.items.len();
        if len == 0 {
            return None;
        }
        let prev = match self.current_index {
            None | Some(0) => len - 1,
            Some(i) => i - 1,
        };
        self.current_index = Some(prev);
        Some(prev)
    }

    pub fn sort_by(&mut self, col: SortColumn, ascending: bool) {
        let cur_id = self.current().map(|i| i.id);
        self.items.sort_by(|a, b| {
            let ord = match col {
                SortColumn::Title => cmp_ci(a.display_title(), b.display_title()),
                SortColumn::Duration => a.duration_ms.cmp(&b.duration_ms),
                SortColumn::Artist => cmp_ci(&a.artist, &b.artist),
                SortColumn::Genre => cmp_ci(&a.genre, &b.genre),
                SortColumn::Album => cmp_ci(&a.album, &b.album),
                SortColumn::TrackNumber => cmp_num_or_str(&a.track_number, &b.track_number),
                SortColumn::Description => cmp_ci(&a.description, &b.description),
                SortColumn::Uri => cmp_ci(&a.mrl, &b.mrl),
                SortColumn::Id => a.id.cmp(&b.id),
                SortColumn::Rating => cmp_num_or_str(&a.rating, &b.rating),
                SortColumn::Cover => cmp_ci(&a.cover_url, &b.cover_url),
                SortColumn::DiscNumber => cmp_num_or_str(&a.disc_number, &b.disc_number),
                SortColumn::Date => cmp_ci(&a.date, &b.date),
            };
            if ascending { ord } else { ord.reverse() }
        });
        if let Some(id) = cur_id {
            self.current_index = self.items.iter().position(|i| i.id == id);
        }
    }

    pub fn filtered_indices(&self, query: &str) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return (0..self.items.len()).collect();
        }
        self.items
            .iter()
            .enumerate()
            .filter(|(_, it)| {
                it.display_title().to_lowercase().contains(&q)
                    || it.artist.to_lowercase().contains(&q)
                    || it.album.to_lowercase().contains(&q)
                    || it.mrl.to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn export_m3u(&self) -> String {
        let mut out = String::from("#EXTM3U\n");
        for it in &self.items {
            let secs = if it.duration_ms > 0 {
                it.duration_ms / 1000
            } else {
                -1
            };
            out.push_str(&format!("#EXTINF:{secs},{}\n{}\n", it.display_title(), it.mrl));
        }
        out
    }

    pub fn export_xspf(&self) -> String {
        let mut out = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <playlist xmlns=\"http://xspf.org/ns/0/\" version=\"1\">\n\
             \t<title>Playlist</title>\n\
             \t<trackList>\n",
        );
        for it in &self.items {
            out.push_str("\t\t<track>\n");
            out.push_str(&format!("\t\t\t<location>{}</location>\n", xml_escape(&it.mrl)));
            out.push_str(&format!(
                "\t\t\t<title>{}</title>\n",
                xml_escape(it.display_title())
            ));
            if !it.artist.is_empty() {
                out.push_str(&format!(
                    "\t\t\t<creator>{}</creator>\n",
                    xml_escape(&it.artist)
                ));
            }
            if !it.album.is_empty() {
                out.push_str(&format!(
                    "\t\t\t<album>{}</album>\n",
                    xml_escape(&it.album)
                ));
            }
            if it.duration_ms > 0 {
                out.push_str(&format!("\t\t\t<duration>{}</duration>\n", it.duration_ms));
            }
            out.push_str("\t\t</track>\n");
        }
        out.push_str("\t</trackList>\n</playlist>\n");
        out
    }

    pub fn export_html(&self) -> String {
        let mut out = String::from(
            "<!DOCTYPE html><html><head><meta charset=\"UTF-8\"><title>Playlist</title></head><body><h1>Playlist</h1><ol>\n",
        );
        for it in &self.items {
            out.push_str(&format!(
                "<li>{} ({})</li>\n",
                xml_escape(it.display_title()),
                xml_escape(&it.mrl)
            ));
        }
        out.push_str("</ol></body></html>\n");
        out
    }
}

fn cmp_ci(a: &str, b: &str) -> Ordering {
    a.to_lowercase().cmp(&b.to_lowercase())
}

fn cmp_num_or_str(a: &str, b: &str) -> Ordering {
    match (a.trim().parse::<i64>(), b.trim().parse::<i64>()) {
        (Ok(na), Ok(nb)) => na.cmp(&nb),
        _ => cmp_ci(a, b),
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Parse M3U/M3U8 lines relative to `base_dir` (UTF-8 safe for Telugu/Kannada).
pub fn parse_m3u(content: &str, base_dir: Option<&Path>) -> Vec<PlaylistItem> {
    let mut out = Vec::new();
    let mut pending_title = String::new();
    let mut pending_dur = 0i64;
    for raw in content.lines() {
        let line = raw.trim().trim_start_matches('\u{feff}');
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXTINF:") {
            if let Some((dur, title)) = rest.split_once(',') {
                pending_dur = dur.trim().parse::<i64>().unwrap_or(0).max(0) * 1000;
                pending_title = title.trim().to_owned();
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        let mrl = if line.contains("://") {
            line.to_owned()
        } else if let Some(base) = base_dir {
            let p = Path::new(line);
            let joined = if p.is_absolute() {
                p.to_path_buf()
            } else {
                base.join(p)
            };
            crate::format::path_to_file_uri(&joined)
        } else {
            line.to_owned()
        };
        out.push(PlaylistItem {
            mrl,
            title: std::mem::take(&mut pending_title),
            duration_ms: std::mem::take(&mut pending_dur),
            ..PlaylistItem::default()
        });
    }
    out
}

/// Open folder behavior matching `dialogs_provider.cpp:585-626` (`VIDEO_TS` / `BDMV` detection).
pub fn scan_folder(
    dir: &Path,
    recursive: bool,
    ignore_exts_csv: &str,
    include_dotfiles: bool,
) -> Vec<PlaylistItem> {
    if dir.join("VIDEO_TS").is_dir() {
        return vec![PlaylistItem {
            mrl: format!("dvd:///{}", dir.to_string_lossy().replace('\\', "/")),
            title: dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "DVD".to_owned()),
            ..PlaylistItem::default()
        }];
    }
    if dir.join("BDMV").is_dir() {
        return vec![PlaylistItem {
            mrl: format!("bluray:///{}", dir.to_string_lossy().replace('\\', "/")),
            title: dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Blu-ray".to_owned()),
            ..PlaylistItem::default()
        }];
    }

    let ignored: Vec<String> = ignore_exts_csv
        .split(',')
        .map(|s| s.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let mut files = Vec::new();
    collect_files(dir, recursive, include_dotfiles, &ignored, &mut files);
    files.sort();
    files
        .into_iter()
        .map(|p| PlaylistItem {
            title: p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            mrl: crate::format::path_to_file_uri(&p),
            ..PlaylistItem::default()
        })
        .collect()
}

fn collect_files(
    dir: &Path,
    recursive: bool,
    include_dotfiles: bool,
    ignored: &[String],
    out: &mut Vec<PathBuf>,
) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !include_dotfiles && name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            if recursive {
                collect_files(&path, true, include_dotfiles, ignored, out);
            }
        } else if path.is_file() {
            if !crate::mrl::is_media_ext(&path) {
                continue;
            }
            if let Some(ext) = path.extension().and_then(|e| e.to_str())
                && ignored.iter().any(|ig| ig == &ext.to_ascii_lowercase())
            {
                continue;
            }
            out.push(path);
        }
    }
}
