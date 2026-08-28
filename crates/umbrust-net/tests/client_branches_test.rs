use std::time::Duration;
use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_boring_tls_fetcher_all_branches() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/redirect-target"))
        .respond_with(ResponseTemplate::new(200).set_body_string("Target reached"))
        .mount(&mock_server)
        .await;

    Mock::given(method("GET"))
        .and(path("/redirect"))
        .respond_with(ResponseTemplate::new(302).insert_header("Location", "/redirect-target"))
        .mount(&mock_server)
        .await;

    Mock::given(method("GET"))
        .and(path("/headers"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-Custom-Header", "HeaderValue")
                .insert_header("Set-Cookie", "session=123")
                .set_body_string("Headers test"),
        )
        .mount(&mock_server)
        .await;

    Mock::given(method("PUT"))
        .and(path("/put"))
        .respond_with(ResponseTemplate::new(200).set_body_string("Put success"))
        .mount(&mock_server)
        .await;

    Mock::given(method("DELETE"))
        .and(path("/delete"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock_server)
        .await;

    Mock::given(method("HEAD"))
        .and(path("/head"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&mock_server)
        .await;

    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);

    // 1. Follow redirect branch
    let spec_redir = RequestSpec::new(format!("{}/redirect", mock_server.uri()))
        .with_timeout(Duration::from_secs(5));
    let res_redir = fetcher.fetch(&spec_redir).await.unwrap();
    assert_eq!(res_redir.status, 200);
    assert_eq!(res_redir.text_lossy(), "Target reached");

    // 2. Custom headers parsing branch
    let spec_headers = RequestSpec::new(format!("{}/headers", mock_server.uri()))
        .with_header("X-Client-Id", "12345");
    let res_headers = fetcher.fetch(&spec_headers).await.unwrap();
    assert_eq!(res_headers.status, 200);
    assert!(
        res_headers.headers.contains_key("x-custom-header")
            || res_headers.headers.contains_key("X-Custom-Header")
    );

    // 3. PUT method branch
    let mut spec_put = RequestSpec::new(format!("{}/put", mock_server.uri()));
    spec_put.method = "PUT".to_string();
    spec_put.body = Some(bytes::Bytes::from("data"));
    let res_put = fetcher.fetch(&spec_put).await.unwrap();
    assert_eq!(res_put.status, 200);

    // 4. DELETE method branch
    let mut spec_del = RequestSpec::new(format!("{}/delete", mock_server.uri()));
    spec_del.method = "DELETE".to_string();
    let res_del = fetcher.fetch(&spec_del).await.unwrap();
    assert_eq!(res_del.status, 204);

    // 5. HEAD method branch
    let mut spec_head = RequestSpec::new(format!("{}/head", mock_server.uri()));
    spec_head.method = "HEAD".to_string();
    let res_head = fetcher.fetch(&spec_head).await.unwrap();
    assert_eq!(res_head.status, 200);

    // 6. Invalid proxy branch
    let spec_bad_proxy = RequestSpec::new(format!("{}/headers", mock_server.uri()))
        .with_proxy("invalid-proxy-url-schema://");
    let res_bad_proxy = fetcher.fetch(&spec_bad_proxy).await;
    assert!(res_bad_proxy.is_err());
}
