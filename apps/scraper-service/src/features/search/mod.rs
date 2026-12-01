//! Search feature (BMKG, prayer times, weather, YouTube, Google).
//!
//! Self-contained feature: its endpoints and the scraper they call all live in
//! this folder. Nothing outside it needs editing to change this feature.

use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use zod_rs::prelude::{Schema as _, ZodSchema};

pub mod repository;

#[derive(Debug, Deserialize, IntoParams, ZodSchema, Serialize)]
pub struct SearchParams {
    #[zod(min_length(1), max_length(256))]
    pub query: Option<String>,
    pub q: Option<String>,
    pub kota: Option<String>,
    pub city: Option<String>,
}
crate::impl_validated_request!(SearchParams);

pub mod bmkg;
pub mod google;
pub mod jadwal_sholat;
pub mod weather;
pub mod yt;
