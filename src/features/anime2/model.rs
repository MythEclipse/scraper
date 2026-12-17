//! Anime2 (Alqanime) response DTOs.
use crate::core::listing_card::{Anime2Data, FilterAnimeItem, Genre};

use serde::Serialize;
use utoipa::ToSchema;

pub use crate::core::pagination::{Pagination, PaginationWithStringPages};

use crate::features::anime2::model_alqanime::AlqDetailData;

/// Index payload: ongoing + complete listings.
#[derive(Serialize, Debug, Clone, ToSchema)]
pub struct Anime2Response {
    pub status: String,
    pub data: Anime2Data,
}

/// Genre list payload.
#[derive(Serialize, Debug, Clone, ToSchema)]
pub struct GenresResponse {
    pub status: String,
    pub data: Vec<Genre>,
}

/// Echo of the filters the client asked for.
#[derive(Serialize, Debug, Clone, ToSchema)]
pub struct FiltersApplied {
    pub genre: Option<String>,
    pub status: Option<String>,
    pub r#type: Option<String>,
    pub order: Option<String>,
}

/// Filter results payload.
#[derive(Serialize, Debug, Clone, ToSchema)]
pub struct FilterResponse {
    pub success: bool,
    pub data: Vec<FilterAnimeItem>,
    pub pagination: Pagination,
    pub filters_applied: FiltersApplied,
    pub status: String,
}

/// Detail payload.
#[derive(Serialize, Debug, Clone, ToSchema)]
pub struct DetailResponse {
    pub status: String,
    pub data: AlqDetailData,
}
