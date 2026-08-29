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
        headers.insert(CONTENT_TYPE, mime.as_ref().parse().unwrap());
        return (StatusCode::OK, headers, Body::from(content.data)).into_response();
    }

    // SPA fallback
    let index = StaticAssets::get("index.html").expect("Embedded index.html must exist");
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, "text/html".parse().unwrap());
    (StatusCode::OK, headers, Body::from(index.data)).into_response()
}
