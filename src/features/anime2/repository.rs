//! Alqanime (Anime2) scraping repository.
use tracing::warn;

use crate::core::error::ScrapingError;
use crate::core::listing_card::{
    CompleteAnimeItem, FilterAnimeItem, Genre, GenreAnimeItem, LatestAnimeItem, OngoingAnimeItem,
    OngoingAnimeItemWithScore, SearchAnimeItem,
};
use crate::core::pagination::{Pagination, PaginationWithStringPages};
use crate::core::scraping::proxy_fetch::fetch_with_proxy;
use crate::features::anime2::model_alqanime::AlqDetailData;
use crate::features::anime2::parser as alqanime_parser;

const BASE_URL: &str = "https://alqanime.si";

fn is_upstream_not_found(err: &ScrapingError) -> bool {
    match err {
        ScrapingError::Http(msg) => msg.contains("status 404"),
        _ => false,
    }
}

fn normalize_detail_slug(slug: &str) -> String {
    let lowered = slug.trim().to_ascii_lowercase();
    lowered
        .strip_suffix("-sub-indo")
        .unwrap_or(&lowered)
        .trim_matches('-')
        .to_string()
}

fn select_best_slug_match(cleaned_slug: &str, results: &[SearchAnimeItem]) -> Option<String> {
    let query_tokens: Vec<&str> = cleaned_slug.split('-').filter(|t| !t.is_empty()).collect();
    if query_tokens.is_empty() {
        return None;
    }

    if let Some(exact) = results
        .iter()
        .find(|item| item.slug.eq_ignore_ascii_case(cleaned_slug))
    {
        return Some(exact.slug.clone());
    }

    results
        .iter()
        .filter_map(|item| {
            let candidate_tokens: Vec<String> = item
                .slug
                .split('-')
                .filter(|t| !t.is_empty())
                .map(|t| t.to_ascii_lowercase())
                .collect();
            let all_present = query_tokens
                .iter()
                .all(|qt| candidate_tokens.iter().any(|ct| ct == qt));
            all_present.then(|| {
                let extra = candidate_tokens.len().saturating_sub(query_tokens.len());
                (extra, &item.slug)
            })
        })
        .min_by_key(|(extra, _)| *extra)
        .map(|(_, slug)| slug.clone())
}

pub struct AlqanimeRepository;

impl AlqanimeRepository {
    pub fn new() -> Self {
        Self
    }

    pub fn index_ongoing_url(&self) -> String {
        format!("{}/anime/?status=ongoing&type=&order=update", BASE_URL)
    }

    pub fn index_complete_url(&self) -> String {
        format!("{}/anime/?status=completed&type=&order=update", BASE_URL)
    }

    pub fn genre_list_url(&self) -> String {
        format!("{}/anime/", BASE_URL)
    }

    pub fn filter_url(&self, page: u32, order: &str) -> String {
        if page > 1 {
            format!("{}/anime/page/{}/?order={}", BASE_URL, page, order)
        } else {
            format!("{}/anime/?order={}", BASE_URL, order)
        }
    }

    pub fn detail_url(&self, slug: &str) -> String {
        format!("{}/anime/{}/", BASE_URL, slug)
    }

    pub fn genre_page_url(&self, genre_slug: &str, page: u32) -> String {
        if page > 1 {
            format!(
                "{}/anime/page/{}/?genre[]={}&order=update",
                BASE_URL, page, genre_slug
            )
        } else {
            format!("{}/anime/?genre[]={}&order=update", BASE_URL, genre_slug)
        }
    }

    pub fn search_url(&self, query: &str, page: u32) -> String {
        let encoded = urlencoding::encode(query);
        if page == 1 {
            format!("{}/?s={}", BASE_URL, encoded)
        } else {
            format!("{}/page/{}/?s={}", BASE_URL, page, encoded)
        }
    }

    pub fn latest_url(&self, page: u32) -> String {
        format!(
            "{}/anime/page/{}/?status=&type=&order=latest",
            BASE_URL, page
        )
    }

    pub fn ongoing_url(&self, page: u32) -> String {
        format!(
            "{}/anime/page/{}/?status=ongoing&type=&order=update",
            BASE_URL, page
        )
    }

    pub fn complete_url(&self, page: u32) -> String {
        format!(
            "{}/anime/page/{}/?status=completed&order=update",
            BASE_URL, page
        )
    }
}

impl Default for AlqanimeRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl AlqanimeRepository {
    pub async fn fetch_html(&self, url: &str) -> Result<String, ScrapingError> {
        let response = fetch_with_proxy(url)
            .await
            .map_err(|e| ScrapingError::Http(format!("Alqanime fetch failed: {}", e)))?;
        if response.data.trim().is_empty() {
            warn!("Alqanime fetch returned empty body for {}", url);
        }
        Ok(response.data)
    }
}

impl AlqanimeRepository {
    pub async fn fetch_index_ongoing(&self) -> Result<Vec<OngoingAnimeItem>, ScrapingError> {
        let html = self.fetch_html(&self.index_ongoing_url()).await?;
        AlqanimeRepository::parse_blocking(move || alqanime_parser::parse_ongoing_anime(&html))
            .await
    }

    pub async fn fetch_index_complete(&self) -> Result<Vec<CompleteAnimeItem>, ScrapingError> {
        let html = self.fetch_html(&self.index_complete_url()).await?;
        AlqanimeRepository::parse_blocking(move || alqanime_parser::parse_complete_anime(&html))
            .await
    }

    pub async fn fetch_genres(&self) -> Result<Vec<Genre>, ScrapingError> {
        let html = self.fetch_html(&self.genre_list_url()).await?;
        AlqanimeRepository::parse_blocking(move || alqanime_parser::parse_genres(&html)).await
    }

    pub async fn fetch_filter(
        &self,
        page: u32,
        genre: &str,
        status: &str,
        anime_type: &str,
        order: &str,
    ) -> Result<(Vec<FilterAnimeItem>, Pagination), ScrapingError> {
        // The filter route composes its own query string on top of the base URL.
        let mut url = self.filter_url(page, order);
        for (key, value) in [("genre[]", genre), ("status", status), ("type", anime_type)] {
            for part in value.split(',') {
                let part = part.trim();
                if !part.is_empty() {
                    url.push_str(&format!("&{}={}", key, part));
                }
            }
        }
        let html = self.fetch_html(&url).await?;
        AlqanimeRepository::parse_blocking(move || alqanime_parser::parse_filter_page(&html, page))
            .await
    }

    pub async fn fetch_detail(&self, slug: &str) -> Result<AlqDetailData, ScrapingError> {
        let html = match self.fetch_html(&self.detail_url(slug)).await {
            Ok(html) => html,
            Err(err) if is_upstream_not_found(&err) => {
                let Some(resolved) = self.resolve_detail_slug(slug).await? else {
                    return Err(ScrapingError::EmptyResponse);
                };
                if resolved == slug {
                    return Err(ScrapingError::EmptyResponse);
                }
                self.fetch_html(&self.detail_url(&resolved)).await?
            }
            Err(err) => return Err(err),
        };
        AlqanimeRepository::parse_blocking(move || alqanime_parser::parse_anime_detail(&html)).await
    }

    async fn resolve_detail_slug(&self, slug: &str) -> Result<Option<String>, ScrapingError> {
        let cleaned = normalize_detail_slug(slug);
        if cleaned.is_empty() {
            return Ok(None);
        }
        let query = cleaned.replace('-', " ");
        let (results, _) = self.fetch_search_page(&query, 1).await?;
        Ok(select_best_slug_match(&cleaned, &results))
    }

    pub async fn fetch_genre_page(
        &self,
        genre_slug: &str,
        page: u32,
    ) -> Result<(Vec<GenreAnimeItem>, Pagination), ScrapingError> {
        let html = self
            .fetch_html(&self.genre_page_url(genre_slug, page))
            .await?;
        AlqanimeRepository::parse_blocking(move || alqanime_parser::parse_genre_page(&html, page))
            .await
    }

    pub async fn fetch_search_page(
        &self,
        query: &str,
        page: u32,
    ) -> Result<(Vec<SearchAnimeItem>, PaginationWithStringPages), ScrapingError> {
        let html = self.fetch_html(&self.search_url(query, page)).await?;
        AlqanimeRepository::parse_blocking(move || alqanime_parser::parse_search_page(&html, page))
            .await
    }

    pub async fn fetch_latest_page(
        &self,
        page: u32,
    ) -> Result<(Vec<LatestAnimeItem>, Pagination), ScrapingError> {
        let html = self.fetch_html(&self.latest_url(page)).await?;
        AlqanimeRepository::parse_blocking(move || alqanime_parser::parse_latest_page(&html, page))
            .await
    }

    pub async fn fetch_ongoing_page(
        &self,
        page: u32,
    ) -> Result<(Vec<OngoingAnimeItemWithScore>, Pagination), ScrapingError> {
        let html = self.fetch_html(&self.ongoing_url(page)).await?;
        AlqanimeRepository::parse_blocking(move || alqanime_parser::parse_ongoing_page(&html, page))
            .await
    }

    pub async fn fetch_complete_page(
        &self,
        page: u32,
    ) -> Result<(Vec<CompleteAnimeItem>, Pagination), ScrapingError> {
        let html = self.fetch_html(&self.complete_url(page)).await?;
        AlqanimeRepository::parse_blocking(move || {
            alqanime_parser::parse_complete_page(&html, page)
        })
        .await
    }

    /// Resolves the direct download link for one episode page.
    ///
    /// Takes the episode's own page URL, not a series slug: the episode list
    /// carries one URL per episode and each holds its own download target.
    pub async fn fetch_episode_download(&self, episode_url: &str) -> Result<String, ScrapingError> {
        let html = self.fetch_html(episode_url).await?;
        let link = AlqanimeRepository::parse_blocking(move || {
            alqanime_parser::parse_episode_download(&html)
        })
        .await?;
        link.ok_or(ScrapingError::EmptyResponse)
    }
}

impl AlqanimeRepository {
    /// Run a parser off the async runtime and flatten the join error.
    pub async fn parse_blocking<T, F>(parse: F) -> Result<T, ScrapingError>
    where
        T: Send + 'static,
        F: FnOnce() -> Result<T, ScrapingError> + Send + 'static,
    {
        tokio::task::spawn_blocking(parse)
            .await
            .map_err(|e| ScrapingError::Parse(e.to_string()))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search_item(slug: &str) -> SearchAnimeItem {
        SearchAnimeItem {
            title: slug.to_string(),
            slug: slug.to_string(),
            poster: String::new(),
            episode: String::new(),
            anime_url: String::new(),
            genres: Vec::new(),
            status: String::new(),
            rating: String::new(),
            description: String::new(),
            r#type: String::new(),
            season: String::new(),
        }
    }

    #[test]
    fn normalizes_sub_indo_suffix() {
        assert_eq!(
            normalize_detail_slug("toaru-anbu-item-sub-indo"),
            "toaru-anbu-item"
        );
        assert_eq!(
            normalize_detail_slug("toaru-anbu-no-item"),
            "toaru-anbu-no-item"
        );
    }

    #[test]
    fn detects_upstream_404_errors() {
        let direct_404 = ScrapingError::Http(
            "Alqanime fetch failed: Fetch failed with status 404 Not Found for https://alqanime.si/anime/foo/".into(),
        );
        let relay_404 = ScrapingError::Http(
            "Alqanime fetch failed: fastvpnrelay failed (region api: region API origin returned status 404; https proxy: Fetch failed with status 404 Not Found for x)".into(),
        );
        let server_500 = ScrapingError::Http("Fetch failed with status 500".into());

        assert!(is_upstream_not_found(&direct_404));
        assert!(is_upstream_not_found(&relay_404));
        assert!(!is_upstream_not_found(&server_500));
    }

    #[test]
    fn selects_best_slug_match_preferring_fewest_extra_tokens() {
        let results = vec![
            search_item("toaru-anbu-no-item-season-2"),
            search_item("toaru-anbu-no-item"),
        ];
        assert_eq!(
            select_best_slug_match("toaru-anbu-item", &results).as_deref(),
            Some("toaru-anbu-no-item")
        );

        let unrelated = vec![search_item("naruto-shippuden")];
        assert_eq!(select_best_slug_match("toaru-anbu-item", &unrelated), None);
    }
}
