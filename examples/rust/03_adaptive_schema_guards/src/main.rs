use anyhow::Result;
use serde::{Deserialize, Serialize};
use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
use validator::Validate;

// Define strict domain schema contract
#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct StockQuote {
    #[validate(length(min = 1, max = 10, message = "Invalid ticker symbol"))]
    pub symbol: String,

    #[validate(range(min = 0.01, max = 1_000_000.0, message = "Price out of bounds"))]
    pub price: f64,

    #[validate(range(min = 0, message = "Volume cannot be negative"))]
    pub volume: u64,
}

impl SchemaContract for StockQuote {}

fn main() -> Result<()> {
    println!("=== Example 3: Adaptive Element Relocation & Zero-Poisoning Schema Guards ===\n");

    // 1. Baseline fingerprint recorded during initial scraper setup
    let baseline_fp = ElementFingerprint {
        tag: "div".to_string(),
        path_depth: 3,
        sibling_index: 1,
        text_len: 65,
        attributes: vec!["class".to_string(), "id".to_string()],
    };

    // 2. Mutated HTML where classes, IDs, or tree positions shifted
    let mutated_html_valid = r#"
    <div class="market-view-v3">
        <section class="ticker-box">
            <div id="dynamic-cell-8941" class="quote-card mutated-class">
                {"symbol": "RUST", "price": 420.69, "volume": 1500000}
            </div>
        </section>
    </div>
    "#;

    println!("Attempting adaptive relocation on structurally mutated HTML...");
    match RelocationEngine::relocate_and_parse::<StockQuote>(
        mutated_html_valid.as_bytes(),
        &baseline_fp,
        0.35, // SIMD vector distance threshold
    ) {
        Ok(quote) => println!(
            "✓ Relocation succeeded with Schema Guard verification: {:?}",
            quote
        ),
        Err(e) => println!("✗ Relocation failed: {}", e),
    }

    // 3. Poisoned HTML (e.g. price is negative or symbol is empty)
    let mutated_html_poisoned = r#"
    <div class="market-view-v3">
        <section class="ticker-box">
            <div id="dynamic-cell-8941" class="quote-card mutated-class">
                {"symbol": "", "price": -50.0, "volume": 1500000}
            </div>
        </section>
    </div>
    "#;

    println!("\nAttempting relocation on poisoned candidate data...");
    match RelocationEngine::relocate_and_parse::<StockQuote>(
        mutated_html_poisoned.as_bytes(),
        &baseline_fp,
        0.35,
    ) {
        Ok(quote) => println!("✓ Relocation succeeded: {:?}", quote),
        Err(e) => println!(
            "✓ Zero-Poisoning Schema Guard successfully rejected corrupt candidate:\n  --> {}",
            e
        ),
    }

    Ok(())
}
