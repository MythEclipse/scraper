//! Social profile feature (GitHub, YouTube, Twitter).
//!
//! Self-contained feature: its endpoints and the scraper they call all live in
//! this folder. Nothing outside it needs editing to change this feature.

use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use zod_rs::prelude::{Schema as _, ZodSchema};

pub mod repository;

#[derive(Debug, Deserialize, IntoParams, ZodSchema, Serialize)]
pub struct StalkParams {
    #[zod(min_length(1), max_length(128))]
    pub username: Option<String>,
    pub user_id: Option<String>,
    pub userid: Option<String>,
    pub zone_id: Option<String>,
    pub zoneid: Option<String>,
}
crate::impl_validated_request!(StalkParams);

pub mod github;
pub mod twitter;
pub mod youtube;
