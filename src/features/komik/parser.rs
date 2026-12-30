use crate::core::error::ScrapingError;
use crate::core::pagination::Pagination;
use crate::core::scraping::parsing_utils::parse_html;
use crate::core::scraping::parsing_utils::{
    attr, attr_from, attr_from_or, selector, text, text_from_or,
};
use crate::core::scraping::pattern::CachedPattern;
use crate::core::text::contains_ignore_ascii_case;
use crate::features::komik::model::{Chapter, ChapterData, DetailData, KomikGenre, KomikItem};
use rayon::prelude::*;
use regex::Regex;
use tracing::info;

static TD_LAST_SELECTOR: CachedPattern<scraper::Selector> = CachedPattern::new("td:last-child");
static TITLE_SELECTOR: CachedPattern<scraper::Selector> =
    CachedPattern::new("div#Judul h1 span[itemprop=\"name\"]");
static H1_SELECTOR: CachedPattern<scraper::Selector> = CachedPattern::new("h1");
static TITLE_TAG_SELECTOR: CachedPattern<scraper::Selector> = CachedPattern::new("title");
static INFO_ROW_SELECTOR: CachedPattern<scraper::Selector> =
    CachedPattern::new("table.inftable tr");
static POSTER_SELECTOR: CachedPattern<scraper::Selector> =
    CachedPattern::new("section#Informasi .ims img");
static DESC_SELECTOR: CachedPattern<scraper::Selector> = CachedPattern::new("p.desc");
static CHAPTER_LIST_SELECTOR: CachedPattern<scraper::Selector> =
    CachedPattern::new("#Daftar_Chapter tr, tbody#daftarChapter tr, li.chapter-row");
static DATE_LINK_SELECTOR: CachedPattern<scraper::Selector> =
    CachedPattern::new("td.tanggalseries, .tanggalseries, time");
static JUDUL2_SELECTOR: CachedPattern<scraper::Selector> = CachedPattern::new("div.judul2");
static GENRE_SELECTOR: CachedPattern<scraper::Selector> = CachedPattern::new("ul.genre li a");
static CHAPTER_LINK_SELECTOR: CachedPattern<scraper::Selector> =
    CachedPattern::new("td.judulseries a, a[href*='chapter-']");
static CHAPTER_TITLE_REGEX: CachedPattern<Regex> =
    CachedPattern::new(r"(?i)(?:chapter|ch\.?)\s*([\d\.]+)");
static CHAPTER_NUMBER_REGEX: CachedPattern<Regex> = CachedPattern::new(r"([\d\.]+)");
/// `/genre/<slug>` inside a genre link.
static GENRE_SLUG_REGEX: CachedPattern<Regex> = CachedPattern::new(r"/genre/([^/]+)");
/// Trailing path segment of a URL.
static SLUG_TAIL_REGEX: CachedPattern<Regex> = CachedPattern::new(r"/([^/]+)/?$");

pub fn parse_genres(html: &str) -> Result<Vec<KomikGenre>, ScrapingError> {
    let document = parse_html(html);
    let mut genres = Vec::new();

    let genre_selector = selector("#Genre .ls3, section#Genre .ls3, .ls3")
        .ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let genre_name_selector =
        selector(".ls3p h4, h4").ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let genre_link_selector =
        selector("a[href*='/genre/']").ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let slug_regex = GENRE_SLUG_REGEX.get()?;

    for element in document.select(&genre_selector) {
        let name = text_from_or(&element, &genre_name_selector, "");
        let href = attr_from(&element, &genre_link_selector, "href").unwrap_or_default();

        let slug = slug_regex
            .captures(&href)
            .and_then(|cap| cap.get(1))
            .map(|m| m.as_str())
            .unwrap_or("")
            .to_string();

        if !name.is_empty() && !slug.is_empty() {
            genres.push(KomikGenre {
                name,
                slug,
                count: None,
            });
        }
    }

    if genres.is_empty() {
        let mut seen = std::collections::HashSet::new();
        for link in document.select(&genre_link_selector) {
            let href = attr(&link, "href").unwrap_or_default();
            let slug = slug_regex
                .captures(&href)
                .and_then(|cap| cap.get(1))
                .map(|m| m.as_str().trim().to_string())
                .unwrap_or_default();
            let name = clean_text(text(&link));
            if slug.is_empty()
                || name.is_empty()
                || name.to_ascii_lowercase().starts_with("lihat semua")
                || !seen.insert(slug.clone())
            {
                continue;
            }
            genres.push(KomikGenre {
                name,
                slug,
                count: None,
            });
        }
    }

    info!("Parsed {} genres", genres.len());
    Ok(genres)
}

pub fn parse_komik_chapter_document(
    html: &str,
    chapter_url: &str,
) -> Result<ChapterData, ScrapingError> {
    let document = parse_html(html);
    let _start_time = std::time::Instant::now();
    info!("Starting to parse komik chapter document");

    let title_selector =
        selector("title").ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let prev_chapter_selector = selector(
        "a[aria-label='Prev'][href*='chapter'], .nxpr a:not(.rl):not([href*='#Chapter']), .chprev a, a.prev",
    )
    .ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let next_chapter_selector = selector(
        "a[aria-label='Next'][href*='chapter'], .nxpr a.rl, .nxpr a.next, .chnext a, a.next",
    )
    .ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let image_selector =
        selector("#Baca_Komik img, img.klazy.ww, img[src^='https://img.mangaku.']")
            .ok_or(ScrapingError::Parse("Selector error".to_string()))?;

    let title = document
        .select(&title_selector)
        .next()
        .map(|e| {
            let full_title = text(&e);
            if let Some(start) = full_title.find("Komik ") {
                if let Some(end) = full_title.find(" - Komiku") {
                    full_title[start + 6..end].trim().to_string()
                } else {
                    full_title
                }
            } else {
                full_title
            }
        })
        .unwrap_or_default();

    let next_chapter_id = document
        .select(&next_chapter_selector)
        .next()
        .and_then(|e| attr(&e, "href"))
        .map(|href| {
            href.trim_end_matches('/')
                .split('/')
                .rfind(|s| !s.is_empty())
                .unwrap_or("")
                .to_string()
        })
        .unwrap_or_default();

    fn get_previous_chapter_id(chapter_url: &str) -> String {
        const CHAPTER_PATTERN: &str = "chapter-";

        if let Some(pattern_pos) = chapter_url.rfind(CHAPTER_PATTERN) {
            let prefix = &chapter_url[0..pattern_pos];
            let suffix = &chapter_url[pattern_pos + CHAPTER_PATTERN.len()..];

            let chapter_num = suffix
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>();

            if let Ok(num) = chapter_num.parse::<u32>() {
                let prev_num = num.saturating_sub(1);

                let formatted_num = if chapter_num.starts_with('0') {
                    format!("{:0width$}", prev_num, width = chapter_num.len())
                } else {
                    prev_num.to_string()
                };

                return format!("{}{}{}", prefix, CHAPTER_PATTERN, formatted_num);
            }
        }

        String::new()
    }

    let prev_chapter_id_from_url = get_previous_chapter_id(chapter_url);
    let prev_chapter_id = if !prev_chapter_id_from_url.is_empty() {
        prev_chapter_id_from_url
    } else {
        document
            .select(&prev_chapter_selector)
            .next()
            .and_then(|e| attr(&e, "href"))
            .map(|href| {
                href.trim_end_matches('/')
                    .split('/')
                    .rfind(|s| !s.is_empty())
                    .unwrap_or("")
                    .to_string()
            })
            .unwrap_or_default()
    };

    fn get_list_chapter_from_url(chapter_url: &str) -> String {
        if let Some(pos) = chapter_url.rfind("-chapter-") {
            chapter_url[..pos].to_string()
        } else {
            chapter_url.to_string()
        }
    }

    let list_chapter = get_list_chapter_from_url(chapter_url);

    let mut images = Vec::new();
    let forbidden_images = [
        "https://flagcdn.com/32x24/jp.png",
        "https://flagcdn.com/32x24/kr.png",
        "https://flagcdn.com/32x24/cn.png",
        "https://www.gstatic.com/firebasejs/ui/2.0.0/images/auth/google.svg",
        "https://www.gravatar.com/avatar/?d=mp&s=80",
        "/asset/img/komikuplus2.jpg",
        "https://komiku.org/asset/img/Loading.gif",
    ];
    for el in document.select(&image_selector) {
        if let Some(src) = attr(&el, "src")
            .or_else(|| attr(&el, "data-src"))
            .or_else(|| attr(&el, "data-lazy-src"))
            .or_else(|| {
                attr(&el, "srcset").and_then(|s| s.split_whitespace().next().map(|s| s.to_string()))
            })
            && !forbidden_images.contains(&src.as_str())
        {
            images.push(src);
        }
    }

    Ok(ChapterData {
        title,
        next_chapter_id,
        prev_chapter_id,
        list_chapter,
        images,
    })
}

fn clean_text(text: String) -> String {
    // Replaces and trims in place: the old form allocated a second String for
    // the `replace` and a third for the `trim().to_string()`.
    let mut out = if text.contains(['\n', '\t']) {
        text.replace(['\n', '\t'], " ")
    } else {
        text
    };
    let start = out.len() - out.trim_start().len();
    if start > 0 {
        out.drain(..start);
    }
    let end = out.trim_end().len();
    out.truncate(end);
    out
}

fn extract_value_after_keyword(full_text: &str, keywords: &[&str], default_index: usize) -> String {
    let lower_text = full_text.to_lowercase();
    // Two passes — every `keyword:` before any `keyword ` — so the lookup order
    // is exactly what the old `format!("{keyword}:")` / `format!("{keyword} ")`
    // pair did, without allocating a String per keyword per row.
    for separator in *b": " {
        for keyword in keywords {
            let mut from = 0;
            while let Some(relative) = lower_text[from..].find(keyword) {
                let after = from + relative + keyword.len();
                if lower_text.as_bytes().get(after) == Some(&separator) {
                    return clean_text(full_text[after + 1..].to_string());
                }
                from = after;
            }
        }
    }
    if let Some(colon_pos) = full_text.find(':') {
        return clean_text(full_text[colon_pos + 1..].to_string());
    }
    clean_text(full_text[default_index..].to_string())
}

fn find_table_row_with_text<'a>(
    info_rows: &[scraper::ElementRef<'a>],
    text_fragments: &[&str],
) -> Option<String> {
    let lower_text_fragments: Vec<String> =
        text_fragments.iter().map(|&s| s.to_lowercase()).collect();
    let td_last_selector = TD_LAST_SELECTOR.get().ok()?;

    info_rows
        .iter()
        .find(|row| {
            let row_text = text(row).to_lowercase();
            lower_text_fragments
                .iter()
                .any(|fragment| row_text.contains(fragment))
        })
        .and_then(|row| {
            text_from_or(row, td_last_selector, "")
                .trim()
                .to_string()
                .into()
        })
}

pub fn parse_komik_detail_document(html: &str) -> Result<DetailData, ScrapingError> {
    let start_time = std::time::Instant::now();
    info!("Starting to parse komik detail document");

    let document = parse_html(html);

    let title_selector = TITLE_SELECTOR.get()?;
    let h1_selector = H1_SELECTOR.get()?;
    let title_tag_selector = TITLE_TAG_SELECTOR.get()?;
    let info_row_selector = INFO_ROW_SELECTOR.get()?;
    let poster_selector = POSTER_SELECTOR.get()?;
    let desc_selector = DESC_SELECTOR.get()?;
    let chapter_list_selector = CHAPTER_LIST_SELECTOR.get()?;
    let date_link_selector = DATE_LINK_SELECTOR.get()?;
    let judul2_selector = JUDUL2_SELECTOR.get()?;
    let genre_selector = GENRE_SELECTOR.get()?;
    let chapter_link_selector = CHAPTER_LINK_SELECTOR.get()?;

    let title = document
        .select(title_selector)
        .next()
        .map(|e| {
            let text = clean_text(text(&e));
            text.replace("Komik ", "")
                .replace("Manga ", "")
                .replace("Manhua ", "")
                .replace("Manhwa ", "")
                .trim()
                .to_string()
        })
        .or_else(|| {
            document
                .select(h1_selector)
                .next()
                .map(|e| clean_text(text(&e)))
        })
        .or_else(|| {
            document.select(title_tag_selector).next().map(|e| {
                let text = clean_text(text(&e));
                if text.contains("Komik ") {
                    text.replace("Komik ", "").trim().to_string()
                } else {
                    text.trim().to_string()
                }
            })
        })
        .unwrap_or_default();

    let info_rows_vec: Vec<scraper::ElementRef> = document.select(info_row_selector).collect();
    let info_rows = &info_rows_vec[..];

    let status = info_rows
        .iter()
        .find_map(|&row| {
            let full_text = text(&row);
            if contains_ignore_ascii_case(&full_text, "status") {
                Some(
                    extract_value_after_keyword(&full_text, &["status"], 0)
                        .replace("Status", "")
                        .replace("Jenis Komik", "")
                        .replace("Type", "")
                        .trim()
                        .to_string(),
                )
            } else {
                None
            }
        })
        .unwrap_or_default();

    let r#type = info_rows
        .iter()
        .find_map(|&row| {
            let full_text = text(&row);
            if contains_ignore_ascii_case(&full_text, "jenis komik")
                || contains_ignore_ascii_case(&full_text, "type")
            {
                Some(
                    extract_value_after_keyword(&full_text, &["jenis komik", "type"], 0)
                        .replace("Jenis Komik", "")
                        .replace("Type", "")
                        .trim()
                        .to_string(),
                )
            } else {
                None
            }
        })
        .unwrap_or_default();

    let author = info_rows
        .iter()
        .find_map(|&row| {
            let full_text = text(&row);
            if contains_ignore_ascii_case(&full_text, "pengarang")
                || contains_ignore_ascii_case(&full_text, "author")
                || contains_ignore_ascii_case(&full_text, "artist")
            {
                Some(
                    extract_value_after_keyword(&full_text, &["pengarang", "author", "artist"], 0)
                        .replace("Pengarang", "")
                        .replace("Author", "")
                        .replace("pengarang", "")
                        .replace("author", "")
                        .replace("Artist", "")
                        .replace("artist", "")
                        .trim()
                        .to_string(),
                )
            } else {
                None
            }
        })
        .unwrap_or_default();

    let poster = document
        .select(poster_selector)
        .next()
        .and_then(|e| attr(&e, "src"))
        .or_else(|| {
            selector("meta[property=\"og:image\"]")
                .and_then(|sel| document.select(&sel).next())
                .and_then(|e| attr(&e, "content"))
        })
        .map(|s| s.split('?').next().unwrap_or(&s).to_string())
        .unwrap_or_default();

    let mut description = document
        .select(desc_selector)
        .map(|e| clean_text(text(&e)))
        .filter(|t| t.len() > 50)
        .collect::<Vec<String>>()
        .join("\n")
        .trim()
        .to_string();
    if description.is_empty() {
        description = selector("meta[name=\"description\"]")
            .and_then(|sel| document.select(&sel).next())
            .and_then(|e| attr(&e, "content"))
            .map(clean_text)
            .unwrap_or_default();
    }

    let release_date = find_table_row_with_text(info_rows, &["tanggal rilis", "release date"])
        .map(clean_text)
        .unwrap_or_else(|| {
            document
                .select(chapter_list_selector)
                .next_back()
                .and_then(|last| last.select(date_link_selector).next())
                .map(|e| clean_text(text(&e)))
                .unwrap_or_default()
        });

    let total_chapter = find_table_row_with_text(info_rows, &["total chapter", "total chapters"])
        .unwrap_or_else(|| {
            let count = document.select(chapter_list_selector).count();
            if count > 0 {
                count.to_string()
            } else {
                String::new()
            }
        });

    let updated_on = find_table_row_with_text(info_rows, &["diperbarui", "updated"])
        .or_else(|| {
            document.select(judul2_selector).next().map(|e| {
                let text_str = clean_text(text(&e));
                text_str.split("• ").nth(1).unwrap_or("").trim().to_string()
            })
        })
        .unwrap_or_else(|| {
            document
                .select(chapter_list_selector)
                .next()
                .and_then(|first| first.select(date_link_selector).next())
                .map(|e| clean_text(text(&e)))
                .unwrap_or_default()
        });

    let mut genres = Vec::new();
    for element in document.select(genre_selector) {
        let genre = clean_text(text(&element));
        if !genre.is_empty() {
            genres.push(genre);
        }
    }
    if genres.is_empty()
        && let Some(sel) = selector("a[href^='/genre/']")
    {
        let mut seen = std::collections::HashSet::new();
        for element in document.select(&sel) {
            let genre = clean_text(text(&element));
            if !genre.is_empty()
                && !genre.to_ascii_lowercase().starts_with("lihat semua")
                && seen.insert(genre.clone())
            {
                genres.push(genre);
            }
        }
    }

    let chapter_label_selector = selector("span");
    let raw_chapter_data: Vec<(String, String, String)> = document
        .select(chapter_list_selector)
        .filter_map(|el| {
            let chapter_link_element = el.select(chapter_link_selector).next();
            let date_element = el.select(date_link_selector).next();

            let chapter_text = chapter_link_element
                .as_ref()
                .map(|e| {
                    if let Some(span_sel) = chapter_label_selector.as_ref()
                        && let Some(span) = e.select(span_sel).next()
                    {
                        clean_text(text(&span))
                    } else {
                        clean_text(text(e))
                    }
                })
                .unwrap_or_default();

            let date_text = date_element
                .map(|e| clean_text(text(&e)))
                .unwrap_or_default();

            let href_text = chapter_link_element
                .and_then(|e| attr(&e, "href"))
                .unwrap_or_default();

            if !chapter_text.is_empty() || !date_text.is_empty() || !href_text.is_empty() {
                Some((chapter_text, date_text, href_text))
            } else {
                None
            }
        })
        .collect();

    let chapter_title_regex = CHAPTER_TITLE_REGEX.get()?;
    let chapter_number_regex = CHAPTER_NUMBER_REGEX.get()?;
    let chapters: Vec<Chapter> = raw_chapter_data
        .par_iter()
        .filter_map(|(chapter_text, date_text, href_text)| {
            let chapter = {
                let trimmed_chapter_text = chapter_text.trim();
                if let Some(captures) = chapter_title_regex.captures(trimmed_chapter_text) {
                    captures
                        .get(1)
                        .map_or(trimmed_chapter_text.to_string(), |m| m.as_str().to_string())
                } else if let Some(captures) = chapter_number_regex.captures(trimmed_chapter_text) {
                    captures
                        .get(1)
                        .map_or(trimmed_chapter_text.to_string(), |m| m.as_str().to_string())
                } else {
                    trimmed_chapter_text.to_string()
                }
            };

            let date = date_text.trim().to_string();

            let chapter_id = href_text
                .split('/')
                .rfind(|s| !s.is_empty())
                .unwrap_or("")
                .to_string();

            if !chapter_id.is_empty() {
                Some(Chapter {
                    chapter,
                    date,
                    chapter_id,
                })
            } else {
                None
            }
        })
        .collect();

    let duration = start_time.elapsed();
    info!("Parsed komik detail document in {:?}", duration);

    Ok(DetailData {
        title,
        poster,
        description,
        status,
        r#type,
        release_date,
        author,
        total_chapter,
        updated_on,
        genres,
        chapters,
    })
}

pub fn parse_genre_page(
    html: &str,
    current_page: u32,
) -> Result<(Vec<KomikItem>, Pagination), ScrapingError> {
    let document = parse_html(html);
    let mut komik_list = Vec::new();

    let item_selector = selector(".bge, article, .ls4, .ls2")
        .ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let title_selector = selector(".kan h3, h3 a, h4 a")
        .ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let img_selector = selector(".bgei img, img.lazy, img")
        .ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let chapter_selector = selector(".new1:last-of-type a span:last-child, .new1 a:last-child span:last-child, .ls4s a, .ls24, .ls2l a")
        .ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let score_selector = selector(".up, .numscore, .epx")
        .ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let type_selector = selector(".tpe1_inf, .ls3p, .type")
        .ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let link_selector = selector(".kan h3 a, .bgei a, h3 a, h4 a, a")
        .ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let next_selector =
        selector("span[hx-get]").ok_or(ScrapingError::Parse("Selector error".to_string()))?;
    let slug_regex = SLUG_TAIL_REGEX.get()?;

    for element in document.select(&item_selector) {
        let title = text_from_or(&element, &title_selector, "");

        let poster = element
            .select(&img_selector)
            .next()
            .and_then(|e| attr(&e, "data-src").or(attr(&e, "src")))
            .unwrap_or_else(|| "".to_string())
            .to_string();

        let chapter = text_from_or(&element, &chapter_selector, "N/A");

        let score = text_from_or(&element, &score_selector, "N/A");

        let komik_type = text_from_or(&element, &type_selector, "Unknown")
            .split_whitespace()
            .next()
            .unwrap_or("Unknown")
            .to_string();

        let komik_url = attr_from_or(&element, &link_selector, "href", "");

        let slug = slug_regex
            .captures(&komik_url)
            .and_then(|cap| cap.get(1))
            .map(|m| m.as_str())
            .unwrap_or("")
            .to_string();

        if !title.is_empty() {
            komik_list.push(KomikItem {
                title,
                slug,
                poster,
                chapter,
                score,
                r#type: komik_type,
                komik_url,
            });
        }
    }

    let has_next_page = document.select(&next_selector).next().is_some();
    let last_visible_page = if has_next_page {
        current_page + 1
    } else {
        current_page
    };
    let pagination = Pagination {
        current_page,
        last_visible_page,
        has_next_page,
        next_page: if has_next_page {
            Some(current_page + 1)
        } else {
            None
        },
        has_previous_page: current_page > 1,
        previous_page: if current_page > 1 {
            Some(current_page - 1)
        } else {
            None
        },
    };

    Ok((komik_list, pagination))
}

#[cfg(test)]
#[test]
fn literal_patterns_compile() -> Result<(), ScrapingError> {
    TD_LAST_SELECTOR.get()?;
    TITLE_SELECTOR.get()?;
    H1_SELECTOR.get()?;
    TITLE_TAG_SELECTOR.get()?;
    INFO_ROW_SELECTOR.get()?;
    POSTER_SELECTOR.get()?;
    DESC_SELECTOR.get()?;
    CHAPTER_LIST_SELECTOR.get()?;
    DATE_LINK_SELECTOR.get()?;
    JUDUL2_SELECTOR.get()?;
    GENRE_SELECTOR.get()?;
    CHAPTER_LINK_SELECTOR.get()?;
    CHAPTER_TITLE_REGEX.get()?;
    CHAPTER_NUMBER_REGEX.get()?;
    GENRE_SLUG_REGEX.get()?;
    SLUG_TAIL_REGEX.get()?;
    Ok(())
}

#[cfg(test)]
#[test]
fn komiku_to_layout_parses_genres_detail_and_chapter() -> Result<(), ScrapingError> {
    let home_html = r#"<html><body>
        <a href="/genre/fantasy">Lihat semua </a>
        <a href="/genre/action">Action</a>
        <a href="/genre/action">Action</a>
        <a href="/genre/isekai">Isekai</a>
    </body></html>"#;
    let genres = parse_genres(home_html)?;
    assert_eq!(genres.len(), 2);
    assert_eq!(genres[0].slug, "action");
    assert_eq!(genres[1].slug, "isekai");

    let detail_html = r#"<html><head>
        <meta property="og:image" content="https://image.komiku.to/pub/sample/cover.webp" />
        <meta name="description" content="Baca Online Komik Sample." />
    </head><body>
        <h1 id="comic-title">Komik Sample</h1>
        <a href="/genre/action">Action</a>
        <ol><li class="chapter-row"><a href="/sample-chapter-12"><span>Chapter 12</span><time>2 hari lalu</time></a></li></ol>
    </body></html>"#;
    let detail = parse_komik_detail_document(detail_html)?;
    assert_eq!(
        detail.poster,
        "https://image.komiku.to/pub/sample/cover.webp"
    );
    assert_eq!(detail.description, "Baca Online Komik Sample.");
    assert_eq!(detail.genres, vec!["Action"]);
    assert_eq!(detail.chapters.len(), 1);
    assert_eq!(detail.chapters[0].chapter, "12");
    assert_eq!(detail.chapters[0].chapter_id, "sample-chapter-12");

    let chapter_html = r#"<html><head><title>Sample Chapter 12 - Komiku</title></head><body>
        <img src="https://img.mangaku.top/upload5/sample/12/1.webp" />
        <img src="https://img.mangaku.top/upload5/sample/12/2.webp" />
    </body></html>"#;
    let chapter = parse_komik_chapter_document(chapter_html, "sample-chapter-12")?;
    assert_eq!(chapter.images.len(), 2);
    Ok(())
}
