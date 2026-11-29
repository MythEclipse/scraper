use crate::core::app_error::AppError;
use axum::{body::Body, extract::Path, http::header, response::Response};
use tracing::instrument;

#[utoipa::path(
    get,
    path = "/file/yt_merge/{filename}",
    tag = "download",
    params(("filename" = String, Path, description = "Merged video filename")),
    responses(
        (status = 200, description = "Merged video file"),
        (status = 404, description = "Merged file not found"),
        (status = 400, description = "Invalid merged file name")
    )
)]
#[instrument(skip_all, fields(filename = %filename))]
pub async fn handler(Path(filename): Path<String>) -> Result<Response, AppError> {
    // Treat the path parameter strictly as a basename; never allow traversal
    // outside the directory where merged YouTube files are stored.
    if filename.is_empty()
        || filename == "."
        || filename == ".."
        || !filename
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(AppError::from("Invalid merged file name"));
    }

    let path = std::path::Path::new("/var/lib/scraper/uploads/yt_merge").join(&filename);
    let bytes = tokio::fs::read(path)
        .await
        .map_err(|_| AppError::NotFound("Merged file not found".into()))?;
    let mut response = Response::new(Body::from(bytes));
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("video/mp4"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        header::HeaderValue::from_static("inline"),
    );
    Ok(response)
}

fn register(r: axum::Router) -> axum::Router {
    r.route("/file/yt_merge/{filename}", axum::routing::get(handler))
}
crate::endpoint_plugin!("/file/yt_merge/{filename}", handler, register);
