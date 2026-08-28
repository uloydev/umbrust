use anyhow::Result;
use umbrust_dom::markdown::MarkdownExtractor;
use umbrust_dom::selector::Document;

fn main() -> Result<()> {
    println!("=== Example 1: Zero-Copy Arena DOM Selectors & RAG Markdown ===\n");

    let raw_html = r#"
    <!DOCTYPE html>
    <html>
    <head><title>Umbrust Demo Catalog</title></head>
    <body>
        <nav class="navigation">
            <a href="/">Home</a> | <a href="/categories">Categories</a>
        </nav>
        <main class="catalog">
            <article class="product-card" id="prod-101">
                <h1 class="title">Enterprise NVMe Server Blade</h1>
                <div class="pricing">
                    <span class="currency">$</span>
                    <span class="amount">2,499.00</span>
                </div>
                <p class="description">High throughput, dual redundant power supplies, PCIe Gen5 support.</p>
                <ul class="specs">
                    <li class="spec-item">Form Factor: 1U</li>
                    <li class="spec-item">Capacity: 30.72 TB</li>
                </ul>
            </article>
        </main>
        <script>console.log("Tracking script to strip");</script>
        <footer><p>&copy; 2026 Enterprise Store</p></footer>
    </body>
    </html>
    "#;

    // 1. Zero-Copy Arena Parsing
    let doc = Document::parse(raw_html)?;

    // 2. Fast CSS Queries
    let titles = doc.css(".product-card .title")?;
    println!("Extracted Titles (CSS): {:?}", titles);

    let price = doc.css_first(".pricing .amount")?;
    println!("Extracted Price (CSS First): {:?}", price);

    let specs = doc.css(".specs .spec-item")?;
    println!("Extracted Specs (CSS): {:?}", specs);

    // 3. XPath Evaluation
    let xpath_titles = doc.xpath("//article[@class='product-card']")?;
    println!("Extracted Article Block (XPath): {:?}", xpath_titles);

    // 4. Fast Substring Search across Tree
    let search_results = doc.find_by_text("NVMe Server", Some("h1"));
    println!("Text Search Results (h1 filter): {:?}", search_results);

    // 5. Zero-Copy Clean RAG Markdown Extraction (Strips scripts, nav, footer boilerplate)
    let clean_markdown = MarkdownExtractor::to_markdown(raw_html);
    println!("\n--- Generated RAG Markdown Context ---");
    println!("{}", clean_markdown);

    Ok(())
}
