use utoipa::OpenApi;
use utoipa::openapi::path::{ParameterBuilder, ParameterIn};
use utoipa::openapi::schema::{ObjectBuilder, Type};
use utoipa::openapi::{OpenApi as OpenApiDoc, RefOr, Required};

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
        (name = "download", description = "Media download endpoints (21 platforms)"),
        (name = "misc", description = "Miscellaneous utilities (currency, gold, server)"),
        (name = "stalk", description = "User profile stalking (GitHub, YT, Twitter)"),
        (name = "search", description = "Search endpoints (BMKG, prayer times, weather, YouTube, Google)"),
        (name = "tool", description = "Utility tools (WHOIS, IP lookup, URL shortener, tracking, hosting)"),
        (name = "image", description = "Image generation (brat static & animated)"),
        (name = "service", description = "Service metadata (health probe, dashboard)"),
    ),
    paths(
        crate::features::anime::anime_index::anime_index, crate::features::anime::complete_anime_slug::complete_anime_slug, crate::features::anime::detail_slug::detail_slug, crate::features::anime::full_slug::full_slug, crate::features::anime::genre_slug_index::genre_slug_index, crate::features::anime::genre_slug_page::genre_slug_page, crate::features::anime::genres::genres, crate::features::anime::latest_slug::latest_slug, crate::features::anime::ongoing_anime_slug::ongoing_anime_slug, crate::features::anime::search_slug_index::search_slug_index, crate::features::anime::search_slug_page::search_slug_page, crate::features::anime2::complete_anime_slug::complete_anime_slug, crate::features::anime2::detail_slug::detail_slug, crate::features::anime2::filter::filter, crate::features::anime2::genre_list::genre_list, crate::features::anime2::genre_slug_index::genre_slug_index, crate::features::anime2::genre_slug_page::genre_slug_page, crate::features::anime2::index::index, crate::features::anime2::latest_slug::latest_slug, crate::features::anime2::ongoing_anime_slug::ongoing_anime_slug, crate::features::anime2::search_slug_index::search_slug_index, crate::features::anime2::search_slug_page::search_slug_page, crate::features::dashboard::favicon_ico::handler, crate::features::dashboard::favicon_svg::handler, crate::features::dashboard::homepage::handler, crate::features::dashboard::status::handler, crate::features::download::detect_platform::handler, crate::features::download::download_all_in_one::handler, crate::features::download::download_bilibili::handler, crate::features::download::download_dailymotion::handler, crate::features::download::download_danbooru::handler, crate::features::download::download_facebook::handler, crate::features::download::download_gdrive::handler, crate::features::download::download_instagram::handler, crate::features::download::download_mediafire::handler, crate::features::download::download_mega::handler, crate::features::download::download_pinterest::handler, crate::features::download::download_pixeldrain::handler, crate::features::download::download_reddit::handler, crate::features::download::download_soundcloud::handler, crate::features::download::download_spotify::handler, crate::features::download::download_streamable::handler, crate::features::download::download_threads::handler, crate::features::download::download_tiktok::handler, crate::features::download::download_twitter::handler, crate::features::download::download_videy::handler, crate::features::download::download_youtube::handler, crate::features::download::download_youtube_mp3::handler, crate::features::download::serve_merged_file::handler, crate::features::health::health_check, crate::features::image::brat::brat_handler, crate::features::image::brat_animated::brat_animated_handler, crate::features::komik::chapter_slug::chapter_slug, crate::features::komik::detail_slug::detail_slug, crate::features::komik::genre_list::genre_list, crate::features::komik::genre_slug::genre_slug, crate::features::komik::genre_slug_page::genre_slug_page, crate::features::komik::manga_slug::manga_slug, crate::features::komik::manhua_slug::manhua_slug, crate::features::komik::manhwa_slug::manhwa_slug, crate::features::komik::popular_slug::popular_slug, crate::features::komik::search_slug::search_slug, crate::features::komik::search_slug_page::search_slug_page, crate::features::misc::currency_converter::currency_converter_handler, crate::features::misc::harga_emas::harga_emas_handler, crate::features::misc::kurs_bca::kurs_bca_handler, crate::features::misc::server_info::server_info_handler, crate::features::search::bmkg::bmkg_handler, crate::features::search::google::google_handler, crate::features::search::jadwal_sholat::jadwal_sholat_handler, crate::features::search::weather::weather_handler, crate::features::search::yt::yt_handler, crate::features::stalk::github::handler, crate::features::stalk::twitter::handler, crate::features::stalk::youtube::handler, crate::features::tools::cek_resi::cek_resi_handler, crate::features::tools::check_hosting::check_hosting_handler, crate::features::tools::ip_location::ip_location_handler, crate::features::tools::tinyurl::tinyurl_handler, crate::features::tools::whois::whois_handler
    )
)]
struct DocumentMetadata;

pub fn combined() -> OpenApiDoc {
    let mut doc = DocumentMetadata::openapi();
    enrich_parameters(&mut doc);
    doc
}

/// Real example path parameter values keyed by route template and param name.
fn path_param_example(route: &str, param: &str) -> &'static str {
    match (route, param) {
        ("/api/anime/complete_anime/{slug}", "slug")
        | ("/api/anime/latest/{slug}", "slug")
        | ("/api/anime/ongoing_anime/{slug}", "slug")
        | ("/api/anime2/complete_anime/{slug}", "slug")
        | ("/api/anime2/latest/{slug}", "slug")
        | ("/api/anime2/ongoing_anime/{slug}", "slug")
        | ("/api/komik/manga/{slug}", "slug")
        | ("/api/komik/manhua/{slug}", "slug")
        | ("/api/komik/manhwa/{slug}", "slug")
        | ("/api/komik/popular/{slug}", "slug") => "1",
        ("/api/anime/genre/{slug}", "slug")
        | ("/api/anime/genre/{slug}/{page}", "slug")
        | ("/api/anime2/genre/{slug}", "slug")
        | ("/api/anime2/genre/{slug}/{page}", "slug") => "action",
        ("/api/komik/genre/{slug}", "slug") | ("/api/komik/genre/{slug}/{page}", "slug") => {
            "isekai"
        }
        ("/api/anime/detail/{slug}", "slug") => "toaru-anbu-item-sub-indo",
        ("/api/anime/full/{slug}", "slug") => "tani-episode-11-sub-indo",
        ("/api/anime/search/{slug}", "slug") | ("/api/anime/search/{slug}/{page}", "slug") => {
            "naruto"
        }
        ("/api/anime2/search/{slug}", "slug") | ("/api/anime2/search/{slug}/{page}", "slug") => {
            "isekai"
        }
        ("/api/komik/search/{slug}", "slug") | ("/api/komik/search/{slug}/{page}", "slug") => {
            "naruto"
        }
        ("/api/komik/detail/{slug}", "slug") => "komik-one-piece-indo",
        ("/api/komik/chapter/{slug}", "slug") => "one-piece-chapter-1202",
        (_, "page") => "1",
        (_, "slug") => "toaru-anbu-item-sub-indo",
        (_, "filename") => "merged.mp4",
        _ => "example",
    }
}

/// Real example query parameter values keyed by route template and param name.
fn query_param_example(route: &str, param: &str) -> Option<&'static str> {
    match (route, param) {
        ("/api/anime2/filter", "page") => Some("1"),
        ("/api/anime2/filter", "genre") => Some("action"),
        ("/download/detect", "url")
        | ("/download", "url")
        | ("/download/youtube", "url")
        | ("/download/youtube/mp3", "url") => Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
        ("/download/tiktok", "url") => {
            Some("https://www.tiktok.com/@tiktok/video/7106594312292453675")
        }
        ("/download/gdrive", "url") => {
            Some("https://drive.google.com/file/d/1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs/view")
        }
        ("/download/spotify", "url") => {
            Some("https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT")
        }
        ("/download/facebook", "url") => {
            Some("https://www.facebook.com/watch/?v=10153231379946729")
        }
        ("/download/pinterest", "url") => Some("https://www.pinterest.com/pin/603060206360190944/"),
        ("/download/bilibili", "url") => Some("https://www.bilibili.com/video/BV1GJ411x7h7"),
        ("/download/dailymotion", "url") => Some("https://www.dailymotion.com/video/x8e3h5i"),
        ("/download/danbooru", "url") => Some("https://danbooru.donmai.us/posts/1"),
        ("/download/soundcloud", "url") => {
            Some("https://soundcloud.com/rick-astley-official/never-gonna-give-you-up-4")
        }
        ("/download/threads", "url") => Some("https://www.threads.net/@zuck/post/CuVdfj6R63X"),
        ("/download/twitter", "url") => Some("https://x.com/jack/status/20"),
        ("/image/brat", "text") | ("/image/brat/animated", "text") => Some("hello world"),
        ("/misc/currency-converter", "amount") => Some("1"),
        ("/misc/currency-converter", "from") => Some("USD"),
        ("/misc/currency-converter", "to") => Some("IDR"),
        ("/stalk/github", "username") => Some("torvalds"),
        ("/stalk/twitter", "username") => Some("github"),
        ("/stalk/youtube", "username") => Some("@Google"),
        ("/search/google", "query") | ("/search/yt", "query") => Some("rust lang"),
        ("/search/jadwal-sholat", "kota") => Some("jakarta"),
        ("/search/weather", "city") => Some("jakarta"),
        ("/tool/cek-resi", "resi") => Some("JP1234567890"),
        ("/tool/cek-resi", "ekspedisi") => Some("jnt"),
        ("/tool/check-hosting", "domain") | ("/tool/whois", "domain") => Some("google.com"),
        ("/tool/iplocation", "ip") => Some("8.8.8.8"),
        ("/tool/tinyurl", "url") => Some("https://scraper.asepharyana.my.id"),
        _ => None,
    }
}

/// Sample query string per route template for direct clickable links.
fn sample_query(route: &str) -> &'static str {
    match route {
        "/api/anime2/filter" => "?page=1&genre=action",
        "/download/detect" | "/download" | "/download/youtube" | "/download/youtube/mp3" => {
            "?url=https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3DdQw4w9WgXcQ"
        }
        "/download/tiktok" => {
            "?url=https%3A%2F%2Fwww.tiktok.com%2F%40tiktok%2Fvideo%2F7106594312292453675"
        }
        "/download/gdrive" => {
            "?url=https%3A%2F%2Fdrive.google.com%2Ffile%2Fd%2F1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs%2Fview"
        }
        "/download/spotify" => {
            "?url=https%3A%2F%2Fopen.spotify.com%2Ftrack%2F4cOdK2wGLETKBW3PvgPWqT"
        }
        "/download/facebook" => {
            "?url=https%3A%2F%2Fwww.facebook.com%2Fwatch%2F%3Fv%3D10153231379946729"
        }
        "/download/pinterest" => {
            "?url=https%3A%2F%2Fwww.pinterest.com%2Fpin%2F603060206360190944%2F"
        }
        "/download/bilibili" => "?url=https%3A%2F%2Fwww.bilibili.com%2Fvideo%2FBV1GJ411x7h7",
        "/download/dailymotion" => "?url=https%3A%2F%2Fwww.dailymotion.com%2Fvideo%2Fx8e3h5i",
        "/download/danbooru" => "?url=https%3A%2F%2Fdanbooru.donmai.us%2Fposts%2F1",
        "/download/soundcloud" => {
            "?url=https%3A%2F%2Fsoundcloud.com%2Frick-astley-official%2Fnever-gonna-give-you-up-4"
        }
        "/download/threads" => "?url=https%3A%2F%2Fwww.threads.net%2F%40zuck%2Fpost%2FCuVdfj6R63X",
        "/download/twitter" => "?url=https%3A%2F%2Fx.com%2Fjack%2Fstatus%2F20",
        "/image/brat" | "/image/brat/animated" => "?text=hello+world",
        "/misc/currency-converter" => "?amount=1&from=USD&to=IDR",
        "/stalk/github" => "?username=torvalds",
        "/stalk/twitter" => "?username=github",
        "/stalk/youtube" => "?username=@Google",
        "/search/google" | "/search/yt" => "?query=rust+lang",
        "/search/jadwal-sholat" => "?kota=jakarta",
        "/search/weather" => "?city=jakarta",
        "/tool/cek-resi" => "?resi=JP1234567890&ekspedisi=jnt",
        "/tool/check-hosting" | "/tool/whois" => "?domain=google.com",
        "/tool/iplocation" => "?ip=8.8.8.8",
        "/tool/tinyurl" => "?url=https%3A%2F%2Fscraper.asepharyana.my.id",
        _ => "",
    }
}

/// Fill path and query parameters with verified working sample values.
pub fn sample_url(route: &str) -> String {
    let mut out = String::with_capacity(route.len() + 32);
    let mut rest = route;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('}') else {
            out.push_str(&rest[open..]);
            rest = "";
            break;
        };
        let param = &rest[open + 1..open + close];
        out.push_str(path_param_example(route, param));
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out.push_str(sample_query(route));
    out
}

fn path_param_names(route: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = route;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        names.push(&rest[open + 1..open + close]);
        rest = &rest[open + close + 1..];
    }
    names
}

fn enrich_parameters(doc: &mut OpenApiDoc) {
    for (route, item) in &mut doc.paths.paths {
        let path_names = path_param_names(route);
        let ops = [
            item.get.as_mut(),
            item.post.as_mut(),
            item.put.as_mut(),
            item.patch.as_mut(),
            item.delete.as_mut(),
        ];
        for op in ops.into_iter().flatten() {
            let params = op.parameters.get_or_insert_with(Vec::new);

            for existing in params.iter_mut() {
                let RefOr::T(param) = existing else {
                    continue;
                };
                let example = match param.parameter_in {
                    ParameterIn::Path => Some(path_param_example(route, &param.name)),
                    ParameterIn::Query => query_param_example(route, &param.name),
                    _ => None,
                };
                if let Some(val) = example {
                    let json_val = serde_json::Value::String(val.to_string());
                    if let Some(RefOr::T(utoipa::openapi::schema::Schema::Object(obj))) =
                        param.schema.as_mut()
                    {
                        obj.example = Some(json_val.clone());
                        obj.examples = vec![json_val];
                    }
                }
            }

            for name in &path_names {
                let already_present = params.iter().any(|p| {
                    matches!(p, RefOr::T(param) if param.parameter_in == ParameterIn::Path && param.name == *name)
                });
                if already_present {
                    continue;
                }
                let example = path_param_example(route, name);
                let schema = ObjectBuilder::new()
                    .schema_type(Type::String)
                    .examples([serde_json::Value::String(example.to_string())])
                    .build();
                params.push(RefOr::T(
                    ParameterBuilder::new()
                        .name(*name)
                        .parameter_in(ParameterIn::Path)
                        .required(Required::True)
                        .schema(Some(schema))
                        .example(Some(serde_json::Value::String(example.to_string())))
                        .build(),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openapi_enriches_all_komik_path_parameters() {
        let doc = combined();
        for (path, expected_slug) in [
            ("/api/komik/chapter/{slug}", "one-piece-chapter-1202"),
            ("/api/komik/detail/{slug}", "komik-one-piece-indo"),
            ("/api/komik/genre/{slug}", "isekai"),
            ("/api/komik/genre/{slug}/{page}", "isekai"),
            ("/api/komik/manga/{slug}", "1"),
            ("/api/komik/manhua/{slug}", "1"),
            ("/api/komik/manhwa/{slug}", "1"),
            ("/api/komik/popular/{slug}", "1"),
            ("/api/komik/search/{slug}", "naruto"),
            ("/api/komik/search/{slug}/{page}", "naruto"),
        ] {
            let item = doc.paths.paths.get(path);
            assert!(item.is_some(), "missing path {path}");
            let params = item
                .and_then(|i| i.get.as_ref())
                .and_then(|op| op.parameters.as_ref());
            let slug_example = params.and_then(|ps| {
                ps.iter().find_map(|p| match p {
                    RefOr::T(param) if param.name == "slug" => match param.schema.as_ref() {
                        Some(RefOr::T(utoipa::openapi::schema::Schema::Object(obj))) => {
                            obj.examples.first().and_then(|v| v.as_str())
                        }
                        _ => None,
                    },
                    _ => None,
                })
            });
            assert_eq!(
                slug_example,
                Some(expected_slug),
                "wrong example for {path}"
            );
        }
    }
}
