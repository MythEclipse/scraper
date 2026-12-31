//! Otakudesu anime scraping repository.

use tracing::{info, warn};

use super::urls::{
    OTAKUDESU_PORTAL_URL, base_url as get_otakudesu_url, discover_base_url_from_portal,
    is_valid_otakudesu_origin, maybe_update_active_base_url, origin_of, replace_base_url,
    resolve_initial_base_url_from_portal, set_active_base_url,
};
use crate::core::error::ScrapingError;
use crate::core::scraping::proxy_fetch::fetch_with_proxy;
use crate::core::scraping::retry::{default_backoff, retry, retry_all};
use crate::features::anime::model::{
    AnimeData, AnimeDetailData, AnimeFullData, CompleteAnimeListItem, Genre, GenreAnimeItem,
    LatestAnimeItem, OngoingAnimeListItem, Pagination, SearchAnimeItem,
};
use crate::features::anime::parser as otakudesu_parser;

pub struct OtakudesuRepository;

impl OtakudesuRepository {
    pub fn new() -> Self {
        Self
    }

    /// Base URL for every Otakudesu request: `OTAKUDESU_BASE_URL` env override,
    /// else [`super::urls::OTAKUDESU_BASE_URL`]. No trailing slash.
    pub fn base_url(&self) -> String {
        get_otakudesu_url()
    }

    pub fn index_urls(&self) -> (String, String) {
        let base = self.base_url();
        (
            format!("{}/ongoing-anime/", base),
            format!("{}/complete-anime/", base),
        )
    }

    pub fn genres_url(&self) -> String {
        format!("{}/genre-list/", self.base_url())
    }

    pub fn detail_url(&self, slug: &str) -> String {
        format!("{}/anime/{}", self.base_url(), urlencoding::encode(slug))
    }

    pub fn page_url(&self, category: &str, page: &str) -> String {
        format!(
            "{}/{}/page/{}/",
            self.base_url(),
            category,
            urlencoding::encode(page)
        )
    }

    pub fn search_url(&self, query: &str, page: &str) -> String {
        let encoded = urlencoding::encode(query);
        if page == "1" {
            format!("{}/search/{}/", self.base_url(), encoded)
        } else {
            format!(
                "{}/search/{}/page/{}/",
                self.base_url(),
                encoded,
                urlencoding::encode(page)
            )
        }
    }

    pub fn genre_page_url(&self, genre_slug: &str, page: &str) -> String {
        // Current otakudesu uses the plural `/genres/{slug}/` path (archive
        // layout). The singular `/genre/{slug}/page/{page}/` path 301-redirects
        // to otakudesu.io (a 404 placeholder), which made genre pages return 0.
        format!(
            "{}/genres/{}/page/{}/",
            self.base_url(),
            urlencoding::encode(genre_slug),
            urlencoding::encode(page)
        )
    }

    pub fn full_episode_url(&self, slug: &str) -> String {
        format!("{}/episode/{}", self.base_url(), urlencoding::encode(slug))
    }
}

impl Default for OtakudesuRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl OtakudesuRepository {
    pub async fn fetch_html(&self, url: &str) -> Result<String, ScrapingError> {
        self.fetch_with_proxy_retry(url).await
    }
}

impl OtakudesuRepository {
    pub async fn fetch_anime_index(&self) -> Result<AnimeData, ScrapingError> {
        let (ongoing_url, complete_url) = self.index_urls();
        let (ongoing_html, complete_html) = tokio::join!(
            self.fetch_html(&ongoing_url),
            self.fetch_html(&complete_url)
        );
        let ongoing_html = ongoing_html?;
        let complete_html = complete_html?;

        let ongoing_anime = tokio::task::spawn_blocking(move || {
            otakudesu_parser::parse_ongoing_anime(&ongoing_html)
        })
        .await
        .map_err(|e| ScrapingError::Parse(e.to_string()))??;

        let complete_anime = tokio::task::spawn_blocking(move || {
            otakudesu_parser::parse_complete_anime(&complete_html)
        })
        .await
        .map_err(|e| ScrapingError::Parse(e.to_string()))??;

        Ok(AnimeData {
            ongoing_anime,
            complete_anime,
        })
    }

    pub async fn fetch_genres(&self) -> Result<Vec<Genre>, ScrapingError> {
        let html = self.fetch_html(&self.genres_url()).await?;
        tokio::task::spawn_blocking(move || otakudesu_parser::parse_genres(&html))
            .await
            .map_err(|e| ScrapingError::Parse(e.to_string()))?
    }

    pub async fn fetch_anime_detail(&self, slug: &str) -> Result<AnimeDetailData, ScrapingError> {
        let url = self.detail_url(slug);
        let html = self.fetch_with_proxy_retry(&url).await?;
        tokio::task::spawn_blocking(move || otakudesu_parser::parse_anime_detail_document(&html))
            .await
            .map_err(|e| ScrapingError::Parse(e.to_string()))?
    }

    pub async fn fetch_complete_anime_page(
        &self,
        slug: &str,
    ) -> Result<(Vec<CompleteAnimeListItem>, Pagination), ScrapingError> {
        let url = self.page_url("complete-anime", slug);
        let html = self.fetch_html(&url).await?;
        let slug_owned = slug.to_string();
        tokio::task::spawn_blocking(move || otakudesu_parser::parse_anime_page(&html, &slug_owned))
            .await
            .map_err(|e| ScrapingError::Parse(e.to_string()))?
    }

    pub async fn fetch_ongoing_anime_page(
        &self,
        slug: &str,
    ) -> Result<(Vec<OngoingAnimeListItem>, Pagination), ScrapingError> {
        let url = self.page_url("ongoing-anime", slug);
        let html = self.fetch_html(&url).await?;
        let slug_owned = slug.to_string();
        tokio::task::spawn_blocking(move || {
            otakudesu_parser::parse_ongoing_anime_document(&html, &slug_owned)
        })
        .await
        .map_err(|e| ScrapingError::Parse(e.to_string()))?
    }

    pub async fn fetch_latest_anime_page(
        &self,
        slug: &str,
    ) -> Result<(Vec<LatestAnimeItem>, Pagination), ScrapingError> {
        // The site's `/latest-anime/` path was removed (301 → otakudesu.io
        // placeholder). The homepage IS the latest-episodes page (`.venz ul li`
        // with `.thumbz h2.jdlflm`, `.epz`), paginated via WordPress `/page/N/`.
        let url = if slug == "1" {
            format!("{}/", self.base_url())
        } else {
            format!("{}/page/{}/", self.base_url(), urlencoding::encode(slug))
        };
        let html = self.fetch_html(&url).await?;
        let slug_owned = slug.to_string();
        tokio::task::spawn_blocking(move || {
            otakudesu_parser::parse_latest_anime_document(&html, &slug_owned)
        })
        .await
        .map_err(|e| ScrapingError::Parse(e.to_string()))?
    }

    pub async fn fetch_search_anime_page(
        &self,
        slug: &str,
        page: &str,
    ) -> Result<(Vec<SearchAnimeItem>, Pagination), ScrapingError> {
        let url = self.search_url(slug, page);
        let html = self.fetch_html(&url).await?;
        let page_owned = page.to_string();
        tokio::task::spawn_blocking(move || {
            otakudesu_parser::parse_search_anime_document(&html, &page_owned)
        })
        .await
        .map_err(|e| ScrapingError::Parse(e.to_string()))?
    }

    pub async fn fetch_genre_anime_page(
        &self,
        genre_slug: &str,
        page: &str,
    ) -> Result<(Vec<GenreAnimeItem>, Pagination), ScrapingError> {
        let url = self.genre_page_url(genre_slug, page);
        let html = self.fetch_html(&url).await?;
        let page_owned = page.to_string();
        tokio::task::spawn_blocking(move || {
            otakudesu_parser::parse_genre_anime_document(&html, &page_owned)
        })
        .await
        .map_err(|e| ScrapingError::Parse(e.to_string()))?
    }

    pub async fn fetch_anime_full(&self, slug: &str) -> Result<AnimeFullData, ScrapingError> {
        let url = self.full_episode_url(slug);
        let html = self.fetch_html(&url).await?;
        let slug_owned = slug.to_string();
        tokio::task::spawn_blocking(move || {
            otakudesu_parser::parse_anime_full_document(&html, &slug_owned)
        })
        .await
        .map_err(|e| ScrapingError::Parse(e.to_string()))?
    }

    pub async fn fetch_with_proxy_retry(&self, url: &str) -> Result<String, ScrapingError> {
        let mut effective_url = url.to_string();
        let mut portal_checked_origin = None;

        if let Some(portal_origin) = resolve_initial_base_url_from_portal().await {
            portal_checked_origin = Some(portal_origin.clone());
            if is_valid_otakudesu_origin(&effective_url) {
                let rewritten = replace_base_url(&effective_url, &portal_origin);
                if rewritten != effective_url {
                    info!(
                        "[Otakudesu] Cold-start portal {} resolved active URL to {}",
                        OTAKUDESU_PORTAL_URL, rewritten
                    );
                    effective_url = rewritten;
                }
            }
        }

        let primary_origin = origin_of(&effective_url);

        match self.fetch_single_url_with_retry(&effective_url).await {
            Ok((html, final_url)) => {
                if let Some(final_url) = final_url
                    && let Some(new_base) = maybe_update_active_base_url(&final_url)
                {
                    info!(
                        "[Otakudesu] Redirect detected, updated active base URL to {}",
                        new_base
                    );
                }
                Ok(html)
            }
            Err(primary_err) => {
                warn!(
                    "[Otakudesu] Primary URL failed ({}): {}; checking official portal {}",
                    effective_url, primary_err, OTAKUDESU_PORTAL_URL
                );

                let portal_origin = match portal_checked_origin {
                    Some(origin) => Some(origin),
                    None => discover_base_url_from_portal().await,
                };

                if let Some(portal_origin) = portal_origin
                    && !primary_origin
                        .as_deref()
                        .is_some_and(|ex| portal_origin.eq_ignore_ascii_case(ex))
                {
                    let fallback_url = replace_base_url(&effective_url, &portal_origin);
                    info!(
                        "[Otakudesu] Trying official portal mirror URL: {}",
                        fallback_url
                    );

                    match self.fetch_single_url_with_retry(&fallback_url).await {
                        Ok((html, final_url)) => {
                            let new_base = final_url
                                .as_deref()
                                .and_then(maybe_update_active_base_url)
                                .unwrap_or_else(|| {
                                    set_active_base_url(&portal_origin);
                                    portal_origin.clone()
                                });
                            info!(
                                "[Otakudesu] Domain failover succeeded via official portal: active base URL is now {}",
                                new_base
                            );
                            return Ok(html);
                        }
                        Err(err) => {
                            warn!(
                                "[Otakudesu] Official portal mirror URL failed ({}): {}",
                                fallback_url, err
                            );
                            return Err(err);
                        }
                    }
                }

                warn!(
                    "[Otakudesu] Official portal did not provide a different mirror origin; returning primary error"
                );
                Err(primary_err)
            }
        }
    }

    async fn fetch_single_url_with_retry(
        &self,
        url: &str,
    ) -> Result<(String, Option<String>), ScrapingError> {
        let backoff = default_backoff();
        let url_owned = url.to_string();
        let fetch_op = || async {
            info!("Fetching URL: {}", url_owned);
            match fetch_with_proxy(&url_owned).await {
                Ok(response) => {
                    info!("Successfully fetched URL: {}", url_owned);
                    Ok((response.data, response.final_url))
                }
                Err(e) => {
                    warn!("Failed to fetch URL: {}, error: {:?}", url_owned, e);
                    Err(ScrapingError::Http(format!("Proxy fetch failed: {}", e)))
                }
            }
        };
        retry(backoff, retry_all, fetch_op)
            .await
            .map_err(|e| ScrapingError::Http(e.to_string()))
    }
}
