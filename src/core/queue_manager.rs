use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::runtime::Handle;

use super::downloader::{
    build_yt_dlp_args, cleanup_partial_files, resolve_output_file, DownloadSpec, DownloadState,
    DownloadTask,
};
use super::errors::{friendly_error, is_transient_error};
use super::ffmpeg_tools::{find_ffmpeg, find_yt_dlp};
use super::formats::sanitize_filename;
use super::process_manager::spawn_yt_dlp;
use super::storage::{HistoryEntry, Storage};

#[derive(Clone)]
pub struct DownloadManager {
    storage: Storage,
    rt: Handle,
    tasks: Arc<Mutex<Vec<Arc<Mutex<DownloadTask>>>>>,
    ffmpeg: String,
    yt_dlp: String,
}

impl DownloadManager {
    pub fn new(storage: Storage, rt: Handle) -> Self {
        Self {
            storage,
            rt,
            tasks: Arc::new(Mutex::new(Vec::new())),
            ffmpeg: find_ffmpeg().unwrap_or_default(),
            yt_dlp: find_yt_dlp().unwrap_or_default(),
        }
    }

    pub fn max_concurrent(&self) -> usize {
        self.storage.get_u64("max_concurrent", 2).clamp(1, 5) as usize
    }

    pub fn tasks_snapshot(&self) -> Vec<Arc<Mutex<DownloadTask>>> {
        self.tasks.lock().unwrap().clone()
    }

    pub fn add_task(&self, mut spec: DownloadSpec) -> (Arc<Mutex<DownloadTask>>, bool) {
        if spec.outdir.is_empty() {
            let key = if spec.platform == "instagram" {
                "ig_download_dir"
            } else {
                "download_dir"
            };
            spec.outdir = self.storage.get_str(key);
        }
        spec.temp_dir = self.storage.get_str("temp_dir");
        spec.ffmpeg = self.ffmpeg.clone();
        let auto_key = if spec.platform == "instagram" {
            "ig_auto_filename"
        } else {
            "auto_filename"
        };
        spec.auto_name = self.storage.get_bool(auto_key, true);
        if !spec.custom_name.is_empty() {
            spec.custom_name = sanitize_filename(&spec.custom_name);
        }

        let mut tasks = self.tasks.lock().unwrap();
        for existing in tasks.iter() {
            let guard = existing.lock().unwrap();
            if guard.state.is_terminal() {
                continue;
            }
            let o = &guard.spec;
            if o.platform == spec.platform
                && o.video_id == spec.video_id
                && o.mode == spec.mode
                && o.height == spec.height
                && o.container == spec.container
                && o.audio_kbps == spec.audio_kbps
            {
                return (existing.clone(), false);
            }
        }

        let task = Arc::new(Mutex::new(DownloadTask::new(spec)));
        tasks.push(task.clone());
        drop(tasks);

        self.pump();
        (task, true)
    }

    pub fn pause(&self, task: &Arc<Mutex<DownloadTask>>) {
        let mut t = task.lock().unwrap();
        match t.state {
            DownloadState::Queued => {
                t.state = DownloadState::Paused;
                t.stage = "Paused".to_string();
                drop(t);
                self.pump();
            }
            DownloadState::Downloading | DownloadState::Processing => {
                t.pause_flag.store(true, Ordering::SeqCst);
                t.stage = "Pausing...".to_string();
            }
            _ => {}
        }
    }

    pub fn resume(&self, task: &Arc<Mutex<DownloadTask>>) {
        let mut t = task.lock().unwrap();
        if t.state == DownloadState::Paused {
            t.reset_flags();
            t.error.clear();
            t.state = DownloadState::Queued;
            t.stage = "Waiting in queue...".to_string();
            drop(t);
            self.pump();
        }
    }

    pub fn cancel(&self, task: &Arc<Mutex<DownloadTask>>) {
        let mut t = task.lock().unwrap();
        if t.state.is_terminal() {
            return;
        }
        if matches!(t.state, DownloadState::Queued | DownloadState::Paused) {
            cleanup_partial_files(&t.spec);
            t.state = DownloadState::Cancelled;
            t.stage = "Cancelled".to_string();
        } else {
            t.cancel_flag.store(true, Ordering::SeqCst);
            t.stage = "Cancelling...".to_string();
        }
    }

    pub fn retry(&self, task: &Arc<Mutex<DownloadTask>>) {
        let mut t = task.lock().unwrap();
        if matches!(t.state, DownloadState::Failed | DownloadState::Cancelled) {
            t.reset_flags();
            t.error.clear();
            t.downloaded = 0;
            t.total = 0;
            t.speed = 0.0;
            t.eta = 0.0;
            t.state = DownloadState::Queued;
            t.stage = "Waiting in queue...".to_string();
            drop(t);
            self.pump();
        }
    }

    pub fn remove(&self, task: &Arc<Mutex<DownloadTask>>) {
        let id = {
            let t = task.lock().unwrap();
            if t.state.is_active() {
                return;
            }
            t.task_id.clone()
        };
        let mut tasks = self.tasks.lock().unwrap();
        tasks.retain(|item| item.lock().unwrap().task_id != id);
    }

    pub fn dismiss_finished(&self) {
        let mut tasks = self.tasks.lock().unwrap();
        tasks.retain(|item| !item.lock().unwrap().state.is_terminal());
    }

    pub fn pause_all(&self) {
        let snapshot = self.tasks_snapshot();
        for task in snapshot {
            if task.lock().unwrap().state.is_active() {
                self.pause(&task);
            }
        }
    }

    pub fn resume_all(&self) {
        let snapshot = self.tasks_snapshot();
        for task in snapshot {
            if task.lock().unwrap().state == DownloadState::Paused {
                self.resume(&task);
            }
        }
    }

    pub fn pump(&self) {
        let max_c = self.max_concurrent();
        let snapshot = self.tasks_snapshot();
        let mut running_count = snapshot
            .iter()
            .filter(|t| {
                let s = t.lock().unwrap().state;
                matches!(s, DownloadState::Downloading | DownloadState::Processing)
            })
            .count();

        for task in snapshot {
            if running_count >= max_c {
                break;
            }
            let should_start = {
                let mut t = task.lock().unwrap();
                if t.state == DownloadState::Queued {
                    t.reset_flags();
                    t.error.clear();
                    t.state = DownloadState::Downloading;
                    t.stage = "Starting download...".to_string();
                    true
                } else {
                    false
                }
            };
            if should_start {
                running_count += 1;
                let mgr = self.clone();
                let task_clone = task.clone();
                self.rt.spawn(async move {
                    mgr.run_task(task_clone).await;
                });
            }
        }
    }

    async fn run_task(&self, task: Arc<Mutex<DownloadTask>>) {
        let (spec, pause_flag, cancel_flag) = {
            let t = task.lock().unwrap();
            (t.spec.clone(), t.pause_flag.clone(), t.cancel_flag.clone())
        };

        if self.yt_dlp.is_empty() {
            let mut t = task.lock().unwrap();
            t.state = DownloadState::Failed;
            t.stage = "Failed".to_string();
            t.error =
                "yt-dlp executable was not found. Place yt-dlp.exe in 'bin' or PATH.".to_string();
            drop(t);
            self.pump();
            return;
        }

        let _ = std::fs::create_dir_all(&spec.outdir);
        if !spec.temp_dir.is_empty() {
            let _ = std::fs::create_dir_all(&spec.temp_dir);
        }

        let args = build_yt_dlp_args(&spec);
        let mut final_result: Result<String, String> = Err("Unknown error".to_string());

        for attempt in 0..2 {
            let mut child = match spawn_yt_dlp(&self.yt_dlp, &args) {
                Ok(c) => c,
                Err(e) => {
                    final_result = Err(format!("Failed to start yt-dlp: {e}"));
                    break;
                }
            };

            let stdout = child.stdout.take();
            let stderr = child.stderr.take();
            let stderr_buf = Arc::new(Mutex::new(String::new()));
            let stderr_clone = stderr_buf.clone();

            if let Some(err_stream) = stderr {
                tokio::spawn(async move {
                    let mut reader = BufReader::new(err_stream).lines();
                    while let Ok(Some(line)) = reader.next_line().await {
                        let mut buf = stderr_clone.lock().unwrap();
                        if buf.len() < 4096 {
                            buf.push_str(&line);
                            buf.push('\n');
                        }
                    }
                });
            }

            let mut printed_file = String::new();
            if let Some(out_stream) = stdout {
                let mut reader = BufReader::new(out_stream).lines();
                loop {
                    if cancel_flag.load(Ordering::SeqCst) || pause_flag.load(Ordering::SeqCst) {
                        let _ = child.kill().await;
                        break;
                    }
                    match tokio::time::timeout(Duration::from_millis(250), reader.next_line()).await
                    {
                        Ok(Ok(Some(line))) => {
                            if let Some(rest) = line.strip_prefix("TG_PROG:") {
                                let parts: Vec<&str> = rest.split('|').collect();
                                if parts.len() >= 5 {
                                    let dl = parts[0].trim().parse::<u64>().unwrap_or(0);
                                    let tot = parts[1]
                                        .trim()
                                        .parse::<u64>()
                                        .or_else(|_| parts[2].trim().parse::<u64>())
                                        .unwrap_or(0);
                                    let spd = parts[3].trim().parse::<f64>().unwrap_or(0.0);
                                    let eta = parts[4].trim().parse::<f64>().unwrap_or(0.0);
                                    let mut t = task.lock().unwrap();
                                    t.downloaded = dl;
                                    if tot > 0 {
                                        t.total = tot;
                                    }
                                    t.speed = spd;
                                    t.eta = eta;
                                    t.state = DownloadState::Downloading;
                                    t.stage = "Downloading...".to_string();
                                }
                            } else if let Some(path) = line.strip_prefix("TG_FILE:") {
                                printed_file = path.trim().to_string();
                            } else if line.contains("[Merger]") || line.contains("[ExtractAudio]") {
                                let mut t = task.lock().unwrap();
                                t.state = DownloadState::Processing;
                                t.stage = if line.contains("[Merger]") {
                                    "Merging video and audio...".to_string()
                                } else {
                                    "Converting audio...".to_string()
                                };
                            }
                        }
                        Ok(Ok(None)) => break,
                        Ok(Err(_)) => break,
                        Err(_) => continue,
                    }
                }
            }

            if cancel_flag.load(Ordering::SeqCst) {
                let _ = child.wait().await;
                cleanup_partial_files(&spec);
                let mut t = task.lock().unwrap();
                t.speed = 0.0;
                t.eta = 0.0;
                t.state = DownloadState::Cancelled;
                t.stage = "Cancelled".to_string();
                drop(t);
                self.pump();
                return;
            }

            if pause_flag.load(Ordering::SeqCst) {
                let _ = child.wait().await;
                let mut t = task.lock().unwrap();
                t.speed = 0.0;
                t.eta = 0.0;
                t.state = DownloadState::Paused;
                t.stage = "Paused".to_string();
                drop(t);
                self.pump();
                return;
            }

            let status = child.wait().await;
            if status.map(|s| s.success()).unwrap_or(false) {
                let resolved = if !printed_file.is_empty() && Path::new(&printed_file).is_file() {
                    Some(printed_file)
                } else {
                    resolve_output_file(&spec)
                };
                match resolved {
                    Some(path) => {
                        final_result = Ok(path);
                        break;
                    }
                    None => {
                        final_result = Err(
                            "The download finished, but no output file was found. Check the download folder."
                                .to_string(),
                        );
                        break;
                    }
                }
            } else {
                let err_text = stderr_buf.lock().unwrap().clone();
                if attempt == 0 && is_transient_error(&err_text) {
                    {
                        let mut t = task.lock().unwrap();
                        t.stage = "Network error. Retrying...".to_string();
                    }
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    continue;
                }
                final_result = Err(friendly_error(&err_text));
                break;
            }
        }

        match final_result {
            Ok(path) => {
                let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                {
                    let mut t = task.lock().unwrap();
                    t.filepath = path.clone();
                    t.filesize = size;
                    if size > 0 {
                        t.total = size;
                        t.downloaded = size;
                    }
                    t.speed = 0.0;
                    t.eta = 0.0;
                    t.state = DownloadState::Completed;
                    t.stage = "Completed".to_string();
                }

                let quality = if spec.mode == "audio" {
                    if spec.audio_kbps == 0 {
                        "best".to_string()
                    } else {
                        spec.audio_kbps.to_string()
                    }
                } else if spec.height == 0 {
                    "best".to_string()
                } else {
                    spec.height.to_string()
                };

                let _ = self.storage.add_history(&HistoryEntry {
                    id: 0,
                    platform: spec.platform.clone(),
                    video_id: spec.video_id.clone(),
                    url: spec.url.clone(),
                    title: spec.title.clone(),
                    channel: spec.channel.clone(),
                    mode: spec.mode.clone(),
                    quality,
                    container: spec.container.clone(),
                    filepath: path.clone(),
                    filesize: size,
                    thumbnail: spec.thumbnail.clone(),
                    duration: spec.duration,
                    created_at: String::new(),
                });

                let open_key = if spec.platform == "instagram" {
                    "ig_open_folder_on_finish"
                } else {
                    "open_folder_on_finish"
                };
                if self.storage.get_bool(open_key, false) {
                    if let Some(parent) = Path::new(&path).parent() {
                        let _ = open::that(parent);
                    }
                }
            }
            Err(msg) => {
                let mut t = task.lock().unwrap();
                t.error = msg;
                t.speed = 0.0;
                t.eta = 0.0;
                t.state = DownloadState::Failed;
                t.stage = "Failed".to_string();
            }
        }

        self.pump();
    }

    pub fn shutdown(&self) {
        let snapshot = self.tasks_snapshot();
        for task in snapshot {
            let t = task.lock().unwrap();
            if t.state.is_active() {
                t.cancel_flag.store(true, Ordering::SeqCst);
                cleanup_partial_files(&t.spec);
            }
        }
    }
}
