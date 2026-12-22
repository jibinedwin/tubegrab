use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::errors::AppError;
use super::formats::{format_duration, format_size, quality_label};

pub const SETTINGS_FILE: &str = "settings.json";
pub const HISTORY_FILE: &str = "history.json";
const HISTORY_FILE_VERSION: u32 = 1;

type SettingsMap = BTreeMap<String, Value>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub platform: String,
    pub video_id: String,
    pub url: String,
    pub title: String,
    pub channel: String,
    pub mode: String,
    pub quality: String,
    pub container: String,
    pub filepath: String,
    pub filesize: u64,
    pub thumbnail: String,
    pub duration: u64,
    pub created_at: String,
}

impl HistoryEntry {
    pub fn summary(&self) -> String {
        let quality = if self.mode == "audio" {
            if self.quality.is_empty() || self.quality == "best" {
                "Best audio".to_string()
            } else {
                format!("{} audio", self.quality)
            }
        } else if let Ok(h) = self.quality.parse::<u32>() {
            if h > 0 {
                quality_label(h)
            } else {
                "Best video".to_string()
            }
        } else {
            "Best video".to_string()
        };
        format!(
            "{quality} · {} · {}",
            format_size(self.filesize),
            format_duration(self.duration)
        )
    }
}

/// Shape of `history.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct HistoryFile {
    #[serde(default = "history_version")]
    version: u32,
    #[serde(default)]
    next_id: i64,
    #[serde(default)]
    entries: Vec<HistoryEntry>,
}

fn history_version() -> u32 {
    HISTORY_FILE_VERSION
}

impl Default for HistoryFile {
    fn default() -> Self {
        Self {
            version: HISTORY_FILE_VERSION,
            next_id: 1,
            entries: Vec::new(),
        }
    }
}

#[derive(Debug)]
struct HistoryState {
    next_id: i64,
    entries: Vec<HistoryEntry>,
}

#[derive(Clone)]
pub struct Storage {
    data_dir: PathBuf,
    settings_path: PathBuf,
    history_path: PathBuf,
    default_download: PathBuf,
    default_temp: PathBuf,
    settings: Arc<Mutex<SettingsMap>>,
    history: Arc<Mutex<HistoryState>>,
}

impl Storage {
    /// Opens the JSON storage in `data_dir`.
    ///
    /// Missing files start with defaults. A file with malformed JSON is kept
    /// as `<file>.corrupt` and the app starts with empty data for that file.
    pub fn open(
        data_dir: &Path,
        default_download: &Path,
        default_temp: &Path,
    ) -> Result<Self, AppError> {
        fs::create_dir_all(data_dir)?;

        let settings_path = data_dir.join(SETTINGS_FILE);
        let history_path = data_dir.join(HISTORY_FILE);

        let settings = load_json::<SettingsMap>(&settings_path, "settings")?;
        let history_file = load_json::<HistoryFile>(&history_path, "history")?;
        let max_id = history_file
            .entries
            .iter()
            .map(|entry| entry.id)
            .max()
            .unwrap_or(0);
        let history = HistoryState {
            next_id: history_file.next_id.max(max_id + 1).max(1),
            entries: history_file.entries,
        };

        let storage = Self {
            data_dir: data_dir.to_path_buf(),
            settings_path,
            history_path,
            default_download: default_download.to_path_buf(),
            default_temp: default_temp.to_path_buf(),
            settings: Arc::new(Mutex::new(settings)),
            history: Arc::new(Mutex::new(history)),
        };

        if storage.get_str("download_dir").is_empty() {
            storage.set_str("download_dir", &default_download.to_string_lossy())?;
        }
        if storage.get_str("ig_download_dir").is_empty() {
            storage.set_str(
                "ig_download_dir",
                &default_download.join("Instagram").to_string_lossy(),
            )?;
        }
        if storage.get_str("temp_dir").is_empty() {
            storage.set_str("temp_dir", &default_temp.to_string_lossy())?;
        }
        storage.ensure_dirs();
        Ok(storage)
    }

    fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
        mutex
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Folder that holds `settings.json` and `history.json`.
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn settings_path(&self) -> &Path {
        &self.settings_path
    }

    pub fn history_path(&self) -> &Path {
        &self.history_path
    }

    pub fn ensure_dirs(&self) {
        for key in ["download_dir", "ig_download_dir", "temp_dir"] {
            let dir = self.get_str(key);
            if !dir.is_empty() {
                let _ = fs::create_dir_all(dir);
            }
        }
    }

    pub fn get_value(&self, key: &str) -> Option<Value> {
        Self::lock(&self.settings).get(key).cloned()
    }

    pub fn get_str(&self, key: &str) -> String {
        match self.get_value(key) {
            Some(Value::String(s)) => s,
            _ => match key {
                "video_format" => "mp4".to_string(),
                "audio_format" => "mp3".to_string(),
                "theme" => "dark".to_string(),
                _ => String::new(),
            },
        }
    }

    pub fn get_u64(&self, key: &str, default: u64) -> u64 {
        match self.get_value(key) {
            Some(Value::Number(n)) => n.as_u64().unwrap_or(default),
            _ => match key {
                "max_concurrent" => 2,
                _ => default,
            },
        }
    }

    pub fn get_bool(&self, key: &str, default: bool) -> bool {
        match self.get_value(key) {
            Some(Value::Bool(b)) => b,
            _ => match key {
                "auto_filename" | "notifications" | "ig_auto_filename" => true,
                "open_folder_on_finish" | "ig_open_folder_on_finish" => false,
                _ => default,
            },
        }
    }

    pub fn set_value(&self, key: &str, value: Value) -> Result<(), AppError> {
        let mut settings = Self::lock(&self.settings);
        if settings.get(key) == Some(&value) {
            return Ok(());
        }
        let previous = settings.insert(key.to_string(), value);
        if let Err(err) = write_json_atomic(&self.settings_path, &*settings) {
            // Keep memory in sync with the file when the write fails.
            match previous {
                Some(old) => {
                    settings.insert(key.to_string(), old);
                }
                None => {
                    settings.remove(key);
                }
            }
            return Err(err);
        }
        Ok(())
    }

    pub fn set_str(&self, key: &str, val: &str) -> Result<(), AppError> {
        self.set_value(key, Value::String(val.to_string()))
    }

    pub fn set_u64(&self, key: &str, val: u64) -> Result<(), AppError> {
        self.set_value(key, Value::Number(val.into()))
    }

    pub fn set_bool(&self, key: &str, val: bool) -> Result<(), AppError> {
        self.set_value(key, Value::Bool(val))
    }

    /// Removes all preferences and writes the built-in defaults back.
    pub fn restore_defaults(&self) -> Result<(), AppError> {
        let mut defaults = SettingsMap::new();
        defaults.insert(
            "download_dir".to_string(),
            Value::String(self.default_download.to_string_lossy().into_owned()),
        );
        defaults.insert(
            "ig_download_dir".to_string(),
            Value::String(
                self.default_download
                    .join("Instagram")
                    .to_string_lossy()
                    .into_owned(),
            ),
        );
        defaults.insert(
            "temp_dir".to_string(),
            Value::String(self.default_temp.to_string_lossy().into_owned()),
        );

        let mut settings = Self::lock(&self.settings);
        write_json_atomic(&self.settings_path, &defaults)?;
        *settings = defaults;
        drop(settings);

        self.ensure_dirs();
        Ok(())
    }

    pub fn add_history(&self, entry: &HistoryEntry) -> Result<i64, AppError> {
        let mut state = Self::lock(&self.history);

        let id = state.next_id.max(1);
        let mut stored = entry.clone();
        stored.id = id;
        if stored.created_at.is_empty() {
            stored.created_at = local_timestamp();
        }

        let mut entries = state.entries.clone();
        entries.push(stored);
        let file = HistoryFile {
            version: HISTORY_FILE_VERSION,
            next_id: id + 1,
            entries: entries.clone(),
        };
        write_json_atomic(&self.history_path, &file)?;

        state.entries = entries;
        state.next_id = id + 1;
        Ok(id)
    }

    /// Returns history entries sorted by date, newest first.
    pub fn history(
        &self,
        limit: Option<usize>,
        query: &str,
        platform: &str,
    ) -> Result<Vec<HistoryEntry>, AppError> {
        let needle = query.trim().to_lowercase();
        let state = Self::lock(&self.history);

        let mut entries: Vec<HistoryEntry> = state
            .entries
            .iter()
            .filter(|entry| platform.is_empty() || entry.platform == platform)
            .filter(|entry| {
                needle.is_empty()
                    || entry.title.to_lowercase().contains(&needle)
                    || entry.channel.to_lowercase().contains(&needle)
            })
            .cloned()
            .collect();

        entries.sort_by(|a, b| {
            date_sort_key(&b.created_at)
                .cmp(&date_sort_key(&a.created_at))
                .then_with(|| b.id.cmp(&a.id))
        });
        if let Some(lim) = limit {
            entries.truncate(lim);
        }
        Ok(entries)
    }

    pub fn delete_history(&self, id: i64) -> Result<(), AppError> {
        let mut state = Self::lock(&self.history);
        let Some(pos) = state.entries.iter().position(|entry| entry.id == id) else {
            return Ok(());
        };

        let mut entries = state.entries.clone();
        entries.remove(pos);
        let file = HistoryFile {
            version: HISTORY_FILE_VERSION,
            next_id: state.next_id,
            entries: entries.clone(),
        };
        write_json_atomic(&self.history_path, &file)?;

        state.entries = entries;
        Ok(())
    }

    pub fn clear_history(&self) -> Result<(), AppError> {
        let mut state = Self::lock(&self.history);
        if state.entries.is_empty() {
            return Ok(());
        }

        let file = HistoryFile {
            version: HISTORY_FILE_VERSION,
            next_id: state.next_id,
            entries: Vec::new(),
        };
        write_json_atomic(&self.history_path, &file)?;

        state.entries.clear();
        Ok(())
    }

    pub fn history_count(&self) -> Result<usize, AppError> {
        Ok(Self::lock(&self.history).entries.len())
    }
}

fn local_timestamp() -> String {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::SYSTEMTIME;
        use windows_sys::Win32::System::SystemInformation::GetLocalTime;

        let mut time: SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { GetLocalTime(&mut time) };
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond
        )
    }
    #[cfg(not(windows))]
    {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("{secs}")
    }
}

fn date_sort_key(text: &str) -> String {
    let trimmed = text.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 19
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && matches!(bytes[10], b'T' | b' ')
        && bytes[13] == b':'
        && bytes[16] == b':'
    {
        return trimmed[..19].to_string();
    }
    trimmed.to_string()
}

/// Reads a JSON file. A missing file gives `T::default()`.
/// A malformed file is moved to `<file>.corrupt` and then treated as missing.
fn load_json<T: DeserializeOwned + Default>(path: &Path, label: &str) -> Result<T, AppError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(T::default()),
        Err(err) => {
            return Err(AppError::Storage(format!(
                "Could not read {label} file '{}': {err}",
                path.display()
            )));
        }
    };

    match serde_json::from_slice::<T>(&bytes) {
        Ok(value) => Ok(value),
        Err(err) => {
            eprintln!(
                "TubeGrab: {label} file '{}' is not valid JSON ({err}). The file was kept as '.corrupt' and {label} starts fresh.",
                path.display()
            );
            quarantine(path);
            Ok(T::default())
        }
    }
}

fn quarantine(path: &Path) {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("storage");
    let backup = path.with_file_name(format!("{file_name}.corrupt"));
    let _ = fs::remove_file(&backup);
    if let Err(err) = fs::rename(path, &backup) {
        eprintln!(
            "TubeGrab: could not move '{}' to backup: {err}",
            path.display()
        );
    }
}

/// Writes JSON through a temporary file and renames it into place.
/// A crash or a failed write never leaves a half-written data file.
fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), AppError> {
    let Some(parent) = path.parent() else {
        return Err(AppError::Storage(format!(
            "Invalid storage path '{}'",
            path.display()
        )));
    };
    fs::create_dir_all(parent)?;

    let data = serde_json::to_vec_pretty(value).map_err(|err| {
        AppError::Storage(format!("Could not encode '{}': {err}", path.display()))
    })?;

    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("storage.json");
    let tmp_path = path.with_file_name(format!("{file_name}.tmp"));

    let write_result = (|| -> std::io::Result<()> {
        let mut file = File::create(&tmp_path)?;
        file.write_all(&data)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(err) = write_result {
        let _ = fs::remove_file(&tmp_path);
        return Err(AppError::Storage(format!(
            "Could not write '{}': {err}",
            path.display()
        )));
    }

    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(AppError::Storage(format!(
            "Could not replace '{}': {err}",
            path.display()
        )));
    }
    Ok(())
}
