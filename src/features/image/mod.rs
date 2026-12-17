//! Image generation feature (brat, animated brat).
//!
//! Self-contained feature: its endpoints and the scraper they call all live in
//! this folder. Nothing outside it needs editing to change this feature.

use serde::Serialize;
use utoipa::IntoParams;

pub mod repository;

#[derive(Debug, IntoParams, Serialize)]
#[laravel::query]
pub struct BratParams {
    pub text: Option<String>,
}
crate::impl_validated_request!(BratParams { text: (1, 500) });

pub mod brat;
pub mod brat_animated;
