//! Komik feature.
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

pub mod model_extra;

pub mod chapter_slug;
pub mod detail_slug;
pub mod genre_list;
pub mod genre_slug;
pub mod genre_slug_page;
pub mod manga_slug;
pub mod manhua_slug;
pub mod manhwa_slug;
pub mod popular_slug;
pub mod search_slug;
pub mod search_slug_page;
