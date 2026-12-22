# TubeGrab

A lightweight Windows desktop application for downloading YouTube videos and audio in high quality.
The interface is built with PySide6. Downloads use yt-dlp and FFmpeg. Settings and history are stored as JSON files (`settings.json` and `history.json`) in `%APPDATA%\TubeGrab\`.

## Features

- Video downloads in 144p, 240p, 360p, 480p, 720p, 1080p, 1440p, 2160p, and 4320p when the video offers them.
- Video containers: MP4 and MKV.
- Audio-only downloads: MP3, M4A, WAV, and FLAC.
- Audio quality: 64, 128, 192, 256, 320 kbps, or the original audio without re-encoding (if the container allows it).
- Automatic detection of available resolutions, audio streams, and estimated file sizes.
- Video preview with thumbnail, title, channel, duration, and views.
- Download queue with a configurable limit (1 to 5 at the same time).
- Live progress: percentage, speed, time left, and downloaded size.
- Pause, resume, cancel, retry, and duplicate prevention.
- Download history with search, open file, open folder, and delete.
- Light and dark themes, smooth page transitions, and a clean card layout.
- Settings for folders, formats, quality, queue size, file naming, notifications, and history.
- Desktop notification when a download finishes.
- Custom output file names and an option to open the download folder when a download finishes.

## Requirements

- Windows 10 or Windows 11
- Python 3.10 or newer
- An internet connection
- FFmpeg (see below)

The app works with 8 GB RAM and does not need a dedicated GPU.

## Installation

1. Open a terminal in the project folder.

2. Create and activate a virtual environment (recommended):

   ```bat
   python -m venv .venv
   .venv\Scripts\activate
   ```

3. Install the dependencies:

   ```bat
   pip install -r requirements.txt
   ```

4. FFmpeg setup:

   - The dependencies include `imageio-ffmpeg`, which ships a full FFmpeg build. TubeGrab uses it automatically when no other FFmpeg is found.
   - You can also install FFmpeg yourself and add it to PATH, or copy `ffmpeg.exe` into a `bin` folder in the project root. The app checks these places first.
   - The Settings page shows which FFmpeg file the app uses.

5. Start the application:

   ```bat
   python main.py
   ```

## Usage

1. Paste a YouTube video link into the URL field. You can use the Paste button, then press Analyze (or Enter).
2. Check the preview: title, channel, duration, views, thumbnail, and available audio source quality.
3. Choose Video or Audio only.
4. Choose a quality and a format. The estimated size updates with your choice.
5. Optionally type a custom file name.
6. Press Download. The app opens the Downloads page and starts the task.

### Quality and format notes

- Video downloads pick the best video stream for the chosen height and the best audio stream, then merge them with FFmpeg.
- If a video has no MP4 stream at the chosen height, the app uses the best available stream. FFmpeg may then save an MKV file instead of MP4, because that container supports the codecs.
- Audio downloads use the best audio stream by default. MP3, WAV, and FLAC are converted with FFmpeg. M4A copies the original AAC audio when possible.
- File names include the quality, for example `Title [video_id] 1080p.mp4` or `Title [video_id] 320kbps.mp3`. This keeps different versions of one video apart.
- If automatic file naming is off, the file is named with the video ID and quality. A custom file name always wins.

### Downloads page

- Percentage, speed, time left, and size update while a download runs.
- Pause stops the network transfer and keeps the partial file. Resume continues from the saved part.
- Cancel stops the task and removes incomplete temporary files.
- Failed downloads show the reason and offer Retry.
- The same video, mode, quality, and format cannot be added twice while it is queued, paused, or running.

### History

Every completed download is saved in `%APPDATA%\TubeGrab\history.json`.
Settings are saved in `%APPDATA%\TubeGrab\settings.json`.
The History page can search, open the file, open its folder, delete one entry, or clear all entries.
Clearing history does not delete files from disk.

### Settings

Settings are saved immediately.

| Setting | Meaning |
| --- | --- |
| Download folder | Final output folder |
| Temporary files | Folder for `.part` files and merge fragments |
| Maximum simultaneous downloads | Queue limit, 1 to 5 |
| Automatic file naming | Use the video title and quality in file names |
| Default video/audio format | Defaults on the Home page |
| Preferred video/audio quality | Default quality selection |
| Theme | Dark or light |
| Notifications | Desktop alert when a task completes |
| Open folder on finish | Open the output folder after a task completes |
| Clear history | Remove all history entries |

Default folders:

- Downloads: `%USERPROFILE%\Downloads\TubeGrab`
- Temporary files: `%TEMP%\TubeGrab_tmp`

## Project structure

```
main.py                     Application entry point
requirements.txt            Python dependencies
app/
  config.py                 Names, versions, default paths
  core/
    url_utils.py            YouTube URL validation and normalisation
    extractor.py            Video metadata extraction (yt-dlp)
    formats.py              Quality labels and size formatting
    downloader.py           Download task, yt-dlp worker, pause/cancel
    queue_manager.py        Queue, concurrency limit, history writes
    ffmpeg_tools.py         FFmpeg discovery
    storage.py              Settings and history storage
    errors.py               User-facing error messages
  ui/
    main_window.py          Window frame, sidebar, page switching
    home_page.py            URL input, preview, quality choice
    downloads_page.py       Live download cards
    history_page.py         History table
    settings_page.py        Settings form
    about_page.py           Version, environment, legal notice
    widgets.py              Cards, navigation, download card, empty state
    theme.py                Light and dark stylesheets
    icons.py                SVG icon set and app logo
```

The interface and the download services are separate. The UI never runs a download on the main thread. Each task runs on its own QThread and reports progress with Qt signals.

## How it works

1. `url_utils` validates the link and builds a canonical watch URL.
2. `extractor` asks yt-dlp for metadata without downloading. It detects heights, audio streams, and size estimates.
3. `download_manager` creates a task and starts it when a slot is free.
4. The worker builds yt-dlp options: a format selector, an output template, FFmpeg location, and progress hooks.
5. yt-dlp downloads into the temporary folder. FFmpeg merges video and audio, or converts audio to the chosen format.
6. The finished file is moved to the download folder. The task resolves the real file path and writes one history row.

Pause and cancel set a flag. The progress hook raises yt-dlp's cancel exception, which stops the transfer safely. A paused task keeps its `.part` file. Resume starts a new yt-dlp run with continuation enabled, so it continues from that part.

## Tests performed

These checks were run on Windows with Python 3.12, yt-dlp 2026.11.23, PySide6 6.12.1, and FFmpeg 9.0.1:

- URL validation: watch, short, shorts, playlist, non-YouTube, and Enter key.
- Metadata for a public video: title, channel, duration, views, thumbnail, all 8 detected resolutions, audio streams, and size estimates.
- Video downloads: 144p MP4, 240p MP4, 360p MP4, and 1080p MKV. Files were merged and checked with ffprobe (video and audio streams present).
- Audio downloads: MP3 128 kbps, M4A (original), FLAC, and WAV. Files were checked with ffprobe.
- Pause and resume in the middle of a 360p download. The task paused, resumed from the partial file, merged, and completed.
- Cancel of a 2160p download. The task stopped and left no partial files.
- Queue limit of one with two tasks, duplicate prevention, automatic start of the next task, and history write.
- Invalid, playlist, and deleted-video links with readable error messages.
- Settings: theme switch, default quality selection, history clear, and settings writes.
- Interface: screenshots of all pages in dark and light themes, download in progress, and completed state.

During testing, YouTube occasionally returned HTTP 403 for a format. The app retried once and completed. If the error continues, update yt-dlp.

## Limitations

- Live streams, private videos, members-only videos, age-restricted videos, and region-blocked videos cannot be downloaded.
- Playlists are not supported. The app tells the user when a playlist link is given.
- YouTube changes often. Update yt-dlp when downloads stop working:

  ```bat
  pip install -U yt-dlp
  ```

- yt-dlp warns when no JavaScript runtime is installed. Installing [Deno](https://deno.com/) can make more formats available. The app does not install it for you.
- Downloads depend on the formats YouTube serves to your region and connection.
- The app does not use cookies or account sign-in. It cannot download content that needs a signed-in session.

## Troubleshooting

- **"FFmpeg was not found"**: run `pip install imageio-ffmpeg`, or install FFmpeg and add it to PATH, then restart.
- **"YouTube denied the request (HTTP 403)"**: update yt-dlp and try again later. Use Retry on the download card.
- **No sound in a merged file**: use MKV or a lower quality. Some high-resolution streams use audio codecs that MP4 does not accept.
- **File not found in history**: the file was moved or deleted outside the app. History stores the old path.
- **Slow start**: metadata analysis needs a moment; the app shows "Analyzing..." and does not freeze.
- **A download is stuck at 100%**: FFmpeg is merging or converting. This can take a few seconds for large files.

## Legal notice

Use TubeGrab only for content that you own, have permission to download, or are otherwise legally authorised to access. The app does not bypass DRM, paywalls, access restrictions, or YouTube's technical protection measures. It does not store YouTube credentials or cookies. You are responsible for following YouTube's Terms of Service and the copyright laws of your country.

## Optional: build a Windows executable

Install PyInstaller and build from the project root:

```bat
pip install pyinstaller
pyinstaller --noconfirm --windowed --name TubeGrab main.py
```

The executable is written to `dist\TubeGrab\`. Keep `ffmpeg.exe` next to it in a `bin` folder, or install `imageio-ffmpeg` in the build environment. Automatic updates are not included; update the source and yt-dlp manually.
