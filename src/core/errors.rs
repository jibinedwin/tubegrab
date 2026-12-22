use std::fmt;

#[derive(Debug)]
pub enum AppError {
    InvalidUrl(String),
    Download(String),
    Storage(String),
    Io(std::io::Error),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUrl(msg) | Self::Download(msg) => f.write_str(msg),
            Self::Storage(msg) => write!(f, "Storage error: {msg}"),
            Self::Io(err) => write!(f, "IO error: {err}"),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

pub fn is_transient_error(text: &str) -> bool {
    let lower = text.to_lowercase();
    const MARKERS: &[&str] = &[
        "http error 403",
        "http error 429",
        "http error 500",
        "http error 502",
        "http error 503",
        "http error 504",
        "timed out",
        "connection reset",
        "connection aborted",
        "remote end closed",
        "urlopen error",
        "temporary failure",
        "incomplete read",
    ];
    MARKERS.iter().any(|m| lower.contains(m))
}

pub fn friendly_error(raw: &str) -> String {
    let text = raw.trim();
    if text.is_empty() {
        return "The operation failed. Try again.".to_string();
    }
    let lowered = text.to_lowercase();

    if lowered.contains("timed out") {
        return "The network timed out. Check your connection and try again.".to_string();
    }
    if lowered.contains("ssl") || lowered.contains("certificate") {
        return "Secure connection failed. Check the system date and network.".to_string();
    }
    if lowered.contains("urlopen error")
        || lowered.contains("connection")
        || lowered.contains("network is unreachable")
    {
        return "Network error. Check your internet connection and try again.".to_string();
    }
    if lowered.contains("unsupported url") || lowered.contains("is not a valid url") {
        return "This link is not a supported video URL.".to_string();
    }
    if lowered.contains("login required")
        || lowered.contains("cookies")
        || lowered.contains("logged-in")
        || lowered.contains("private account")
    {
        return "This content is private or requires login, which is not supported.".to_string();
    }
    if lowered.contains("private video") {
        return "This video is private and cannot be downloaded.".to_string();
    }
    if lowered.contains("sign in to confirm your age")
        || lowered.contains("age-restricted")
        || lowered.contains("age restricted")
    {
        return "This video is age-restricted. Sign-in data is not supported, so it cannot be downloaded.".to_string();
    }
    if lowered.contains("members-only") || lowered.contains("join this channel") {
        return "This video is for channel members only and cannot be downloaded.".to_string();
    }
    if lowered.contains("video is unavailable")
        || lowered.contains("video unavailable")
        || lowered.contains("not available")
        || lowered.contains("removed by the uploader")
        || lowered.contains("unavailable")
    {
        return "This video is unavailable. It may be removed, private, or blocked in your region."
            .to_string();
    }
    if lowered.contains("requested format is not available")
        || lowered.contains("no video formats found")
    {
        return "The selected quality is not available for this video. Choose another quality."
            .to_string();
    }
    if lowered.contains("ffmpeg")
        && (lowered.contains("not installed") || lowered.contains("not found"))
    {
        return "FFmpeg was not found. Install FFmpeg or place it in the app 'bin' folder, then restart.".to_string();
    }
    if lowered.contains("403") || lowered.contains("forbidden") {
        return "The server denied the request (HTTP 403). Update yt-dlp and try again later."
            .to_string();
    }
    if lowered.contains("429")
        || lowered.contains("too many requests")
        || lowered.contains("rate-limit")
        || lowered.contains("wait a few minutes")
    {
        return "The platform rate-limited the request. Wait a few minutes and try again."
            .to_string();
    }
    if lowered.contains("disk") && lowered.contains("space") {
        return "Not enough disk space in the download folder.".to_string();
    }
    if lowered.contains("permission denied") || lowered.contains("access is denied") {
        return "Access denied. Pick a different download folder in Settings.".to_string();
    }
    if lowered.contains("is a playlist") {
        return "Playlist links are not supported. Use a single video URL.".to_string();
    }
    if lowered.contains("live event") || lowered.contains("is live") {
        return "Live streams are not supported.".to_string();
    }

    let first_line = text.lines().next().unwrap_or(text).trim();
    let stripped = first_line
        .strip_prefix("ERROR:")
        .or_else(|| first_line.strip_prefix("error:"))
        .unwrap_or(first_line)
        .trim();

    if stripped.is_empty() {
        "The operation failed. Try again.".to_string()
    } else {
        stripped.chars().take(300).collect()
    }
}
