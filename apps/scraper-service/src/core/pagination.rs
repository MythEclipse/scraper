//! Pagination — the shape every paged listing returns.
//!
//! Shared because several paged listings emit the same envelope; a feature that
//! pages its own way declares its own type instead of editing this.

use serde::{Deserialize, Serialize};

/// Common pagination structure shared across all endpoints
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct Pagination {
    pub current_page: u32,
    pub last_visible_page: u32,
    pub has_next_page: bool,
    pub next_page: Option<u32>,
    pub has_previous_page: bool,
    pub previous_page: Option<u32>,
}

impl Pagination {
    pub fn with_string_pages(
        current_page: u32,
        last_visible_page: u32,
        has_next_page: bool,
        next_page: Option<String>,
        has_previous_page: bool,
        previous_page: Option<String>,
    ) -> PaginationWithStringPages {
        PaginationWithStringPages {
            current_page,
            last_visible_page,
            has_next_page,
            next_page,
            has_previous_page,
            previous_page,
        }
    }
}

/// Pagination variant with string-based page numbers (used in search endpoints)
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PaginationWithStringPages {
    pub current_page: u32,
    pub last_visible_page: u32,
    pub has_next_page: bool,
    pub next_page: Option<String>,
    pub has_previous_page: bool,
    pub previous_page: Option<String>,
}
