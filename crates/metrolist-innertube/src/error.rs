use thiserror::Error;

pub type Result<T> = std::result::Result<T, InnerTubeError>;

pub fn sanitize_error_urls(msg: &str) -> String {
    let mut out = String::with_capacity(msg.len().min(320));
    let mut rest = msg;
    while let Some(pos) = rest.find("http://").or_else(|| rest.find("https://")) {
        out.push_str(&rest[..pos]);
        let url_part = &rest[pos..];
        let end = url_part
            .find(|c: char| c.is_whitespace() || matches!(c, ')' | '"' | '\'' | '>' | ']'))
            .unwrap_or(url_part.len());
        let url = &url_part[..end];
        if let Some(q_idx) = url.find('?') {
            let query = &url[q_idx + 1..];
            if query.len() > 60 || url.contains("videoplayback") {
                out.push_str(&url[..q_idx]);
                out.push_str("?[redacted]");
            } else {
                out.push_str(url);
            }
        } else {
            out.push_str(url);
        }
        rest = &url_part[end..];
    }
    out.push_str(rest);
    if out.len() > 360 {
        let truncated: String = out.chars().take(357).collect();
        format!("{truncated}...")
    } else {
        out
    }
}

pub fn format_reqwest_error(err: &reqwest::Error) -> String {
    use std::error::Error;
    let mut out = err.to_string();
    let mut src = err.source();
    while let Some(cause) = src {
        out.push_str(": ");
        out.push_str(&cause.to_string());
        src = cause.source();
    }
    sanitize_error_urls(&out)
}

#[derive(Debug, Error)]
pub enum InnerTubeError {
    #[error("HTTP error: {}", format_reqwest_error(.0))]
    Http(#[from] reqwest::Error),

    #[error("HTTP status {status}: {message}")]
    HttpStatus { status: u16, message: String },

    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Response exceeded maximum allowed byte limit ({limit} bytes)")]
    ResponseTooLarge { limit: usize },

    #[error("Playability error ({status}): {reason}")]
    Playability { status: String, reason: String },

    #[error("Cipher / JS deobfuscation failed: {0}")]
    Cipher(String),

    #[error("SABR protocol error: {0}")]
    Sabr(String),

    #[error("Database error: {0}")]
    Database(#[from] metrolist_db::DbError),

    #[error("Invalid input or state: {0}")]
    Invalid(String),

    #[error("No playable stream found for `{video_id}`: {detail}")]
    NoPlayableStream { video_id: String, detail: String },
}
