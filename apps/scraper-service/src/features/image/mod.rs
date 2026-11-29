//! Image generation feature (brat, animated brat).
//!
//! Self-contained feature: its endpoints and the scraper they call all live in
//! this folder. Nothing outside it needs editing to change this feature.

use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use zod_rs::prelude::{Schema as _, ZodSchema};

pub mod repository;

#[derive(Debug, Deserialize, IntoParams, ZodSchema, Serialize)]
pub struct BratParams {
    #[zod(min_length(1), max_length(500))]
    pub text: Option<String>,
}
crate::impl_validated_request!(BratParams);

pub mod brat;
pub mod brat_animated;
