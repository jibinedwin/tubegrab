# TubeGrab

A lightweight native Windows desktop downloader for YouTube and Instagram, written in Rust with `egui`/`eframe`. It uses external `yt-dlp` and FFmpeg binaries to fetch and convert media, and stores settings and history as plain JSON files — no accounts, no telemetry, no trackers.

The release executable is about **3.6 MB**.

## Features

- **YouTube**
  - Video downloads in 144p, 240p, 360p, 480p, 720p, 1080p, 1440p, 2160p, and 4320p when the video offers them.
  - Video containers: MP4 and MKV.
  - Audio-only downloads: MP3, M4A, WAV, and FLAC.
  - Audio bitrates: 64, 128, 192, 256, 320 kbps, or best/original audio.
  - Automatic detection of available heights, audio streams, and estimated file sizes.
  - Preview with thumbnail, title, channel, duration, views, and audio source quality.
- **Instagram**
  - Public Reels, video posts, and TV links.
  - Multi-video carousel support with per-item selection.
  - MP4 output with a configurable Instagram download folder.
- **Downloads**
  - Queue with configurable concurrency (1–5 simultaneous downloads, default 2).
  - Live percentage, speed, ETA, and downloaded size.
  - Pause, resume, cancel, retry, pause all, resume all, and clear finished.
  - Duplicate prevention for active tasks.
  - One automatic retry on transient network errors.
- **History**
  - Search by title or channel, filter by platform.
  - Open file, open folder, delete one entry, or clear all.
- **Interface**
  - Dark and light themes.
  - Sidebar navigation: YouTube, Instagram, Downloads, History, Settings, About.
  - Responsive, centred content column with card layout.
- **Settings**
  - Download, Instagram, and temporary folders.
  - Default video/audio format and quality.
  - Automatic file naming and open-folder-on-finish.
  - System status for FFmpeg and yt-dlp.

## Requirements

- Windows 10 or Windows 11
- [Rust](https://rustup.rs/) (recent stable toolchain) — only needed to build from source
- `yt-dlp` and FFmpeg (see below)
- An internet connection

The app runs on 8 GB RAM and does not need a dedicated GPU.

## FFmpeg and yt-dlp setup

TubeGrab does not bundle these tools itself. Place them in one of these locations:

1. **Recommended — bundled `bin` folder next to the app**
   ```
   TubeGrab\
     tubegrab.exe
     bin\
       ffmpeg.exe
       yt-dlp.exe
   ```
2. On your `PATH`.
3. FFmpeg is also checked in:
   - `%USERPROFILE%\ffmpeg\bin\ffmpeg.exe`
   - `C:\ffmpeg\bin\ffmpeg.exe`

The Settings and About pages show which binaries were found.

## Build and run

```powershell
# Run in debug mode
cargo run

# Build optimized release executable
cargo build --release

# Run tests
cargo test
```

The release executable is written to `target\release\tubegrab.exe`.

An offline/self-contained folder can be assembled as:

```
dist\TubeGrab\
  tubegrab.exe
  bin\ffmpeg.exe
  bin\yt-dlp.exe
```

## Usage

### YouTube

1. Open the **YouTube** section.
2. Paste a video link (`watch`, `youtu.be`, `shorts`, `embed`, `live`, or `v` links are accepted) and press **Analyze** or Enter.
3. Review the preview: title, channel, duration, views, thumbnail, and available sizes.
4. Choose **Video** or **Audio only**.
5. Pick quality/bitrate and format. Estimated size updates with your choice.
6. Optionally enter a custom file name.
7. Press **Download**. The app switches to the Downloads page.

### Instagram

1. Open the **Instagram** section.
2. Paste a public post, Reel, or TV link and press **Analyze**.
3. For carousels, select the video items to download.
4. Choose an output folder and optional file name.
5. Press **Download** / **Download Selected**.

### Quality and format notes

- Video downloads select the best video stream for the chosen height plus the best audio stream, then merge them with FFmpeg.
- If no MP4 stream exists at the chosen height, the best available stream is used. FFmpeg may produce an MKV instead because that container supports the codecs.
- Audio downloads use the best audio stream by default. MP3, WAV, and FLAC are converted with FFmpeg. M4A keeps the original AAC audio when possible.
- Automatic names include the quality, e.g. `Title [video_id] 1080p.mp4` or `Title [video_id] 320kbps.mp3`.
- With automatic naming turned off, files are named `<video_id> <quality>.<ext>`. A custom name always wins.

### Downloads page

- Progress, speed, ETA, and size update while a download runs.
- **Pause** stops the transfer and keeps partial files; **Resume** continues from the saved part.
- **Cancel** stops the task and removes incomplete temporary files.
- Failed downloads show a readable reason and offer **Retry**.
- The same video, mode, quality, and format cannot be queued twice while the task is active.

## Storage

Data is stored in `%APPDATA%\TubeGrab\`:

- `settings.json` — preferences (folders, defaults, concurrency, theme, naming).
- `history.json` — completed downloads with file path, quality, size, and timestamp.

Writes are atomic (temporary file + rename). If a JSON file is malformed, it is moved to `<file>.corrupt` and the app starts fresh for that file.

Default folders:

- Downloads: `%USERPROFILE%\Downloads\TubeGrab`
- Instagram: `%USERPROFILE%\Downloads\TubeGrab\Instagram`
- Temporary files: `%TEMP%\TubeGrab_tmp`

Clearing history does not delete downloaded files from disk.

## Project structure

```
Cargo.toml                  Dependencies and size-optimized release profile
Cargo.lock                  Locked dependency versions
src/
  main.rs                   Application entry point (Tokio runtime, Storage, eframe)
  lib.rs                    Exposes `core` for integration tests
  core/
    config.rs               App names, versions, default paths
    url_utils.rs            YouTube URL parsing and normalization
    instagram_url.rs        Instagram URL parsing and normalization
    extractor.rs            YouTube metadata extraction via yt-dlp JSON
    instagram_extractor.rs  Instagram metadata and carousel parsing
    formats.rs              Quality labels, formatting, filename sanitizing
    downloader.rs           Download task/state, yt-dlp arguments, output resolution
    queue_manager.rs        Queue, concurrency, process execution, retries, history
    process_manager.rs      Hidden-window yt-dlp process spawning
    ffmpeg_tools.rs         ffmpeg/yt-dlp discovery
    storage.rs              JSON settings/history with atomic writes
    errors.rs               Error types and readable error messages
  ui/
    main_window.rs          Sidebar navigation and page routing
    home_page.rs            YouTube page (URL, preview, quality, download)
    instagram_page.rs       Instagram page (URL, preview, carousel selection)
    downloads_page.rs       Live download cards and controls
    history_page.rs         Searchable history list
    settings_page.rs        Settings form
    about_page.rs           Version, environment, legal notice
    widgets.rs              Cards, buttons, chips, banners, thumbnails
    theme.rs                Dark/light palettes and styling constants
tests/
  core_tests.rs             URL, format, error, storage, and queue tests
```

## How it works

1. The URL is validated and normalized in `url_utils` or `instagram_url`.
2. `extractor` / `instagram_extractor` runs `yt-dlp --dump-single-json` asynchronously to gather metadata.
3. `DownloadManager` creates a task, fills defaults from storage, prevents duplicates, and starts it when a concurrency slot is free.
4. `build_yt_dlp_args` builds the format selector, output template, FFmpeg location, and progress markers.
5. yt-dlp downloads into the temporary folder; FFmpeg merges video/audio or converts audio.
6. Progress lines (`TG_PROG:`) update the UI live; the finished file path (`TG_FILE:`) resolves the output.
7. The file is recorded in `history.json`; optional folder-open is performed.

Pause and cancel set atomic flags; the running yt-dlp process is terminated safely. Paused tasks keep `.part` files and resume with `--continue`.

## Limitations

- Live streams, private videos, members-only videos, age-restricted videos, and region-blocked videos cannot be downloaded.
- Playlists are not supported. Use a single video URL.
- Instagram Stories, private accounts, and image-only posts are not supported.
- No cookies or account sign-in; content requiring a signed-in session cannot be downloaded.
- Downloads depend on the formats YouTube/Instagram serve to your region and connection.
- YouTube changes frequently. Update yt-dlp if downloads stop working:

  ```powershell
  yt-dlp -U
  ```

## Troubleshooting

- **"FFmpeg was not found" / "yt-dlp executable was not found"**: place the executables in the `bin` folder next to `tubegrab.exe` or add them to `PATH`, then restart.
- **HTTP 403 / 429**: update yt-dlp and use Retry. Wait a few minutes for rate limits.
- **No sound in a merged file**: use MKV or a lower quality; some high-resolution streams use audio codecs that MP4 does not accept.
- **File missing in history**: the file was moved or deleted outside the app.
- **Download appears stuck at 100%**: FFmpeg is merging or converting. This can take a few seconds for large files.

## Legal notice

Use TubeGrab only for content that you own, have permission to download, or are otherwise legally authorised to access. The app does not bypass DRM, paywalls, access restrictions, or platform protection measures. It does not store credentials or cookies. You are responsible for following the terms of service and copyright laws of your country.
