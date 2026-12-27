#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use rustplay_core::playback::{Bookmark, RecentList};
use rustplay_core::settings::AppSettings;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("TOML decode error: {0}")]
    Decode(#[from] toml::de::Error),
    #[error("TOML encode error: {0}")]
    Encode(#[from] toml::ser::Error),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UserData {
    pub recents: RecentList,
    pub bookmarks: BTreeMap<String, Vec<Bookmark>>,
}

pub struct AppStore {
    config_dir: PathBuf,
}

impl AppStore {
    pub fn default_dir() -> PathBuf {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("RustPlay");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".config").join("rustplay");
        }
        PathBuf::from(".").join("rustplay-data")
    }

    pub fn open(config_dir: impl Into<PathBuf>) -> Result<Self, StorageError> {
        let dir = config_dir.into();
        fs::create_dir_all(&dir).map_err(|source| StorageError::Io {
            path: dir.clone(),
            source,
        })?;
        Ok(Self { config_dir: dir })
    }

    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    pub fn settings_path(&self) -> PathBuf {
        self.config_dir.join("settings.toml")
    }

    pub fn userdata_path(&self) -> PathBuf {
        self.config_dir.join("userdata.toml")
    }

    pub fn load_settings(&self) -> Result<AppSettings, StorageError> {
        let p = self.settings_path();
        if !p.is_file() {
            return Ok(AppSettings::default());
        }
        let raw = fs::read_to_string(&p).map_err(|source| StorageError::Io {
            path: p.clone(),
            source,
        })?;
        Ok(toml::from_str(&raw)?)
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), StorageError> {
        let p = self.settings_path();
        let text = toml::to_string_pretty(settings)?;
        atomic_write(&p, text.as_bytes())
    }

    pub fn load_userdata(&self) -> Result<UserData, StorageError> {
        let p = self.userdata_path();
        if !p.is_file() {
            return Ok(UserData::default());
        }
        let raw = fs::read_to_string(&p).map_err(|source| StorageError::Io {
            path: p.clone(),
            source,
        })?;
        Ok(toml::from_str(&raw)?)
    }

    pub fn save_userdata(&self, data: &UserData) -> Result<(), StorageError> {
        let p = self.userdata_path();
        let text = toml::to_string_pretty(data)?;
        atomic_write(&p, text.as_bytes())
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), StorageError> {
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, bytes).map_err(|source| StorageError::Io {
        path: tmp.clone(),
        source,
    })?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path).map_err(|source| StorageError::Io {
        path: path.to_path_buf(),
        source,
    })
}
