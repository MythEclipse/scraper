//! Utility tools feature (WHOIS, IP lookup, URL shortener, tracking, hosting).
//!
//! Self-contained feature: its endpoints and the scraper they call all live in
//! this folder. Nothing outside it needs editing to change this feature.

use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use zod_rs::prelude::{Schema as _, ZodSchema};

pub mod repository;

#[derive(Debug, Deserialize, IntoParams, ZodSchema, Serialize)]
pub struct DomainParams {
    #[zod(min_length(1), max_length(253))]
    pub domain: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams, ZodSchema, Serialize)]
pub struct IpParams {
    #[zod(min_length(1), max_length(45))]
    pub ip: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams, ZodSchema, Serialize)]
pub struct UrlParams {
    #[zod(min_length(1), max_length(2048))]
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams, ZodSchema, Serialize)]
pub struct ResiParams {
    #[zod(min_length(1), max_length(64))]
    pub resi: Option<String>,
    #[zod(min_length(1), max_length(32))]
    pub ekspedisi: Option<String>,
}
crate::impl_validated_request!(DomainParams, IpParams, UrlParams, ResiParams);

pub mod cek_resi;
pub mod check_hosting;
pub mod hargapangan;
pub mod ip_location;
pub mod tinyurl;
pub mod whois;
