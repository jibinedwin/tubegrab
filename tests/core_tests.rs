use tubegrab::core::downloader::DownloadSpec;
use tubegrab::core::errors::{friendly_error, is_transient_error};
use tubegrab::core::formats::{
    format_duration, format_eta, format_size, quality_label, sanitize_filename,
};
use tubegrab::core::instagram_url::{
    detect_instagram_type, extract_instagram_shortcode, normalize_instagram_url,
};
use tubegrab::core::queue_manager::DownloadManager;
use tubegrab::core::storage::{HistoryEntry, Storage};
use tubegrab::core::url_utils::{extract_video_id, is_playlist_only, normalize_url};

#[test]
fn test_youtube_url_validation() {
    assert_eq!(
        extract_video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ").as_deref(),
        Some("dQw4w9WgXcQ")
    );
    assert_eq!(
        extract_video_id("youtu.be/dQw4w9WgXcQ").as_deref(),
        Some("dQw4w9WgXcQ")
    );
    assert_eq!(
        extract_video_id("https://youtube.com/shorts/dQw4w9WgXcQ").as_deref(),
        Some("dQw4w9WgXcQ")
    );
    assert!(is_playlist_only(
        "https://www.youtube.com/playlist?list=PL123"
    ));
    assert!(normalize_url("https://www.youtube.com/playlist?list=PL123").is_err());
    assert!(normalize_url("https://example.com/watch?v=dQw4w9WgXcQ").is_err());
    assert_eq!(
        normalize_url("youtu.be/dQw4w9WgXcQ").unwrap(),
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
    );
}

#[test]
fn test_instagram_url_validation() {
    assert_eq!(
        extract_instagram_shortcode("https://www.instagram.com/reel/C12345abc/").as_deref(),
        Some("C12345abc")
    );
    assert_eq!(
        detect_instagram_type("https://www.instagram.com/p/C12345abc/"),
        "post"
    );
    assert_eq!(
        detect_instagram_type("https://www.instagram.com/reels/C12345abc/"),
        "reel"
    );
    assert!(normalize_instagram_url("https://www.instagram.com/stories/user/123/").is_err());
    assert_eq!(
        normalize_instagram_url("instagram.com/reels/C12345abc").unwrap(),
        "https://www.instagram.com/reel/C12345abc/"
    );
}

#[test]
fn test_formats_and_sanitization() {
    assert_eq!(quality_label(1080), "1080p (Full HD)");
    assert_eq!(quality_label(2160), "2160p (4K)");
    assert_eq!(format_size(0), "--");
    assert_eq!(format_size(1536), "1.5 KB");
    assert_eq!(format_duration(65), "1:05");
    assert_eq!(format_eta(3660.0), "1h 1m");
    assert_eq!(sanitize_filename("  bad<>:\"/\\|?*name.  "), "badname");
}

#[test]
fn test_error_classification() {
    assert!(is_transient_error("HTTP Error 429: Too Many Requests"));
    assert!(is_transient_error("Connection reset by peer"));
    assert!(!is_transient_error("Video unavailable"));
    assert!(friendly_error("Private video").contains("private"));
    assert!(friendly_error("Sign in to confirm your age").contains("age-restricted"));
}

fn temp_dir(label: &str) -> std::path::PathBuf {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let seq = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "tg_{label}_{}_{seq}_{nanos}",
        std::process::id()
    ))
}

fn sample_entry(title: &str, platform: &str, created_at: &str) -> HistoryEntry {
    HistoryEntry {
        id: 0,
        platform: platform.to_string(),
        video_id: "dQw4w9WgXcQ".to_string(),
        url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
        title: title.to_string(),
        channel: "Test Channel".to_string(),
        mode: "video".to_string(),
        quality: "1080".to_string(),
        container: "mp4".to_string(),
        filepath: "test.mp4".to_string(),
        filesize: 1024,
        thumbnail: String::new(),
        duration: 60,
        created_at: created_at.to_string(),
    }
}

#[test]
fn test_storage_and_history() {
    let dir = temp_dir("test");
    let dl_dir = dir.join("downloads");
    let tmp_dir = dir.join("tmp");

    let storage = Storage::open(&dir, &dl_dir, &tmp_dir).unwrap();
    assert_eq!(storage.get_str("download_dir"), dl_dir.to_string_lossy());
    assert_eq!(
        storage.get_str("ig_download_dir"),
        dl_dir.join("Instagram").to_string_lossy()
    );
    assert_eq!(storage.get_str("temp_dir"), tmp_dir.to_string_lossy());
    assert!(dl_dir.exists());
    assert!(tmp_dir.exists());

    storage.set_u64("max_concurrent", 4).unwrap();
    assert_eq!(storage.get_u64("max_concurrent", 2), 4);

    let id = storage
        .add_history(&sample_entry("Test Video", "youtube", ""))
        .unwrap();
    assert!(id > 0);
    assert_eq!(storage.history_count().unwrap(), 1);
    assert_eq!(storage.history(None, "Test", "youtube").unwrap().len(), 1);
    assert_eq!(storage.history(None, "Test", "instagram").unwrap().len(), 0);

    storage.delete_history(id).unwrap();
    assert_eq!(storage.history_count().unwrap(), 0);

    assert!(dir.join("settings.json").is_file());
    assert!(dir.join("history.json").is_file());
    assert!(!dir.join("settings.json.tmp").exists());
    assert!(!dir.join("history.json.tmp").exists());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_storage_persists_across_restarts() {
    let dir = temp_dir("persist");
    let dl_dir = dir.join("downloads");
    let tmp_dir = dir.join("tmp");

    let history_id = {
        let storage = Storage::open(&dir, &dl_dir, &tmp_dir).unwrap();
        storage.set_str("theme", "light").unwrap();
        storage.set_u64("max_concurrent", 5).unwrap();
        storage.set_bool("auto_filename", false).unwrap();
        storage.set_str("video_format", "mkv").unwrap();
        storage
            .add_history(&sample_entry("Persisted Video", "instagram", ""))
            .unwrap()
    };

    let storage = Storage::open(&dir, &dl_dir, &tmp_dir).unwrap();
    assert_eq!(storage.get_str("theme"), "light");
    assert_eq!(storage.get_u64("max_concurrent", 2), 5);
    assert!(!storage.get_bool("auto_filename", true));
    assert_eq!(storage.get_str("video_format"), "mkv");

    let entries = storage.history(None, "", "").unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].id, history_id);
    assert_eq!(entries[0].title, "Persisted Video");
    assert_eq!(entries[0].platform, "instagram");
    assert_eq!(entries[0].channel, "Test Channel");
    assert_eq!(entries[0].filesize, 1024);
    assert_eq!(entries[0].duration, 60);
    assert!(!entries[0].created_at.is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_history_filter_sort_limit_delete_and_clear() {
    let dir = temp_dir("history");
    let storage = Storage::open(&dir, &dir.join("dl"), &dir.join("tmp")).unwrap();

    let old_id = storage
        .add_history(&sample_entry("Old Video", "youtube", "2024-05-01T10:00:00"))
        .unwrap();
    let new_id = storage
        .add_history(&sample_entry(
            "New Video",
            "instagram",
            "2026-01-02T08:00:00",
        ))
        .unwrap();
    let mid_id = storage
        .add_history(&sample_entry("Mid Video", "youtube", "2025-03-03T09:00:00"))
        .unwrap();

    let titles: Vec<String> = storage
        .history(None, "", "")
        .unwrap()
        .into_iter()
        .map(|entry| entry.title)
        .collect();
    assert_eq!(titles, ["New Video", "Mid Video", "Old Video"]);

    let limited = storage.history(Some(2), "", "").unwrap();
    assert_eq!(limited.len(), 2);
    assert_eq!(limited[0].id, new_id);

    assert_eq!(storage.history(None, "", "youtube").unwrap().len(), 2);
    assert_eq!(storage.history(None, "", "instagram").unwrap().len(), 1);

    let found = storage.history(None, "mid", "").unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, mid_id);
    assert_eq!(storage.history(None, "test channel", "").unwrap().len(), 3);
    assert_eq!(storage.history(None, "nothing", "").unwrap().len(), 0);

    storage.delete_history(mid_id).unwrap();
    assert_eq!(storage.history_count().unwrap(), 2);
    assert!(storage
        .history(None, "", "")
        .unwrap()
        .iter()
        .all(|entry| entry.id != mid_id));

    storage.clear_history().unwrap();
    assert_eq!(storage.history_count().unwrap(), 0);
    assert!(storage.history(None, "", "").unwrap().is_empty());

    let next_id = storage
        .add_history(&sample_entry("After Clear", "youtube", ""))
        .unwrap();
    assert!(next_id > old_id.max(new_id));

    drop(storage);
    let reopened = Storage::open(&dir, &dir.join("dl"), &dir.join("tmp")).unwrap();
    assert_eq!(reopened.history_count().unwrap(), 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_storage_handles_missing_and_malformed_files() {
    // Missing folder and files: startup works and defaults are written.
    let dir = temp_dir("missing");
    let storage = Storage::open(&dir, &dir.join("dl"), &dir.join("tmp")).unwrap();
    assert_eq!(storage.get_str("video_format"), "mp4");
    assert_eq!(storage.get_str("theme"), "dark");
    assert_eq!(storage.get_u64("max_concurrent", 9), 2);
    assert!(storage.get_bool("auto_filename", false));
    assert!(!storage.get_bool("open_folder_on_finish", true));
    assert_eq!(storage.history_count().unwrap(), 0);
    assert!(dir.join("settings.json").is_file());
    drop(storage);
    let _ = std::fs::remove_dir_all(&dir);

    // Malformed JSON: the bad file is kept and the app starts fresh.
    let dir = temp_dir("malformed");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("settings.json"), "{ this is not json").unwrap();
    std::fs::write(
        dir.join("history.json"),
        "{\"entries\": [{\"id\": \"bad\"}]}",
    )
    .unwrap();

    let storage = Storage::open(&dir, &dir.join("dl"), &dir.join("tmp")).unwrap();
    assert_eq!(storage.get_str("video_format"), "mp4");
    assert_eq!(storage.history_count().unwrap(), 0);
    assert!(dir.join("settings.json.corrupt").is_file());
    assert!(dir.join("history.json.corrupt").is_file());

    storage.set_str("theme", "light").unwrap();
    storage
        .add_history(&sample_entry("Fresh Video", "youtube", ""))
        .unwrap();
    let raw_settings = std::fs::read_to_string(dir.join("settings.json")).unwrap();
    assert!(raw_settings.contains("light"));
    let raw_history = std::fs::read_to_string(dir.join("history.json")).unwrap();
    assert!(raw_history.contains("Fresh Video"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_storage_restore_defaults() {
    let dir = temp_dir("defaults");
    let dl_dir = dir.join("dl");
    let tmp_dir = dir.join("tmp");
    let storage = Storage::open(&dir, &dl_dir, &tmp_dir).unwrap();

    storage.set_str("video_format", "mkv").unwrap();
    storage.set_u64("max_concurrent", 4).unwrap();
    storage.set_bool("auto_filename", false).unwrap();
    storage.set_str("download_dir", "custom").unwrap();

    storage.restore_defaults().unwrap();
    assert_eq!(storage.get_str("video_format"), "mp4");
    assert_eq!(storage.get_u64("max_concurrent", 2), 2);
    assert!(storage.get_bool("auto_filename", true));
    assert_eq!(storage.get_str("download_dir"), dl_dir.to_string_lossy());
    assert_eq!(storage.get_str("temp_dir"), tmp_dir.to_string_lossy());

    drop(storage);
    let reopened = Storage::open(&dir, &dl_dir, &tmp_dir).unwrap();
    assert_eq!(reopened.get_str("download_dir"), dl_dir.to_string_lossy());
    assert_eq!(reopened.get_str("video_format"), "mp4");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_queue_dedup_and_state_transitions() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let dir = temp_dir("qtest");
    let storage = Storage::open(&dir, &dir.join("dl"), &dir.join("tmp")).unwrap();
    let mgr = DownloadManager::new(storage, rt.handle().clone());

    let spec = DownloadSpec {
        url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string(),
        video_id: "dQw4w9WgXcQ".to_string(),
        title: "Test".to_string(),
        channel: String::new(),
        thumbnail: String::new(),
        duration: 10,
        mode: "video".to_string(),
        height: 1080,
        container: "mp4".to_string(),
        audio_kbps: 0,
        outdir: dir.join("dl").to_string_lossy().into_owned(),
        temp_dir: dir.join("tmp").to_string_lossy().into_owned(),
        custom_name: String::new(),
        ffmpeg: String::new(),
        auto_name: true,
        platform: "youtube".to_string(),
        playlist_item: 0,
    };

    let (t1, created1) = mgr.add_task(spec.clone());
    let (_t2, created2) = mgr.add_task(spec);
    assert!(created1);
    assert!(!created2);

    mgr.cancel(&t1);
    let _ = std::fs::remove_dir_all(&dir);
}
