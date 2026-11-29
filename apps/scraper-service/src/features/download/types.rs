use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use zod_rs::prelude::{Schema as _, ZodSchema};
/// Request params for downloader endpoints.
#[derive(Debug, Deserialize, IntoParams, ZodSchema, Serialize)]
pub struct DownloadParams {
    #[zod(min_length(1), max_length(2048))]
    pub url: String,
    pub cookies: Option<String>,
    pub api_key: Option<String>,
    pub quality: Option<String>,
    /// When `true`, YouTube downloads are merged server-side (video + audio
    /// into a single MP4) instead of returning separate video/audio URLs.
    pub merge: Option<String>,
}

/// Params for the TeraBox streaming proxy.
#[derive(Debug, Deserialize, IntoParams, ZodSchema, Serialize)]
pub struct TeraboxProxyParams {
    #[zod(min_length(1), max_length(512))]
    pub surl: String,
    pub filename: Option<String>,
}

crate::impl_validated_request!(DownloadParams, TeraboxProxyParams);
