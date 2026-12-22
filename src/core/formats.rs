pub const VIDEO_HEIGHTS: &[u32] = &[4320, 2160, 1440, 1080, 720, 480, 360, 240, 144];
pub const VIDEO_CONTAINERS: &[&str] = &["mp4", "mkv"];
pub const AUDIO_CONTAINERS: &[&str] = &["mp3", "m4a", "wav", "flac"];
pub const AUDIO_BITRATES: &[u32] = &[320, 256, 192, 128, 64];

pub fn quality_label(height: u32) -> String {
    let tag = match height {
        4320 => Some("8K"),
        2160 => Some("4K"),
        1440 => Some("2K"),
        1080 => Some("Full HD"),
        720 => Some("HD"),
        _ => None,
    };
    match tag {
        Some(t) => format!("{height}p ({t})"),
        None => format!("{height}p"),
    }
}

pub fn audio_quality_label(kbps: u32) -> String {
    if kbps == 0 {
        "Best available (original)".to_string()
    } else {
        format!("{kbps} kbps")
    }
}

pub fn format_size(num_bytes: u64) -> String {
    if num_bytes == 0 {
        return "--".to_string();
    }
    let mut value = num_bytes as f64;
    for unit in ["B", "KB", "MB", "GB", "TB"] {
        if value < 1024.0 || unit == "TB" {
            return if unit == "B" {
                format!("{value:.0} {unit}")
            } else {
                format!("{value:.1} {unit}")
            };
        }
        value /= 1024.0;
    }
    "--".to_string()
}

pub fn format_speed(bytes_per_sec: f64) -> String {
    if bytes_per_sec <= 0.0 {
        return "--".to_string();
    }
    format!("{}/s", format_size(bytes_per_sec as u64))
}

pub fn format_duration(seconds: u64) -> String {
    if seconds == 0 {
        return "--:--".to_string();
    }
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes}:{secs:02}")
    }
}

pub fn format_eta(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    if total == 0 {
        return "--".to_string();
    }
    if total >= 3600 {
        let hours = total / 3600;
        let rem_mins = (total % 3600) / 60;
        format!("{hours}h {rem_mins}m")
    } else if total >= 60 {
        let mins = total / 60;
        let secs = total % 60;
        format!("{mins}m {secs}s")
    } else {
        format!("{total}s")
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .filter(|&c| {
            !matches!(
                c,
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\x00'..='\x1f'
            )
        })
        .collect();
    cleaned
        .trim_matches(|c| c == ' ' || c == '.')
        .chars()
        .take(150)
        .collect()
}
