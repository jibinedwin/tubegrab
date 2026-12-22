use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

static TASK_COUNTER: AtomicU64 = AtomicU64::new(1);

fn next_task_id() -> String {
    let seq = TASK_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}-{seq:x}")
}

use super::formats::{quality_label, sanitize_filename};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadState {
    Queued,
    Downloading,
    Paused,
    Processing,
    Completed,
    Failed,
    Cancelled,
}

impl DownloadState {
    pub fn is_active(self) -> bool {
        matches!(self, Self::Queued | Self::Downloading | Self::Processing)
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Downloading => "Downloading",
            Self::Paused => "Paused",
            Self::Processing => "Processing",
            Self::Completed => "Completed",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DownloadSpec {
    pub url: String,
    pub video_id: String,
    pub title: String,
    pub channel: String,
    pub thumbnail: String,
    pub duration: u64,
    pub mode: String,      // "video" or "audio"
    pub height: u32,       // 0 = best
    pub container: String, // "mp4", "mkv", "mp3", "m4a", "wav", "flac"
    pub audio_kbps: u32,   // 0 = best/original
    pub outdir: String,
    pub temp_dir: String,
    pub custom_name: String,
    pub ffmpeg: String,
    pub auto_name: bool,
    pub platform: String, // "youtube" or "instagram"
    pub playlist_item: usize,
}

impl DownloadSpec {
    pub fn quality_text(&self) -> String {
        if self.mode == "audio" {
            if self.audio_kbps == 0 {
                "Best audio".to_string()
            } else {
                format!("{} kbps", self.audio_kbps)
            }
        } else if self.height > 0 {
            quality_label(self.height)
        } else {
            "Best available".to_string()
        }
    }

    pub fn quality_suffix(&self) -> String {
        if self.mode == "audio" {
            if self.audio_kbps > 0 {
                format!("{}kbps", self.audio_kbps)
            } else {
                "best-audio".to_string()
            }
        } else if self.height > 0 {
            format!("{}p", self.height)
        } else {
            "best".to_string()
        }
    }

    pub fn output_exts(&self) -> &'static [&'static str] {
        if self.mode == "audio" {
            &["mp3", "m4a", "wav", "flac", "opus", "aac"]
        } else {
            &["mp4", "mkv", "webm", "mov", "avi"]
        }
    }

    pub fn format_selector(&self) -> String {
        if self.platform == "instagram" {
            return "bestvideo+bestaudio/best[ext=mp4]/best".to_string();
        }
        if self.mode == "audio" {
            return "bestaudio/best".to_string();
        }
        let h = self.height;
        if h == 0 {
            return if self.container == "mp4" {
                "bv*[ext=mp4]+ba[ext=m4a]/bv*+ba/b".to_string()
            } else {
                "bv*+ba/b".to_string()
            };
        }
        if self.container == "mp4" {
            format!(
                "bv*[height={h}][ext=mp4]+ba[ext=m4a]/bv*[height={h}]+ba/b[height={h}]/bv*[height<={h}][ext=mp4]+ba[ext=m4a]/bv*[height<={h}]+ba/b[height<={h}]/b"
            )
        } else {
            format!(
                "bv*[height={h}]+ba/bv*[height={h}]+ba/b[height={h}]/bv*[height<={h}]+ba/bv*[height<={h}]+ba/b[height<={h}]/b"
            )
        }
    }
}

pub struct DownloadTask {
    pub task_id: String,
    pub spec: DownloadSpec,
    pub state: DownloadState,
    pub stage: String,
    pub downloaded: u64,
    pub total: u64,
    pub speed: f64,
    pub eta: f64,
    pub filepath: String,
    pub filesize: u64,
    pub error: String,
    pub pause_flag: Arc<AtomicBool>,
    pub cancel_flag: Arc<AtomicBool>,
}

impl DownloadTask {
    pub fn new(spec: DownloadSpec) -> Self {
        Self {
            task_id: next_task_id(),
            spec,
            state: DownloadState::Queued,
            stage: "Waiting in queue...".to_string(),
            downloaded: 0,
            total: 0,
            speed: 0.0,
            eta: 0.0,
            filepath: String::new(),
            filesize: 0,
            error: String::new(),
            pause_flag: Arc::new(AtomicBool::new(false)),
            cancel_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn percent(&self) -> u8 {
        if let Some(pct) = self.downloaded.saturating_mul(100).checked_div(self.total) {
            pct.min(100) as u8
        } else if self.state == DownloadState::Completed {
            100
        } else {
            0
        }
    }

    pub fn reset_flags(&self) {
        self.pause_flag.store(false, Ordering::SeqCst);
        self.cancel_flag.store(false, Ordering::SeqCst);
    }
}

pub fn build_yt_dlp_args(spec: &DownloadSpec) -> Vec<String> {
    let suffix = spec.quality_suffix();
    let template = if !spec.custom_name.is_empty() {
        let base = sanitize_filename(&spec.custom_name).replace('%', "%%");
        format!("{base}.%(ext)s")
    } else if spec.auto_name {
        format!("%(title).150B [%(id)s] {suffix}.%(ext)s")
    } else {
        format!("%(id)s {suffix}.%(ext)s")
    };

    let mut args = vec![
        "--format".to_string(),
        spec.format_selector(),
        "--output".to_string(),
        template,
        "--paths".to_string(),
        format!("home:{}", spec.outdir),
        "--paths".to_string(),
        format!(
            "temp:{}",
            if spec.temp_dir.is_empty() {
                &spec.outdir
            } else {
                &spec.temp_dir
            }
        ),
        "--newline".to_string(),
        "--progress-template".to_string(),
        "download:TG_PROG:%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s".to_string(),
        "--print".to_string(),
        "after_move:TG_FILE:%(filepath)s".to_string(),
        "--no-warnings".to_string(),
        "--no-color".to_string(),
        "--no-cache-dir".to_string(),
        "--continue".to_string(),
        "--no-overwrites".to_string(),
        "--retries".to_string(),
        "10".to_string(),
        "--fragment-retries".to_string(),
        "10".to_string(),
        "--extractor-retries".to_string(),
        "3".to_string(),
        "--socket-timeout".to_string(),
        "25".to_string(),
        "--concurrent-fragments".to_string(),
        "4".to_string(),
        "--windows-filenames".to_string(),
    ];

    if spec.playlist_item > 0 {
        args.push("--playlist-items".to_string());
        args.push(spec.playlist_item.to_string());
    } else {
        args.push("--no-playlist".to_string());
    }

    if !spec.ffmpeg.is_empty() {
        args.push("--ffmpeg-location".to_string());
        args.push(spec.ffmpeg.clone());
    }

    if spec.mode == "audio" {
        args.push("--extract-audio".to_string());
        args.push("--audio-format".to_string());
        args.push(spec.container.clone());
        args.push("--audio-quality".to_string());
        args.push(if spec.audio_kbps > 0 {
            format!("{}K", spec.audio_kbps)
        } else {
            "0".to_string()
        });
        args.push("--embed-metadata".to_string());
    } else {
        args.push("--merge-output-format".to_string());
        args.push(if spec.container == "mkv" {
            "mkv".to_string()
        } else {
            "mp4".to_string()
        });
        args.push("--embed-metadata".to_string());
    }

    args.push(spec.url.clone());
    args
}

pub fn resolve_output_file(spec: &DownloadSpec) -> Option<String> {
    let outdir = Path::new(&spec.outdir);
    if !outdir.is_dir() {
        return None;
    }
    let marker = if spec.custom_name.is_empty() {
        format!("[{}]", spec.video_id)
    } else {
        sanitize_filename(&spec.custom_name)
    };
    let suffix_tag = if spec.custom_name.is_empty() {
        format!(" {}.", spec.quality_suffix())
    } else {
        String::new()
    };

    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    if let Ok(entries) = std::fs::read_dir(outdir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.ends_with(".part") || name.ends_with(".ytdl") || name.contains(".part-Frag") {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            if !spec.output_exts().contains(&ext.as_str()) {
                continue;
            }
            if !marker.is_empty() && !name.contains(&marker) {
                continue;
            }
            if !suffix_tag.is_empty() && !name.contains(&suffix_tag) {
                continue;
            }
            if let Ok(meta) = entry.metadata() {
                if meta.len() > 0 {
                    let mtime = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
                    if best.as_ref().map(|(t, _)| mtime > *t).unwrap_or(true) {
                        best = Some((mtime, path));
                    }
                }
            }
        }
    }
    best.map(|(_, p)| p.to_string_lossy().into_owned())
}

pub fn cleanup_partial_files(spec: &DownloadSpec) {
    let mut markers = vec![format!("[{}]", spec.video_id)];
    if !spec.custom_name.is_empty() {
        markers.push(sanitize_filename(&spec.custom_name));
    }

    for (folder, is_temp) in [(&spec.outdir, false), (&spec.temp_dir, true)] {
        if folder.is_empty() {
            continue;
        }
        let dir = Path::new(folder);
        if !dir.is_dir() {
            continue;
        }
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !markers.iter().any(|m| !m.is_empty() && name.contains(m)) {
                    continue;
                }
                let is_partial = name.ends_with(".part")
                    || name.ends_with(".ytdl")
                    || name.ends_with(".temp")
                    || name.contains(".part-Frag")
                    || (is_temp && name.contains(".f"));
                if is_partial {
                    let _ = std::fs::remove_file(path);
                }
            }
        }
    }
}
