//! Media downloader repository — ports HTTP API results to domain types.
//!
//! Each method corresponds to a downloader for one platform. The provider
//! implementations live in sibling modules grouped by the extraction strategy
//! they share; this file is the public façade and the all-in-one dispatcher.

use crate::core::error::ScrapingError;
use crate::core::http_client::http_client;
use crate::features::download::model::DownloadResult;
use crate::features::download::platform::Platform;

use super::scrapers::social::fetch_snapsave;
use super::scrapers::{filehosts, misc, pinterest, tiktok, twitter, youtube, ytdl};

pub struct DownloaderRepository;

impl DownloaderRepository {
    pub fn new() -> Self {
        Self
    }

    /// Shared client getter — uses the global 30s-timeout client.
    #[allow(dead_code)]
    fn client(&self) -> &'static crate::core::http_client::HttpClient {
        http_client()
    }

    /// All-in-one: auto-detect platform from URL and delegate to specialized
    /// downloader. Falls back to `downr.org` universal scraper.
    pub async fn download_all_in_one(
        &self,
        url: &str,
        cookies: Option<&str>,
    ) -> Result<DownloadResult, ScrapingError> {
        let platform = Platform::detect(url);
        match platform {
            // Instagram and Facebook share the SnapSave backend: try the
            // Instagram entrypoint first, then the Facebook one.
            Platform::Instagram | Platform::Facebook => {
                match self.download_snapsave(url, cookies).await {
                    ok @ Ok(_) => ok,
                    Err(_) => self.download_snapsave(url, cookies).await,
                }
            }
            Platform::TikTok => self.download_tiktok(url, cookies).await,
            Platform::Videy => self.download_videy(url).await,
            // YouTube: try the video downloader, fall back to MP3 extraction
            // so a blocked yt-dlp path still yields audio.
            Platform::YouTube => match self.download_youtube(url, "720").await {
                ok @ Ok(_) => ok,
                Err(_) => self.download_youtube_mp3(url).await,
            },
            Platform::Spotify => self.download_spotify(url, cookies).await,
            Platform::Twitter => self.download_twitter(url, cookies).await,
            Platform::Pinterest => self.download_pinterest(url).await,
            Platform::Reddit => self.download_reddit(url).await,
            Platform::Mega => self.download_mega(url).await,
            Platform::TeraBox => self.download_terabox(url).await,
            Platform::GoogleDrive => self.download_gdrive(url).await,
            Platform::MediaFire => self.download_mediafire(url).await,
            Platform::PixelDrain => self.download_pixeldrain(url).await,
            Platform::Threads => self.download_threads(url, cookies).await,
            Platform::DoodStream => self.download_doodstream(url).await,
            Platform::KrakenFiles => self.download_krakenfiles(url).await,
            Platform::Danbooru => self.download_danbooru(url).await,
            Platform::SoundCloud => self.download_soundcloud(url).await,
            Platform::Dailymotion => self.download_dailymotion(url).await,
            Platform::Streamable => self.download_streamable(url).await,
            Platform::Bilibili => self.download_bilibili(url).await,
            Platform::Unknown => misc::fetch_all_in_one(url).await,
        }
    }

    /// Shared SnapSave backend for Instagram / Facebook / Threads.
    ///
    /// Both platforms are served by the same snapsave.app extraction, so the
    /// two public entrypoints are thin aliases over this one implementation.
    async fn download_snapsave(
        &self,
        url: &str,
        _cookies: Option<&str>,
    ) -> Result<DownloadResult, ScrapingError> {
        fetch_snapsave(url).await
    }

    /// Instagram / Facebook via SnapSave.
    /// Cookies param accepted for API consistency but not required (SnapSave
    /// fetches its own).
    pub async fn download_instagram(
        &self,
        url: &str,
        cookies: Option<&str>,
    ) -> Result<DownloadResult, ScrapingError> {
        self.download_snapsave(url, cookies).await
    }

    /// Facebook via SnapSave.
    pub async fn download_facebook(
        &self,
        url: &str,
        cookies: Option<&str>,
    ) -> Result<DownloadResult, ScrapingError> {
        self.download_snapsave(url, cookies).await
    }

    /// TikTok via tikwm.com.
    pub async fn download_tiktok(
        &self,
        url: &str,
        _cookies: Option<&str>,
    ) -> Result<DownloadResult, ScrapingError> {
        tiktok::fetch_tiktok(url).await
    }

    /// YouTube video via savetube.media.
    pub async fn download_youtube(
        &self,
        url: &str,
        quality: &str,
    ) -> Result<DownloadResult, ScrapingError> {
        youtube::fetch_youtube_mp4(url, quality).await
    }

    /// YouTube video + audio merged server-side into a single MP4.
    pub async fn download_youtube_merge(
        &self,
        url: &str,
        quality: &str,
    ) -> Result<DownloadResult, ScrapingError> {
        youtube::fetch_youtube_merge_free(url, quality).await
    }

    /// YouTube to MP3 via ydlp.yard.id.
    pub async fn download_youtube_mp3(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        youtube::fetch_youtube_mp3(url).await
    }

    /// Spotify via Spotify API (requires api_key).
    pub async fn download_spotify(
        &self,
        url: &str,
        api_key: Option<&str>,
    ) -> Result<DownloadResult, ScrapingError> {
        let _key = match api_key {
            Some(k) => k.to_string(),
            None => std::env::var("SPOTIFY_API_KEY").unwrap_or_default(),
        };
        misc::fetch_spotify(url).await
    }

    /// Twitter/X media via api.lrm.tube.
    pub async fn download_twitter(
        &self,
        url: &str,
        _cookies: Option<&str>,
    ) -> Result<DownloadResult, ScrapingError> {
        twitter::fetch_twitter(url).await
    }

    /// Pinterest media via PinterestDownloader.
    pub async fn download_pinterest(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        pinterest::fetch_pinterest(url).await
    }

    /// MEGA.nz file link resolution.
    pub async fn download_mega(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        filehosts::fetch_mega(url).await
    }

    /// TeraBox / TeraFile direct link extraction.
    pub async fn download_terabox(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        filehosts::fetch_terabox(url).await
    }

    /// Google Drive direct download link.
    pub async fn download_gdrive(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        filehosts::fetch_gdrive(url).await
    }

    /// MediaFire direct download link.
    pub async fn download_mediafire(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        filehosts::fetch_mediafire(url).await
    }

    /// PixelDrain file direct link.
    pub async fn download_pixeldrain(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        filehosts::fetch_pixeldrain(url).await
    }

    /// Meta Threads media extraction.
    pub async fn download_threads(
        &self,
        url: &str,
        _cookies: Option<&str>,
    ) -> Result<DownloadResult, ScrapingError> {
        misc::fetch_threads(url, _cookies).await
    }

    /// DoodStream direct link extraction.
    pub async fn download_doodstream(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        filehosts::fetch_doodstream(url).await
    }

    /// KrakenFiles direct download link.
    pub async fn download_krakenfiles(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        filehosts::fetch_krakenfiles(url).await
    }

    /// Danbooru image post extraction.
    pub async fn download_danbooru(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        misc::fetch_danbooru(url).await
    }

    /// SoundCloud track via ydlp converter.
    pub async fn download_soundcloud(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        ytdl::fetch_soundcloud(url).await
    }

    /// Dailymotion video via yt-dlp.
    pub async fn download_dailymotion(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        ytdl::fetch_dailymotion(url).await
    }

    /// Reddit video via yt-dlp.
    pub async fn download_reddit(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        ytdl::fetch_reddit(url).await
    }

    /// Streamable video via yt-dlp.
    pub async fn download_streamable(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        ytdl::fetch_streamable(url).await
    }

    /// Videy video (direct CDN link build; ported from Shirokami-API videy.js).
    pub async fn download_videy(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        misc::fetch_videy(url).await
    }

    /// Bilibili video via b23.tv short link expansion.
    pub async fn download_bilibili(&self, url: &str) -> Result<DownloadResult, ScrapingError> {
        ytdl::fetch_bilibili(url).await
    }
}

impl Default for DownloaderRepository {
    fn default() -> Self {
        Self::new()
    }
}
