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
pub mod download_all_in_one;
pub mod download_bilibili;
pub mod download_dailymotion;
pub mod download_danbooru;
pub mod download_doodstream;
pub mod download_facebook;
pub mod download_gdrive;
pub mod download_instagram;
pub mod download_krakenfiles;
pub mod download_mediafire;
pub mod download_mega;
pub mod download_pinterest;
pub mod download_pixeldrain;
pub mod download_reddit;
pub mod download_soundcloud;
pub mod download_spotify;
pub mod download_streamable;
pub mod download_threads;
pub mod download_tiktok;
pub mod download_twitter;
pub mod download_videy;
pub mod download_youtube;
pub mod download_youtube_mp3;
pub mod serve_merged_file;
