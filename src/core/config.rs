use std::path::PathBuf;

pub const APP_NAME: &str = "TubeGrab";
pub const APP_TITLE: &str = "TubeGrab - YouTube & Instagram Video Downloader";
pub const APP_VERSION: &str = "1.0.0";

pub fn home_dir() -> PathBuf {
    #[cfg(windows)]
    if let Some(home) = std::env::var_os("USERPROFILE") {
        return PathBuf::from(home);
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn app_data_dir() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join("AppData").join("Roaming"));
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"));

    let path = base.join(APP_NAME);
    let _ = std::fs::create_dir_all(&path);
    path
}

pub fn default_download_dir() -> PathBuf {
    home_dir().join("Downloads").join(APP_NAME)
}

pub fn default_temp_dir() -> PathBuf {
    std::env::temp_dir().join(format!("{APP_NAME}_tmp"))
}

pub fn bundled_bin_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("bin")))
        .unwrap_or_else(|| PathBuf::from("bin"))
}

pub fn storage_dir() -> PathBuf {
    app_data_dir()
}
