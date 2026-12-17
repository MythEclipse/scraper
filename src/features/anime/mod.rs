//! Anime (Otakudesu) feature.
//!
//! Self-contained feature: endpoints, wire model, use cases, scraper and parser
//! all live in this folder. Nothing outside it needs editing to change this
//! feature.

pub mod model;
pub mod parser;
pub mod repository;
pub mod urls;
pub mod use_cases;
pub mod wiring;

pub mod anime_index;
pub mod complete_anime_slug;
pub mod detail_slug;
pub mod full_slug;
pub mod genre_slug_index;
pub mod genre_slug_page;
pub mod genres;
pub mod latest_slug;
pub mod ongoing_anime_slug;
pub mod search_slug_index;
pub mod search_slug_page;
