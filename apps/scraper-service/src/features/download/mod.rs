//! Media download feature.
//!
//! Every platform is an endpoint file here; the extraction strategies they share
//! live in [`scrapers`], and the platform detector is [`platform`].

pub mod model;
pub mod model_extra;
pub mod platform;
pub mod repository;
pub mod scrapers;
pub mod types;
pub mod use_cases;
pub mod wiring;

pub mod detect_platform;
mod download_all_in_one;
mod download_bilibili;
mod download_dailymotion;
mod download_danbooru;
mod download_doodstream;
mod download_facebook;
mod download_gdrive;
mod download_instagram;
mod download_krakenfiles;
mod download_mediafire;
mod download_mega;
mod download_pinterest;
mod download_pixeldrain;
mod download_reddit;
mod download_soundcloud;
mod download_spotify;
mod download_streamable;
mod download_terabox;
mod download_threads;
mod download_tiktok;
mod download_twitter;
mod download_videy;
mod download_youtube;
mod download_youtube_mp3;
pub mod proxy_terabox;
pub mod serve_merged_file;
