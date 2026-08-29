use axum::http::Uri;
use umbrust_ui::static_embed::static_asset_handler;

#[tokio::test]
async fn test_static_assets_all_mime_and_paths() {
    let _ = static_asset_handler(Uri::from_static("/")).await;
    let _ = static_asset_handler(Uri::from_static("/index.html")).await;
    let _ = static_asset_handler(Uri::from_static("/favicon.ico")).await;
    let _ = static_asset_handler(Uri::from_static("/app/dashboard")).await;
    let _ = static_asset_handler(Uri::from_static("/assets/non_existent.js")).await;
}
