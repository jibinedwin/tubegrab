use super::errors::AppError;
use super::url_utils::parse_absolute_url;

const ALLOWED_HOSTS: &[&str] = &[
    "instagram.com",
    "www.instagram.com",
    "m.instagram.com",
    "instagr.am",
    "www.instagr.am",
];

const HTTPS_PREFIXES: &[&str] = &[
    "instagram.com/",
    "www.instagram.com/",
    "m.instagram.com/",
    "instagr.am/",
    "www.instagr.am/",
];

fn is_shortcode(text: &str) -> bool {
    (5..=32).contains(&text.len())
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}

fn parse_instagram_path(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let parts = if lower.starts_with("http://") || lower.starts_with("https://") {
        parse_absolute_url(trimmed)?
    } else if HTTPS_PREFIXES
        .iter()
        .any(|prefix| lower.starts_with(prefix))
    {
        parse_absolute_url(&format!("https://{trimmed}"))?
    } else {
        return None;
    };

    if !ALLOWED_HOSTS.contains(&parts.host.as_str()) {
        return None;
    }

    let segments: Vec<&str> = parts
        .path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.len() < 2 {
        return None;
    }

    let kind = segments[0].to_ascii_lowercase();
    let shortcode = segments[1];
    if matches!(kind.as_str(), "p" | "reel" | "reels" | "tv") && is_shortcode(shortcode) {
        let canonical_kind = if kind == "reels" { "reel" } else { &kind };
        return Some((canonical_kind.to_string(), shortcode.to_string()));
    }
    None
}

pub fn extract_instagram_shortcode(raw: &str) -> Option<String> {
    parse_instagram_path(raw).map(|(_, sc)| sc)
}

pub fn detect_instagram_type(raw: &str) -> &'static str {
    match parse_instagram_path(raw).as_ref().map(|(k, _)| k.as_str()) {
        Some("p") => "post",
        Some("reel") => "reel",
        Some("tv") => "tv",
        _ => "unknown",
    }
}

pub fn normalize_instagram_url(raw: &str) -> Result<String, AppError> {
    if raw.trim().is_empty() {
        return Err(AppError::InvalidUrl(
            "Paste an Instagram post or Reel link first.".to_string(),
        ));
    }
    if raw.trim().to_lowercase().contains("/stories/") {
        return Err(AppError::InvalidUrl(
            "Instagram Stories are not supported. Use a public post or Reel link.".to_string(),
        ));
    }
    let Some((kind, shortcode)) = parse_instagram_path(raw) else {
        return Err(AppError::InvalidUrl(
            "This is not a valid Instagram post or Reel link. Example: https://www.instagram.com/reel/... or https://www.instagram.com/p/..."
                .to_string(),
        ));
    };
    Ok(format!("https://www.instagram.com/{kind}/{shortcode}/"))
}
