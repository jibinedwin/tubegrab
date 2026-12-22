use super::errors::AppError;

const ALLOWED_HOSTS: &[&str] = &[
    "youtube.com",
    "www.youtube.com",
    "m.youtube.com",
    "music.youtube.com",
    "youtu.be",
    "www.youtu.be",
    "youtube-nocookie.com",
    "www.youtube-nocookie.com",
];

const HTTPS_PREFIXES: &[&str] = &[
    "youtube.com/",
    "www.youtube.com/",
    "m.youtube.com/",
    "music.youtube.com/",
    "youtu.be/",
    "www.youtu.be/",
];

pub(crate) struct UrlParts {
    pub host: String,
    pub path: String,
    pub query: String,
}

fn is_video_id(text: &str) -> bool {
    text.len() == 11 && text.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}

/// Parses an absolute `http://` or `https://` URL into host, path, and query.
pub(crate) fn parse_absolute_url(candidate: &str) -> Option<UrlParts> {
    let lower = candidate.to_ascii_lowercase();
    let rest = if let Some(rest) = lower
        .strip_prefix("https://")
        .map(|_| &candidate["https://".len()..])
    {
        rest
    } else if lower.starts_with("http://") {
        &candidate["http://".len()..]
    } else {
        return None;
    };

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() {
        return None;
    }
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = match host_port.rfind(':') {
        Some(idx) if host_port[idx + 1..].chars().all(|c| c.is_ascii_digit()) => {
            &host_port[..idx]
        }
        _ => host_port,
    };
    let host = host.to_ascii_lowercase();
    if host.is_empty() || host.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }

    let tail = &rest[authority_end..];
    let tail = tail.split('#').next().unwrap_or("");
    let (path, query) = match tail.find('?') {
        Some(idx) => (&tail[..idx], &tail[idx + 1..]),
        None => (tail, ""),
    };
    let path = if path.is_empty() { "/" } else { path };

    Some(UrlParts {
        host,
        path: path.to_string(),
        query: query.to_string(),
    })
}

fn prepare_candidate(raw: &str) -> Option<UrlParts> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return parse_absolute_url(trimmed);
    }
    if HTTPS_PREFIXES.iter().any(|prefix| lower.starts_with(prefix)) {
        return parse_absolute_url(&format!("https://{trimmed}"));
    }
    None
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                match u8::from_str_radix(&text[i + 1..i + 3], 16) {
                    Ok(value) => {
                        out.push(value);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            byte => out.push(byte),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query_pairs(query: &str) -> Vec<(String, String)> {
    if query.is_empty() {
        return Vec::new();
    }
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (percent_decode(key), percent_decode(value))
        })
        .collect()
}

pub fn extract_video_id(raw: &str) -> Option<String> {
    let parts = prepare_candidate(raw)?;
    if !ALLOWED_HOSTS.contains(&parts.host.as_str()) {
        return None;
    }

    if parts.host == "youtu.be" || parts.host == "www.youtu.be" {
        let seg = parts
            .path
            .trim_start_matches('/')
            .split('/')
            .next()
            .unwrap_or("")
            .trim();
        return if is_video_id(seg) {
            Some(seg.to_string())
        } else {
            None
        };
    }

    if parts.path.starts_with("/watch") {
        for (key, value) in query_pairs(&parts.query) {
            if key == "v" && is_video_id(&value) {
                return Some(value);
            }
        }
        return None;
    }

    let segments: Vec<&str> = parts
        .path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.len() >= 2 && matches!(segments[0], "shorts" | "embed" | "live" | "v") {
        let id = segments[1];
        if is_video_id(id) {
            return Some(id.to_string());
        }
    }
    None
}

pub fn is_playlist_only(raw: &str) -> bool {
    let Some(parts) = prepare_candidate(raw) else {
        return false;
    };
    if parts.path.contains("/playlist") {
        return true;
    }
    let mut has_list = false;
    let mut has_v = false;
    for (key, _) in query_pairs(&parts.query) {
        if key == "list" {
            has_list = true;
        } else if key == "v" {
            has_v = true;
        }
    }
    has_list && !has_v
}

pub fn normalize_url(raw: &str) -> Result<String, AppError> {
    if raw.trim().is_empty() {
        return Err(AppError::InvalidUrl(
            "Paste a YouTube video link first.".to_string(),
        ));
    }
    if is_playlist_only(raw) {
        return Err(AppError::InvalidUrl(
            "Playlist links are not supported. Use a link to a single video.".to_string(),
        ));
    }
    let Some(id) = extract_video_id(raw) else {
        return Err(AppError::InvalidUrl(
            "This is not a valid YouTube video link. Example: https://www.youtube.com/watch?v=..."
                .to_string(),
        ));
    };
    Ok(format!("https://www.youtube.com/watch?v={id}"))
}
