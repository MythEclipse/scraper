use utoipa::OpenApi;

/// The one merged document the router serves at `/api-docs/openapi.json`.
///
/// Every path and schema comes from the handler files' `#[utoipa::path]`
/// metadata; this is the only place document-level metadata (title, tags) is
/// added.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Scraper API",
        version = "1.0.0",
        description = "High-performance scraping and CDN microservice"
    ),
    tags(
        (name = "anime", description = "Anime endpoints"),
        (name = "anime2", description = "Anime2 endpoints"),
        (name = "komik", description = "Komik endpoints"),
        (name = "download", description = "Media download endpoints (23 platforms)"),
        (name = "misc", description = "Miscellaneous utilities (currency, gold, server)"),
        (name = "stalk", description = "User profile stalking (GitHub, YT, Twitter)"),
        (name = "search", description = "Search endpoints (BMKG, prayer times, weather, YouTube, Google)"),
        (name = "tool", description = "Utility tools (WHOIS, IP lookup, URL shortener, tracking, hosting)"),
        (name = "image", description = "Image generation (brat static & animated)"),
        (name = "service", description = "Service metadata (health probe, dashboard)"),
    ),
    paths(
        crate::features::anime::anime_index::anime_index, crate::features::anime::complete_anime_slug::complete_anime_slug, crate::features::anime::detail_slug::detail_slug, crate::features::anime::full_slug::full_slug, crate::features::anime::genre_slug_index::genre_slug_index, crate::features::anime::genre_slug_page::genre_slug_page, crate::features::anime::genres::genres, crate::features::anime::latest_slug::latest_slug, crate::features::anime::ongoing_anime_slug::ongoing_anime_slug, crate::features::anime::search_slug_index::search_slug_index, crate::features::anime::search_slug_page::search_slug_page, crate::features::anime2::complete_anime_slug::complete_anime_slug, crate::features::anime2::detail_slug::detail_slug, crate::features::anime2::filter::filter, crate::features::anime2::genre_list::genre_list, crate::features::anime2::genre_slug_index::genre_slug_index, crate::features::anime2::genre_slug_page::genre_slug_page, crate::features::anime2::index::index, crate::features::anime2::latest_slug::latest_slug, crate::features::anime2::ongoing_anime_slug::ongoing_anime_slug, crate::features::anime2::search_slug_index::search_slug_index, crate::features::anime2::search_slug_page::search_slug_page, crate::features::dashboard::favicon_ico::handler, crate::features::dashboard::favicon_svg::handler, crate::features::dashboard::homepage::handler, crate::features::dashboard::status::handler, crate::features::download::detect_platform::handler, crate::features::download::download_all_in_one::handler, crate::features::download::download_bilibili::handler, crate::features::download::download_dailymotion::handler, crate::features::download::download_danbooru::handler, crate::features::download::download_doodstream::handler, crate::features::download::download_facebook::handler, crate::features::download::download_gdrive::handler, crate::features::download::download_instagram::handler, crate::features::download::download_krakenfiles::handler, crate::features::download::download_mediafire::handler, crate::features::download::download_mega::handler, crate::features::download::download_pinterest::handler, crate::features::download::download_pixeldrain::handler, crate::features::download::download_reddit::handler, crate::features::download::download_soundcloud::handler, crate::features::download::download_spotify::handler, crate::features::download::download_streamable::handler, crate::features::download::download_threads::handler, crate::features::download::download_tiktok::handler, crate::features::download::download_twitter::handler, crate::features::download::download_videy::handler, crate::features::download::download_youtube::handler, crate::features::download::download_youtube_mp3::handler, crate::features::download::serve_merged_file::handler, crate::features::health::health_check, crate::features::image::brat::brat_handler, crate::features::image::brat_animated::brat_animated_handler, crate::features::komik::chapter_slug::chapter_slug, crate::features::komik::detail_slug::detail_slug, crate::features::komik::genre_list::genre_list, crate::features::komik::genre_slug::genre_slug, crate::features::komik::genre_slug_page::genre_slug_page, crate::features::komik::manga_slug::manga_slug, crate::features::komik::manhua_slug::manhua_slug, crate::features::komik::manhwa_slug::manhwa_slug, crate::features::komik::popular_slug::popular_slug, crate::features::komik::search_slug::search_slug, crate::features::komik::search_slug_page::search_slug_page, crate::features::misc::currency_converter::currency_converter_handler, crate::features::misc::harga_emas::harga_emas_handler, crate::features::misc::kurs_bca::kurs_bca_handler, crate::features::misc::server_info::server_info_handler, crate::features::search::bmkg::bmkg_handler, crate::features::search::google::google_handler, crate::features::search::jadwal_sholat::jadwal_sholat_handler, crate::features::search::weather::weather_handler, crate::features::search::yt::yt_handler, crate::features::stalk::github::handler, crate::features::stalk::twitter::handler, crate::features::stalk::youtube::handler, crate::features::tools::cek_resi::cek_resi_handler, crate::features::tools::check_hosting::check_hosting_handler, crate::features::tools::hargapangan::hargapangan_handler, crate::features::tools::ip_location::ip_location_handler, crate::features::tools::tinyurl::tinyurl_handler, crate::features::tools::whois::whois_handler
    )
)]
struct DocumentMetadata;

pub fn combined() -> utoipa::openapi::OpenApi {
    DocumentMetadata::openapi()
}
