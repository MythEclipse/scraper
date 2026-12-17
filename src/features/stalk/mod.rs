//! Social profile feature (GitHub, YouTube, Twitter).
//!
//! Self-contained feature: its endpoints and the scraper they call all live in
//! this folder. Nothing outside it needs editing to change this feature.

use serde::Serialize;
use utoipa::IntoParams;

pub mod repository;

#[derive(Debug, IntoParams, Serialize)]
#[laravel::query]
pub struct StalkParams {
    pub username: Option<String>,
    pub user_id: Option<String>,
    pub userid: Option<String>,
    pub zone_id: Option<String>,
    pub zoneid: Option<String>,
}
crate::impl_validated_request!(StalkParams { username: (1, 128) });

pub mod github;
pub mod twitter;
pub mod youtube;
