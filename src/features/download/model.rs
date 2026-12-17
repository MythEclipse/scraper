//! Wire DTOs mirroring `domain::entity::downloader`.
//!
//! Generated from the domain entities: derives, `#[serde(..)]` attributes and
//! field order are identical, so the JSON this service emits does not change.
//! Domain entities carry no serialization derives; the wire contract lives here.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Media type classification for a download link.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, ToSchema)]
pub enum MediaType {
    Video,
    Audio,
    Image,
    File,
}

/// The status of a download attempt.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum DownloadStatus {
    Success,
    /// Provider returned a known error (bad URL, rate limited, etc.)
    Error,
    /// All providers failed
    Failed,
}

/// A single downloadable media item (a video/audio/image/file link).
#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct MediaItem {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_type: Option<MediaType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_size: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_width: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_height: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Unified download result returned by every downloader endpoint.
///
/// This is intentionally flexible — different platforms return different
/// metadata (some have duration, some don't), so most fields are `Option`.
#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct DownloadResult {
    pub status: DownloadStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub media: Vec<MediaItem>,
    /// Provider that supplied the result (e.g. "snapsave", "tikwm", "savetube")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
}

impl DownloadResult {
    pub fn success(title: Option<String>) -> Self {
        Self {
            status: DownloadStatus::Success,
            message: None,
            title,
            author: None,
            thumbnail: None,
            duration: None,
            description: None,
            media: Vec::new(),
            provider: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            status: DownloadStatus::Error,
            message: Some(message.into()),
            title: None,
            author: None,
            thumbnail: None,
            duration: None,
            description: None,
            media: Vec::new(),
            provider: None,
        }
    }

    pub fn add_media(mut self, item: MediaItem) -> Self {
        self.media.push(item);
        self
    }
}
