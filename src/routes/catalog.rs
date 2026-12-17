//! Static endpoint catalog shared by telemetry and the dashboard.
//!
//! Each entry is `(method, path, handler module)`. The routes in
//! [`super::api`] mount exactly this list; a parity test keeps them in sync.

pub struct Endpoint {
    pub method: &'static str,
    pub path: &'static str,
    pub module: &'static str,
}

pub const ENDPOINTS: &[Endpoint] = &[
    Endpoint {
        method: "GET",
        path: "/api/anime",
        module: "crate::features::anime::anime_index",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime/complete_anime/{slug}",
        module: "crate::features::anime::complete_anime_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime/detail/{slug}",
        module: "crate::features::anime::detail_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime/full/{slug}",
        module: "crate::features::anime::full_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime/genre/{slug}",
        module: "crate::features::anime::genre_slug_index",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime/genre/{slug}/{page}",
        module: "crate::features::anime::genre_slug_page",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime/genre_list",
        module: "crate::features::anime::genres",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime/latest/{slug}",
        module: "crate::features::anime::latest_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime/ongoing_anime/{slug}",
        module: "crate::features::anime::ongoing_anime_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime/search/{slug}",
        module: "crate::features::anime::search_slug_index",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime/search/{slug}/{page}",
        module: "crate::features::anime::search_slug_page",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2/complete_anime/{slug}",
        module: "crate::features::anime2::complete_anime_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2/detail/{slug}",
        module: "crate::features::anime2::detail_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2/filter",
        module: "crate::features::anime2::filter",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2/genre_list",
        module: "crate::features::anime2::genre_list",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2/genre/{slug}",
        module: "crate::features::anime2::genre_slug_index",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2/genre/{slug}/{page}",
        module: "crate::features::anime2::genre_slug_page",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2",
        module: "crate::features::anime2::index",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2/latest/{slug}",
        module: "crate::features::anime2::latest_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2/ongoing_anime/{slug}",
        module: "crate::features::anime2::ongoing_anime_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2/search/{slug}",
        module: "crate::features::anime2::search_slug_index",
    },
    Endpoint {
        method: "GET",
        path: "/api/anime2/search/{slug}/{page}",
        module: "crate::features::anime2::search_slug_page",
    },
    Endpoint {
        method: "GET",
        path: "/favicon.ico",
        module: "crate::features::dashboard::favicon_ico",
    },
    Endpoint {
        method: "GET",
        path: "/favicon.svg",
        module: "crate::features::dashboard::favicon_svg",
    },
    Endpoint {
        method: "GET",
        path: "/",
        module: "crate::features::dashboard::homepage",
    },
    Endpoint {
        method: "GET",
        path: "/api/status",
        module: "crate::features::dashboard::status",
    },
    Endpoint {
        method: "GET",
        path: "/download/detect",
        module: "crate::features::download::detect_platform",
    },
    Endpoint {
        method: "GET",
        path: "/download",
        module: "crate::features::download::download_all_in_one",
    },
    Endpoint {
        method: "GET",
        path: "/download/bilibili",
        module: "crate::features::download::download_bilibili",
    },
    Endpoint {
        method: "GET",
        path: "/download/dailymotion",
        module: "crate::features::download::download_dailymotion",
    },
    Endpoint {
        method: "GET",
        path: "/download/danbooru",
        module: "crate::features::download::download_danbooru",
    },
    Endpoint {
        method: "GET",
        path: "/download/dood",
        module: "crate::features::download::download_doodstream",
    },
    Endpoint {
        method: "GET",
        path: "/download/facebook",
        module: "crate::features::download::download_facebook",
    },
    Endpoint {
        method: "GET",
        path: "/download/gdrive",
        module: "crate::features::download::download_gdrive",
    },
    Endpoint {
        method: "GET",
        path: "/download/instagram",
        module: "crate::features::download::download_instagram",
    },
    Endpoint {
        method: "GET",
        path: "/download/kraken",
        module: "crate::features::download::download_krakenfiles",
    },
    Endpoint {
        method: "GET",
        path: "/download/mediafire",
        module: "crate::features::download::download_mediafire",
    },
    Endpoint {
        method: "GET",
        path: "/download/mega",
        module: "crate::features::download::download_mega",
    },
    Endpoint {
        method: "GET",
        path: "/download/pinterest",
        module: "crate::features::download::download_pinterest",
    },
    Endpoint {
        method: "GET",
        path: "/download/pixeldrain",
        module: "crate::features::download::download_pixeldrain",
    },
    Endpoint {
        method: "GET",
        path: "/download/reddit",
        module: "crate::features::download::download_reddit",
    },
    Endpoint {
        method: "GET",
        path: "/download/soundcloud",
        module: "crate::features::download::download_soundcloud",
    },
    Endpoint {
        method: "GET",
        path: "/download/spotify",
        module: "crate::features::download::download_spotify",
    },
    Endpoint {
        method: "GET",
        path: "/download/streamable",
        module: "crate::features::download::download_streamable",
    },
    Endpoint {
        method: "GET",
        path: "/download/threads",
        module: "crate::features::download::download_threads",
    },
    Endpoint {
        method: "GET",
        path: "/download/tiktok",
        module: "crate::features::download::download_tiktok",
    },
    Endpoint {
        method: "GET",
        path: "/download/twitter",
        module: "crate::features::download::download_twitter",
    },
    Endpoint {
        method: "GET",
        path: "/download/videy",
        module: "crate::features::download::download_videy",
    },
    Endpoint {
        method: "GET",
        path: "/download/youtube",
        module: "crate::features::download::download_youtube",
    },
    Endpoint {
        method: "GET",
        path: "/download/youtube/mp3",
        module: "crate::features::download::download_youtube_mp3",
    },
    Endpoint {
        method: "GET",
        path: "/file/yt_merge/{filename}",
        module: "crate::features::download::serve_merged_file",
    },
    Endpoint {
        method: "GET",
        path: "/health",
        module: "crate::features::health",
    },
    Endpoint {
        method: "GET",
        path: "/image/brat",
        module: "crate::features::image::brat",
    },
    Endpoint {
        method: "GET",
        path: "/image/brat/animated",
        module: "crate::features::image::brat_animated",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/chapter/{slug}",
        module: "crate::features::komik::chapter_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/detail/{slug}",
        module: "crate::features::komik::detail_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/genre_list",
        module: "crate::features::komik::genre_list",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/genre/{slug}",
        module: "crate::features::komik::genre_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/genre/{slug}/{page}",
        module: "crate::features::komik::genre_slug_page",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/manga/{slug}",
        module: "crate::features::komik::manga_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/manhua/{slug}",
        module: "crate::features::komik::manhua_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/manhwa/{slug}",
        module: "crate::features::komik::manhwa_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/popular/{slug}",
        module: "crate::features::komik::popular_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/search/{slug}",
        module: "crate::features::komik::search_slug",
    },
    Endpoint {
        method: "GET",
        path: "/api/komik/search/{slug}/{page}",
        module: "crate::features::komik::search_slug_page",
    },
    Endpoint {
        method: "GET",
        path: "/misc/currency-converter",
        module: "crate::features::misc::currency_converter",
    },
    Endpoint {
        method: "GET",
        path: "/misc/harga-emas",
        module: "crate::features::misc::harga_emas",
    },
    Endpoint {
        method: "GET",
        path: "/misc/kurs-bca",
        module: "crate::features::misc::kurs_bca",
    },
    Endpoint {
        method: "GET",
        path: "/misc/server-info",
        module: "crate::features::misc::server_info",
    },
    Endpoint {
        method: "GET",
        path: "/search/bmkg",
        module: "crate::features::search::bmkg",
    },
    Endpoint {
        method: "GET",
        path: "/search/google",
        module: "crate::features::search::google",
    },
    Endpoint {
        method: "GET",
        path: "/search/jadwal-sholat",
        module: "crate::features::search::jadwal_sholat",
    },
    Endpoint {
        method: "GET",
        path: "/search/weather",
        module: "crate::features::search::weather",
    },
    Endpoint {
        method: "GET",
        path: "/search/yt",
        module: "crate::features::search::yt",
    },
    Endpoint {
        method: "GET",
        path: "/stalk/github",
        module: "crate::features::stalk::github",
    },
    Endpoint {
        method: "GET",
        path: "/stalk/twitter",
        module: "crate::features::stalk::twitter",
    },
    Endpoint {
        method: "GET",
        path: "/stalk/youtube",
        module: "crate::features::stalk::youtube",
    },
    Endpoint {
        method: "GET",
        path: "/tool/cek-resi",
        module: "crate::features::tools::cek_resi",
    },
    Endpoint {
        method: "GET",
        path: "/tool/check-hosting",
        module: "crate::features::tools::check_hosting",
    },
    Endpoint {
        method: "GET",
        path: "/tool/hargapangan",
        module: "crate::features::tools::hargapangan",
    },
    Endpoint {
        method: "GET",
        path: "/tool/iplocation",
        module: "crate::features::tools::ip_location",
    },
    Endpoint {
        method: "GET",
        path: "/tool/tinyurl",
        module: "crate::features::tools::tinyurl",
    },
    Endpoint {
        method: "GET",
        path: "/tool/whois",
        module: "crate::features::tools::whois",
    },
];
