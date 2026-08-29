use axum::body::Body;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::IntoResponse;
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "ui/dist"]
pub struct StaticAssets;

pub async fn static_asset_handler(uri: Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');
    let target_path = if path.is_empty() { "index.html" } else { path };

    if let Some(content) = StaticAssets::get(target_path) {
        let mime = mime_guess::from_path(target_path).first_or_octet_stream();
        let mut headers = HeaderMap::new();
        if let Ok(content_type) = mime.as_ref().parse() {
            headers.insert(CONTENT_TYPE, content_type);
        }
        return (StatusCode::OK, headers, Body::from(content.data)).into_response();
    }

    // SPA fallback
    if let Some(index) = StaticAssets::get("index.html") {
        let mut headers = HeaderMap::new();
        if let Ok(content_type) = "text/html".parse() {
            headers.insert(CONTENT_TYPE, content_type);
        }
        (StatusCode::OK, headers, Body::from(index.data)).into_response()
    } else {
        (
            StatusCode::NOT_FOUND,
            HeaderMap::new(),
            Body::from("Asset not found"),
        )
            .into_response()
    }
}
