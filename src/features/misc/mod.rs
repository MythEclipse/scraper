//! Misc utilities feature (currency, gold, BCA rates, server info).
//!
//! Self-contained feature: its endpoints and the scraper they call all live in
//! this folder. Nothing outside it needs editing to change this feature.

pub mod repository;

pub mod currency_converter;
pub mod harga_emas;
pub mod kurs_bca;
pub mod server_info;
