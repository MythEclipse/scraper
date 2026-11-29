//! Anime wire model.
//!
//! One struct per shape: it is what the scraper fills, what the use case caches,
//! and what the endpoint serialises. There is no parallel entity/DTO pair to keep
//! in sync, so adding a field is a one-line change.

pub use crate::core::listing_card::{
    Anime2Data, Anime2Item, CompleteAnimeItem, DetailGenre, FilterAnimeItem, Genre, GenreAnimeItem,
    LatestAnimeItem, OngoingAnimeItem, OngoingAnimeItemWithScore, SearchAnimeItem,
};
pub use crate::core::pagination::{Pagination, PaginationWithStringPages};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Common pagination structure shared across all endpoints
/// Pagination variant with string-based page numbers (used in search endpoints)
// ============================================================================
// OTakudesu (Anime Module) — Index Types
// ============================================================================

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct AnimeData {
    pub ongoing_anime: Vec<OngoingAnimeItem>,
    pub complete_anime: Vec<CompleteAnimeItem>,
}

// ============================================================================
// Genre Types
// ============================================================================

// ============================================================================
// Otakudesu Detail Types
// ============================================================================

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct EpisodeList {
    pub episode: String,
    pub slug: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct Recommendation {
    pub title: String,
    pub slug: String,
    pub poster: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct AnimeDetailData {
    pub title: String,
    pub alternative_title: String,
    pub poster: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    pub release_date: String,
    pub studio: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub genres: Vec<DetailGenre>,
    pub synopsis: String,
    pub episode_lists: Vec<EpisodeList>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub batch: Vec<EpisodeList>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub producers: Vec<String>,
    pub recommendations: Vec<Recommendation>,
}

// ============================================================================
// Otakudesu List Page Types
// ============================================================================

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct CompleteAnimeListItem {
    pub title: String,
    pub slug: String,
    pub poster: String,
    pub episode_count: String,
    pub anime_url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct OngoingAnimeListItem {
    pub title: String,
    pub slug: String,
    pub poster: String,
    pub score: String,
    pub anime_url: String,
}

// ============================================================================
// Otakudesu Full Episode Types
// ============================================================================

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct AnimeInfo {
    pub slug: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct EpisodeInfo {
    pub slug: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct DownloadLink {
    pub server: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct AnimeFullData {
    pub episode: String,
    pub episode_number: String,
    pub anime: AnimeInfo,
    pub has_next_episode: bool,
    pub next_episode: Option<EpisodeInfo>,
    pub has_previous_episode: bool,
    pub previous_episode: Option<EpisodeInfo>,
    pub stream_url: String,
    pub download_urls: std::collections::HashMap<String, Vec<DownloadLink>>,
    pub image_url: String,
}

// ============================================================================
// ALQanime (Anime2 Module) — Index Types
// ============================================================================

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct Anime2ItemDetail {
    pub title: String,
    pub slug: String,
    pub poster: String,
    pub poster2: String,
    pub synopsis: String,
    pub alternative_title: String,
    pub r#type: String,
    pub status: String,
    pub score: String,
    pub genres: Vec<DetailGenre>,
    pub episodes: Vec<EpisodeList>,
    pub recommendations: Vec<Recommendation>,
}
