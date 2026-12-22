use serde_json::Value;

use super::errors::{friendly_error, AppError};
use super::ffmpeg_tools::find_yt_dlp;
use super::formats::format_duration;
use super::instagram_url::{
    detect_instagram_type, extract_instagram_shortcode, normalize_instagram_url,
};
use super::process_manager::run_yt_dlp_json;

#[derive(Debug, Clone)]
pub struct InstagramItem {
    pub index: usize,
    pub video_id: String,
    pub title: String,
    pub url: String,
    pub duration: u64,
    pub thumbnail: String,
    pub filesize_approx: u64,
}

#[derive(Debug, Clone)]
pub struct InstagramMediaInfo {
    pub url: String,
    pub shortcode: String,
    pub content_type: String,
    pub title: String,
    pub uploader: String,
    pub duration: u64,
    pub thumbnail: String,
    pub description: String,
    pub items: Vec<InstagramItem>,
}

impl InstagramMediaInfo {
    pub fn duration_text(&self) -> String {
        format_duration(self.duration)
    }

    pub fn is_carousel(&self) -> bool {
        self.items.len() > 1
    }
}

fn is_video_entry(entry: &Value) -> bool {
    let vcodec = entry.get("vcodec").and_then(|v| v.as_str()).unwrap_or("");
    if !vcodec.is_empty() && vcodec != "none" {
        return true;
    }
    let ext = entry
        .get("ext")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_lowercase();
    if matches!(ext.as_str(), "mp4" | "mov" | "webm" | "m4v") {
        return true;
    }
    entry
        .get("formats")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .any(|f| f.get("vcodec").and_then(|v| v.as_str()).unwrap_or("none") != "none")
        })
        .unwrap_or(false)
}

fn approx_entry_size(entry: &Value) -> u64 {
    if let Some(fs) = entry.get("filesize").and_then(|v| v.as_u64()) {
        return fs;
    }
    if let Some(fs) = entry.get("filesize_approx").and_then(|v| v.as_u64()) {
        return fs;
    }
    if let Some(arr) = entry.get("formats").and_then(|v| v.as_array()) {
        for fmt in arr.iter().rev() {
            if let Some(fs) = fmt.get("filesize").and_then(|v| v.as_u64()) {
                return fs;
            }
            if let Some(fs) = fmt.get("filesize_approx").and_then(|v| v.as_u64()) {
                return fs;
            }
        }
    }
    0
}

pub async fn extract_instagram_info(url: &str) -> Result<InstagramMediaInfo, AppError> {
    let normalized = normalize_instagram_url(url)?;
    let shortcode = extract_instagram_shortcode(&normalized).unwrap_or_default();
    let mut content_type = detect_instagram_type(&normalized).to_string();

    let yt_dlp = find_yt_dlp().ok_or_else(|| {
        AppError::Download(
            "yt-dlp executable was not found. Place yt-dlp.exe in the 'bin' folder or add it to PATH."
                .to_string(),
        )
    })?;

    let args = vec![
        "--dump-single-json".to_string(),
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
        .map_err(|e| AppError::Download(format!("Failed to parse Instagram metadata: {e}")))?;

    let uploader = info
        .get("uploader")
        .or_else(|| info.get("channel"))
        .or_else(|| info.get("uploader_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("Instagram")
        .to_string();

    let description = info
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    let base_title = info
        .get("title")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .or_else(|| description.lines().next().map(|s| s.to_string()))
        .unwrap_or_else(|| format!("Instagram {content_type} {shortcode}"));

    let base_thumb = info
        .get("thumbnail")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut items = Vec::new();
    if let Some(entries) = info.get("entries").and_then(|v| v.as_array()) {
        for (idx, entry) in entries.iter().enumerate() {
            if entry.is_null() || !is_video_entry(entry) {
                continue;
            }
            let item_num = idx + 1;
            let item_id = entry
                .get("id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("{shortcode}_{item_num}"));
            let item_title = entry
                .get("title")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("{base_title} (Part {item_num})"));
            let item_url = entry
                .get("webpage_url")
                .and_then(|v| v.as_str())
                .unwrap_or(&normalized)
                .to_string();

            items.push(InstagramItem {
                index: item_num,
                video_id: item_id,
                title: item_title,
                url: item_url,
                duration: entry.get("duration").and_then(|v| v.as_u64()).unwrap_or(0),
                thumbnail: entry
                    .get("thumbnail")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&base_thumb)
                    .to_string(),
                filesize_approx: approx_entry_size(entry),
            });
        }
        if items.is_empty() {
            return Err(AppError::Download(
                "This Instagram carousel does not contain any downloadable video.".to_string(),
            ));
        }
        if items.len() > 1 {
            content_type = "carousel".to_string();
        }
    } else {
        if !is_video_entry(&info) {
            return Err(AppError::Download(
                "This Instagram post does not contain a video.".to_string(),
            ));
        }
        items.push(InstagramItem {
            index: 1,
            video_id: info
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or(&shortcode)
                .to_string(),
            title: base_title.clone(),
            url: normalized.clone(),
            duration: info.get("duration").and_then(|v| v.as_u64()).unwrap_or(0),
            thumbnail: base_thumb.clone(),
            filesize_approx: approx_entry_size(&info),
        });
    }

    let total_duration = if items.len() == 1 {
        items[0].duration
    } else {
        items.iter().map(|i| i.duration).sum()
    };
    let thumb = if !base_thumb.is_empty() {
        base_thumb
    } else {
        items[0].thumbnail.clone()
    };

    Ok(InstagramMediaInfo {
        url: normalized,
        shortcode,
        content_type,
        title: base_title,
        uploader,
        duration: total_duration,
        thumbnail: thumb,
        description,
        items,
    })
}
