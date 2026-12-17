use serde::Serialize;
use utoipa::IntoParams;
/// Request params for downloader endpoints.
#[derive(Debug, IntoParams, Serialize)]
#[laravel::query]
pub struct DownloadParams {
    pub url: String,
    pub cookies: Option<String>,
    pub api_key: Option<String>,
    pub quality: Option<String>,
    /// When `true`, YouTube downloads are merged server-side (video + audio
    /// into a single MP4) instead of returning separate video/audio URLs.
    pub merge: Option<String>,
}

crate::impl_validated_request!(DownloadParams { url: (1, 2048) });
