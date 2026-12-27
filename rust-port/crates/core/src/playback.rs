use regex::Regex;
use serde::{Deserialize, Serialize};

/// A->B loop state machine (`input_manager.cpp:946-974`).
/// Note `Q-001`: VLC treats `time == 0` as unset; here we use `Option<i64>` cleanly unless
/// legacy zero behavior is explicitly enabled.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AbLoop {
    pub a_ms: Option<i64>,
    pub b_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbLoopStep {
    SetA(i64),
    SetBAndLoop { a_ms: i64, b_ms: i64 },
    Cleared,
}

impl AbLoop {
    pub fn press(&mut self, current_ms: i64, preserve_zero_quirk: bool) -> AbLoopStep {
        let cur = current_ms.max(0);
        if preserve_zero_quirk && cur == 0 && (self.a_ms.is_none() || self.b_ms.is_none()) {
            // Preserve Q-001 exact quirk when requested.
            return AbLoopStep::Cleared;
        }
        match (self.a_ms, self.b_ms) {
            (None, _) => {
                self.a_ms = Some(cur);
                self.b_ms = None;
                AbLoopStep::SetA(cur)
            }
            (Some(a), None) => {
                let (lo, hi) = if cur >= a { (a, cur) } else { (cur, a) };
                self.a_ms = Some(lo);
                self.b_ms = Some(hi);
                AbLoopStep::SetBAndLoop { a_ms: lo, b_ms: hi }
            }
            (Some(_), Some(_)) => {
                self.a_ms = None;
                self.b_ms = None;
                AbLoopStep::Cleared
            }
        }
    }

    pub fn should_jump_to_a(&self, current_ms: i64) -> Option<i64> {
        if let (Some(a), Some(b)) = (self.a_ms, self.b_ms)
            && b > a
            && current_ms >= b
        {
            return Some(a);
        }
        None
    }

    pub fn clear(&mut self) {
        self.a_ms = None;
        self.b_ms = None;
    }

    pub fn label(&self) -> &'static str {
        match (self.a_ms, self.b_ms) {
            (None, _) => "A-B",
            (Some(_), None) => "A→?",
            (Some(_), Some(_)) => "A↔B",
        }
    }
}

/// Resume playback policy matching VLC `input_manager.cpp:167-169` (`Q-007`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContinuePlaybackMode {
    Never,
    #[default]
    Ask,
    Always,
}

pub fn should_save_resume_position(position: f32, length_ms: i64) -> bool {
    length_ms >= 60_000 && (0.05..=0.95).contains(&position)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub name: String,
    pub time_ms: i64,
    /// Matches Q-019 (VLC always displays "-" in bytes column).
    pub bytes_display: String,
}

impl Bookmark {
    pub fn new(name: impl Into<String>, time_ms: i64) -> Self {
        Self {
            name: name.into(),
            time_ms: time_ms.max(0),
            bytes_display: "-".to_owned(),
        }
    }
}

/// Recent media entry (`recents.cpp:54-181`, cap 10 displayed).
pub const RECENTS_MAX: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentEntry {
    pub mrl: String,
    pub resume_ms: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecentList {
    pub items: Vec<RecentEntry>,
}

impl RecentList {
    pub fn add(&mut self, mrl: &str, filter_regex: &str) {
        if mrl.trim().is_empty() {
            return;
        }
        if !filter_regex.trim().is_empty()
            && let Ok(re) = Regex::new(filter_regex)
            && re.is_match(mrl)
        {
            return;
        }
        let existing_resume = self
            .items
            .iter()
            .find(|e| e.mrl == mrl)
            .map(|e| e.resume_ms)
            .unwrap_or(0);
        self.items.retain(|e| e.mrl != mrl);
        self.items.insert(
            0,
            RecentEntry {
                mrl: mrl.to_owned(),
                resume_ms: existing_resume,
            },
        );
        self.items.truncate(RECENTS_MAX);
    }

    pub fn set_resume_ms(&mut self, mrl: &str, resume_ms: i64) {
        if let Some(entry) = self.items.iter_mut().find(|e| e.mrl == mrl) {
            entry.resume_ms = resume_ms.max(0);
        }
    }

    pub fn resume_ms(&self, mrl: &str) -> i64 {
        self.items
            .iter()
            .find(|e| e.mrl == mrl)
            .map(|e| e.resume_ms)
            .unwrap_or(0)
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Shortcut label matching Q-009 (`Ctrl+1`..`Ctrl+9` for indices 0..=8; none for index 9).
    pub fn shortcut_for_index(idx: usize) -> Option<String> {
        if idx < 9 {
            Some(format!("Ctrl+{}", idx + 1))
        } else {
            None
        }
    }
}

/// Track synchronization bookmark math (`dialogs_provider.cpp:267`).
#[derive(Debug, Clone, Default)]
pub struct SyncBookmarks {
    pub audio_mark_ms: Option<i64>,
    pub sub_mark_ms: Option<i64>,
}

impl SyncBookmarks {
    pub fn mark_audio(&mut self, time_ms: i64) {
        self.audio_mark_ms = Some(time_ms);
    }

    pub fn mark_sub(&mut self, time_ms: i64) {
        self.sub_mark_ms = Some(time_ms);
    }

    /// Compute subtitle delay delta in ms to align marked subtitle with marked audio.
    pub fn compute_sub_delay_delta_ms(&self) -> Option<i64> {
        let a = self.audio_mark_ms?;
        let s = self.sub_mark_ms?;
        Some(a - s)
    }

    pub fn reset(&mut self) {
        self.audio_mark_ms = None;
        self.sub_mark_ms = None;
    }
}
