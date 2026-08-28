use anyhow::Result;
use serde::{Deserialize, Serialize};
use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
use validator::Validate;

/// High-Assurance Financial Disclosure Record
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct SecFilingSummary {
    #[validate(length(
        min = 1,
        max = 10,
        message = "Ticker length must be 1-10 uppercase chars"
    ))]
    pub ticker: String,

    #[validate(range(min = 0.0, message = "Quarterly revenue cannot be negative"))]
    pub revenue_usd: f64,

    #[validate(range(min = -100_000_000_000.0, max = 100_000_000_000.0, message = "Net income out of bounds"))]
    pub net_income_usd: f64,

    #[validate(range(
        min = 0.0,
        max = 1.0,
        message = "Operating margin must be between 0.0 and 1.0"
    ))]
    pub operating_margin: f64,

    pub is_amended: bool,
}

impl SchemaContract for SecFilingSummary {}

fn main() -> Result<()> {
    println!("=== Example 6: Quantitative Financial Ingestion & Zero-Poisoning Contract ===\n");

    // Baseline recorded for 10-Q filing table element
    let baseline_fp = ElementFingerprint {
        tag: "div".to_string(),
        path_depth: 4,
        sibling_index: 2,
        text_len: 120,
        attributes: vec!["class".to_string(), "data-filing".to_string()],
    };

    // 1. Live Filing Disclosure with redesigned HTML DOM
    let redesigned_filing_html = r#"
    <div class="sec-edgar-filing-view">
        <section class="financial-tables">
            <div class="wrapper">
                <div id="financial-row-q3" class="data-cell-disclosure altered-class" data-filing="10-Q">
                    {
                        "ticker": "NVDA",
                        "revenue_usd": 30040000000.0,
                        "net_income_usd": 16599000000.0,
                        "operating_margin": 0.62,
                        "is_amended": false
                    }
                </div>
            </div>
        </section>
    </div>
    "#;

    println!("1. Ingesting redesigned SEC EDGAR Disclosure table...");
    let record = RelocationEngine::relocate_and_parse::<SecFilingSummary>(
        redesigned_filing_html.as_bytes(),
        &baseline_fp,
        0.35,
    )?;

    println!("✓ Ingestion verified by Schema Guard invariants:");
    println!("  Ticker: {}", record.ticker);
    println!("  Revenue: ${:.2} B", record.revenue_usd / 1e9);
    println!("  Net Income: ${:.2} B", record.net_income_usd / 1e9);
    println!(
        "  Operating Margin: {:.1}%",
        record.operating_margin * 100.0
    );

    // 2. Corrupt / Adversarial Filing (e.g. negative revenue or operating margin > 1.0)
    let corrupt_filing_html = r#"
    <div class="sec-edgar-filing-view">
        <section class="financial-tables">
            <div class="wrapper">
                <div id="financial-row-q3" class="data-cell-disclosure altered-class" data-filing="10-Q">
                    {
                        "ticker": "NVDA",
                        "revenue_usd": -500000.0,
                        "net_income_usd": 1000000.0,
                        "operating_margin": 1.45,
                        "is_amended": false
                    }
                </div>
            </div>
        </section>
    </div>
    "#;

    println!("\n2. Processing corrupted disclosure filing...");
    match RelocationEngine::relocate_and_parse::<SecFilingSummary>(
        corrupt_filing_html.as_bytes(),
        &baseline_fp,
        0.35,
    ) {
        Ok(_) => panic!("Corrupt filing should have been rejected by Schema Contract!"),
        Err(err) => {
            println!(
                "✓ Quantitative Safety Contract blocked data corruption from entering database:"
            );
            println!("  [REJECTION CAUSE]: {}", err);
        }
    }

    Ok(())
}
