use std::collections::{BTreeMap, HashSet};

use serde_json::Value;

use super::errors::{friendly_error, AppError};
use super::ffmpeg_tools::find_yt_dlp;
use super::formats::{format_duration, VIDEO_HEIGHTS};
use super::process_manager::run_yt_dlp_json;
use super::url_utils::normalize_url;

#[derive(Debug, Clone)]
pub struct VideoInfo {
    pub url: String,
    pub video_id: String,
    pub title: String,
    pub channel: String,
    pub duration: u64,
    pub thumbnail: String,
    pub view_count: u64,
    pub heights: Vec<u32>,
    pub height_sizes: BTreeMap<u32, u64>,
    pub audio_source: String,
    pub audio_size: u64,
    pub audio_options: Vec<String>,
}

impl VideoInfo {
    pub fn duration_text(&self) -> String {
        format_duration(self.duration)
    }

    pub fn size_for_height(&self, height: u32) -> u64 {
        if height == 0 {
            return self.height_sizes.values().copied().max().unwrap_or(0);
        }
        if let Some(&sz) = self.height_sizes.get(&height) {
            return sz;
        }
        self.heights
            .iter()
            .filter(|&&h| h <= height)
            .max()
            .and_then(|h| self.height_sizes.get(h).copied())
            .unwrap_or(0)
    }

    pub fn audio_size_for(&self, kbps: u32) -> u64 {
        if kbps == 0 {
            return self.audio_size;
        }
        if self.duration > 0 {
            (kbps as u64 * 1000 / 8) * self.duration
        } else {
            0
        }
    }
}

fn approx_size(fmt: &Value, duration: u64) -> u64 {
    if let Some(fs) = fmt.get("filesize").and_then(|v| v.as_u64()) {
        return fs;
    }
    if let Some(fs) = fmt.get("filesize_approx").and_then(|v| v.as_u64()) {
        return fs;
    }
    if let Some(tbr) = fmt.get("tbr").and_then(|v| v.as_f64()) {
        if tbr > 0.0 && duration > 0 {
            return (tbr * 1000.0 / 8.0 * duration as f64) as u64;
        }
    }
    0
}

pub async fn extract_video_info(url: &str) -> Result<VideoInfo, AppError> {
    let normalized = normalize_url(url)?;
    let yt_dlp = find_yt_dlp().ok_or_else(|| {
        AppError::Download(
            "yt-dlp executable was not found. Place yt-dlp.exe in the 'bin' folder or add it to PATH."
                .to_string(),
        )
    })?;

    let args = vec![
        "--dump-single-json".to_string(),
        "--no-playlist".to_string(),
        "--no-warnings".to_string(),
        "--quiet".to_string(),
        "--socket-timeout".to_string(),
        "20".to_string(),
        "--extractor-retries".to_string(),
        "2".to_string(),
        normalized.clone(),
    ];

    let raw_json = run_yt_dlp_json(&yt_dlp, &args)
        .await
        .map_err(|e| AppError::Download(friendly_error(&e)))?;

    let info: Value = serde_json::from_str(&raw_json)
        .map_err(|e| AppError::Download(format!("Failed to parse video metadata: {e}")))?;

    if info.get("_type").and_then(|v| v.as_str()) == Some("playlist") {
        return Err(AppError::Download(
            "Playlist links are not supported. Use a single video URL.".to_string(),
        ));
    }
    if info.get("is_live").and_then(|v| v.as_bool()) == Some(true) {
        return Err(AppError::Download(
            "Live streams are not supported. Wait until the stream ends.".to_string(),
        ));
    }

    let formats = info
        .get("formats")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let duration = info.get("duration").and_then(|v| v.as_u64()).unwrap_or(0);

    let video_formats: Vec<&Value> = formats
        .iter()
        .filter(|f| {
            let vcodec = f.get("vcodec").and_then(|v| v.as_str()).unwrap_or("none");
            let height = f.get("height").and_then(|v| v.as_u64()).unwrap_or(0);
            vcodec != "none" && (144..=4320).contains(&height)
        })
        .collect();

    let mut height_set: HashSet<u32> = HashSet::new();
    for f in &video_formats {
        if let Some(h) = f.get("height").and_then(|v| v.as_u64()) {
            height_set.insert(h as u32);
        }
    }
    if height_set.is_empty() {
        return Err(AppError::Download(
            "This video has no downloadable video stream.".to_string(),
        ));
    }

    let mut heights: Vec<u32> = height_set.into_iter().collect();
    heights.sort_by(|a, b| b.cmp(a));

    let audio_only: Vec<&Value> = formats
        .iter()
        .filter(|f| {
            let acodec = f.get("acodec").and_then(|v| v.as_str()).unwrap_or("none");
            let vcodec = f.get("vcodec").and_then(|v| v.as_str()).unwrap_or("none");
            acodec != "none" && vcodec == "none"
        })
        .collect();

    let best_audio = audio_only.iter().max_by_key(|f| {
        let abr = f.get("abr").and_then(|v| v.as_f64()).unwrap_or(0.0) as u64;
        (abr, approx_size(f, duration))
    });

    let audio_size = best_audio.map(|f| approx_size(f, duration)).unwrap_or(0);
    let audio_source = best_audio
        .map(|f| {
            let ext = f
                .get("ext")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_uppercase();
            match f.get("abr").and_then(|v| v.as_f64()) {
                Some(abr) if abr > 0.0 => format!("{ext} · {} kbps", abr.round() as u32),
                _ => ext,
            }
        })
        .unwrap_or_default();

    let mut audio_sorted = audio_only.clone();
    audio_sorted.sort_by(|a, b| {
        let abr_a = a.get("abr").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let abr_b = b.get("abr").and_then(|v| v.as_f64()).unwrap_or(0.0);
        abr_b
            .partial_cmp(&abr_a)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut audio_options = Vec::new();
    let mut seen_audio = HashSet::new();
    for fmt in audio_sorted {
        let ext = fmt
            .get("ext")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_uppercase();
        let abr = fmt
            .get("abr")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0)
            .round() as u32;
        let label = format!("{ext} · {abr} kbps");
        if seen_audio.insert(label.clone()) {
            audio_options.push(label);
        }
    }

    let mut height_sizes = BTreeMap::new();
    for &h in &heights {
        let separate_max = video_formats
            .iter()
            .filter(|f| {
                f.get("height").and_then(|v| v.as_u64()) == Some(h as u64)
                    && f.get("acodec").and_then(|v| v.as_str()).unwrap_or("none") == "none"
            })
            .map(|f| approx_size(f, duration))
            .max()
            .unwrap_or(0);

        if separate_max > 0 && audio_size > 0 {
            height_sizes.insert(h, separate_max + audio_size);
        } else {
            let muxed_max = video_formats
                .iter()
                .filter(|f| {
                    f.get("height").and_then(|v| v.as_u64()) == Some(h as u64)
                        && f.get("acodec").and_then(|v| v.as_str()).unwrap_or("none") != "none"
                })
                .map(|f| approx_size(f, duration))
                .max()
                .unwrap_or(0);
            height_sizes.insert(h, muxed_max);
        }
    }

    let mut ordered_heights: Vec<u32> = VIDEO_HEIGHTS
        .iter()
        .copied()
        .filter(|h| heights.contains(h))
        .collect();
    for h in heights {
        if !ordered_heights.contains(&h) {
            ordered_heights.push(h);
        }
    }
    ordered_heights.sort_by(|a, b| b.cmp(a));

    let thumbnail = info
        .get("thumbnails")
        .and_then(|v| v.as_array())
        .and_then(|arr| {
            arr.iter()
                .filter(|t| t.get("url").and_then(|u| u.as_str()).is_some())
                .max_by_key(|t| {
                    let w = t.get("width").and_then(|v| v.as_u64()).unwrap_or(0);
                    let h = t.get("height").and_then(|v| v.as_u64()).unwrap_or(0);
                    w * h
                })
                .and_then(|t| t.get("url").and_then(|u| u.as_str()))
        })
        .or_else(|| info.get("thumbnail").and_then(|v| v.as_str()))
        .unwrap_or("")
        .to_string();

    Ok(VideoInfo {
        url: normalized,
        video_id: info
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        title: info
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Untitled video")
            .to_string(),
        channel: info
            .get("channel")
            .or_else(|| info.get("uploader"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        duration,
        thumbnail,
        view_count: info.get("view_count").and_then(|v| v.as_u64()).unwrap_or(0),
        heights: ordered_heights,
        height_sizes,
        audio_source,
        audio_size,
        audio_options,
    })
}
