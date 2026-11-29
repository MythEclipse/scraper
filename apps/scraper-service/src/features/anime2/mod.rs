//! Anime2 (Alqanime) feature.
//!
//! Self-contained feature: endpoints, wire model, use cases, scraper and parser
//! all live in this folder. Nothing outside it needs editing to change this
//! feature.
pub mod model;
pub mod parser;
pub mod repository;
pub mod use_cases;
pub mod wiring;

pub mod model_alqanime;

pub mod complete_anime_slug;
pub mod detail_slug;
pub mod filter;
pub mod genre_list;
pub mod genre_slug_index;
pub mod genre_slug_page;
pub mod index;
pub mod latest_slug;
pub mod ongoing_anime_slug;
pub mod search_slug_index;
pub mod search_slug_page;
