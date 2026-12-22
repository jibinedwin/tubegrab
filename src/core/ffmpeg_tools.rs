use std::path::PathBuf;

use super::config;

fn which_exe(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(windows)]
        {
            let exe = dir.join(format!("{name}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

pub fn find_ffmpeg() -> Option<String> {
    let bin_dir = config::bundled_bin_dir();
    let mut candidates = vec![bin_dir.join("ffmpeg.exe"), bin_dir.join("ffmpeg")];
    if let Some(w) = which_exe("ffmpeg") {
        candidates.push(w);
    }
    candidates.push(
        config::home_dir()
            .join("ffmpeg")
            .join("bin")
            .join("ffmpeg.exe"),
    );
    candidates.push(PathBuf::from(r"C:\ffmpeg\bin\ffmpeg.exe"));

    candidates
        .into_iter()
        .find(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned())
}

pub fn find_yt_dlp() -> Option<String> {
    let bin_dir = config::bundled_bin_dir();
    let mut candidates = vec![bin_dir.join("yt-dlp.exe"), bin_dir.join("yt-dlp")];
    if let Some(w) = which_exe("yt-dlp") {
        candidates.push(w);
    }
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned())
}

pub fn ffmpeg_status() -> (bool, String) {
    match find_ffmpeg() {
        Some(path) => (true, path),
        None => (
            false,
            "FFmpeg was not found. Put ffmpeg.exe in the app 'bin' folder or add it to PATH."
                .to_string(),
        ),
    }
}
