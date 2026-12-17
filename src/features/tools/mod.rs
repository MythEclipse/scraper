//! Utility tools feature (WHOIS, IP lookup, URL shortener, tracking, hosting).
//!
//! Self-contained feature: its endpoints and the scraper they call all live in
//! this folder. Nothing outside it needs editing to change this feature.

use serde::Serialize;
use utoipa::IntoParams;

pub mod repository;

#[derive(Debug, IntoParams, Serialize)]
#[laravel::query]
pub struct DomainParams {
    pub domain: Option<String>,
}

#[derive(Debug, IntoParams, Serialize)]
#[laravel::query]
pub struct IpParams {
    pub ip: Option<String>,
}

#[derive(Debug, IntoParams, Serialize)]
#[laravel::query]
pub struct UrlParams {
    pub url: Option<String>,
}

#[derive(Debug, IntoParams, Serialize)]
#[laravel::query]
pub struct ResiParams {
    pub resi: Option<String>,
    pub ekspedisi: Option<String>,
}
crate::impl_validated_request!(
    DomainParams { domain: (1, 253) },
    IpParams { ip: (1, 45) },
    UrlParams { url: (1, 2048) },
    ResiParams {
        resi: (1, 64),
        ekspedisi: (1, 32)
    },
);

pub mod cek_resi;
pub mod check_hosting;
pub mod hargapangan;
pub mod ip_location;
pub mod tinyurl;
pub mod whois;
