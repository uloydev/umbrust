use anyhow::Result;
use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_dom::selector::Document;
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;

#[tokio::main]
async fn main() -> Result<()> {
    println!("=== Example 2: Low-Level TLS Impersonation & Anti-Bot Fetch ===\n");

    // Initialize BoringTLS Client configured to mimic Chrome 128 (Cipher suites, ALPN, HTTP/2 frames)
    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);

    let url = "https://news.ycombinator.com";
    println!("Fetching {} with Chrome 128 TLS fingerprint...", url);

    let spec = RequestSpec::new(url);
    let response = fetcher.fetch(&spec).await?;

    println!("Response Status: {}", response.status);
    println!("Final URL: {}", response.final_url);
    println!("Headers received: {}", response.headers.len());
    println!("Payload size: {} bytes", response.body.len());

    // Parse response body into Umbrust Arena DOM
    let body_str = response.text_lossy();
    let doc = Document::parse(&body_str)?;

    let headlines = doc.css(".titleline > a")?;
    println!("\nTop 5 Extracted Hacker News Headlines:");
    for (i, title) in headlines.iter().take(5).enumerate() {
        println!("  {}. {}", i + 1, title);
    }

    Ok(())
}
