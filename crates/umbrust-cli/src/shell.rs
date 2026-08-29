use colored::Colorize;
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use umbrust_core::error::UmbrustError;
use umbrust_core::traits::{Fetcher, RequestSpec};
use umbrust_dom::markdown::MarkdownExtractor;
use umbrust_dom::selector::Document;
use umbrust_net::client::BoringTlsFetcher;
use umbrust_net::tls::FingerprintProfile;

pub async fn run_shell() -> Result<(), UmbrustError> {
    println!(
        "{}",
        "🦀 Umbrust Interactive Scraping & DOM REPL Shell"
            .green()
            .bold()
    );
    println!(
        "Type {} for available commands or {} to quit.\n",
        "help".cyan(),
        "exit".red()
    );

    let mut rl = DefaultEditor::new().map_err(|e| UmbrustError::General(e.to_string()))?;
    let fetcher = BoringTlsFetcher::new(FingerprintProfile::Chrome128);
    let mut current_html: Option<String> = None;
    let mut current_url: Option<String> = None;

    loop {
        let readline = rl.readline("umbrust> ");
        match readline {
            Ok(line) => {
                let line_str = line.trim();
                if line_str.is_empty() {
                    continue;
                }
                let _ = rl.add_history_entry(line_str);

                let parts: Vec<&str> = line_str.split_whitespace().collect();
                let command = parts[0];

                match command {
                    "exit" | "quit" => {
                        println!("{}", "Goodbye!".green());
                        break;
                    }
                    "help" => {
                        println!("{}", "Available Shell Commands:".bold());
                        println!(
                            "  {} <url>       - Fetch URL with BoringSSL TLS mimicry",
                            "fetch".cyan()
                        );
                        println!(
                            "  {} <selector>  - Query current DOM with CSS selector",
                            "css".cyan()
                        );
                        println!(
                            "  {} <xpath>     - Query current DOM with XPath expression",
                            "xpath".cyan()
                        );
                        println!(
                            "  {}          - Convert current DOM to RAG Markdown",
                            "markdown".cyan()
                        );
                        println!(
                            "  {} <text>      - Find element containing text",
                            "find".cyan()
                        );
                        println!(
                            "  {}              - Show current active document info",
                            "status".cyan()
                        );
                        println!(
                            "  {} / {}       - Exit REPL shell",
                            "exit".red(),
                            "quit".red()
                        );
                    }
                    "status" => match &current_url {
                        Some(u) => println!("Active Document: {}", u.cyan().bold()),
                        None => println!(
                            "{}",
                            "No document loaded. Use 'fetch <url>' first.".yellow()
                        ),
                    },
                    "fetch" => {
                        if parts.len() < 2 {
                            println!("{}", "Usage: fetch <url>".red());
                            continue;
                        }
                        let url = parts[1];
                        println!("Fetching {} with Chrome 128 TLS mimicry...", url.cyan());
                        let spec = RequestSpec::new(url);
                        match fetcher.fetch(&spec).await {
                            Ok(resp) => {
                                println!(
                                    "{} Status: {} | Latency: {}ms | Body: {} bytes",
                                    "✔".green().bold(),
                                    resp.status,
                                    resp.latency.as_millis(),
                                    resp.body.len()
                                );
                                let text = resp.text_lossy();
                                current_html = Some(text);
                                current_url = Some(url.to_string());
                                println!("{}", "DOM loaded successfully.".green());
                            }
                            Err(e) => println!("{}: {}", "Fetch error".red(), e),
                        }
                    }
                    "css" => {
                        if parts.len() < 2 {
                            println!("{}", "Usage: css <selector>".red());
                            continue;
                        }
                        let selector = &line_str[4..].trim();
                        match &current_html {
                            Some(html) => match Document::parse(html) {
                                Ok(doc) => match doc.css(selector) {
                                    Ok(matches) => {
                                        println!(
                                            "Found {} matches:",
                                            matches.len().to_string().green().bold()
                                        );
                                        for (i, m) in matches.iter().take(20).enumerate() {
                                            println!("  [{}] {}", i + 1, m);
                                        }
                                        if matches.len() > 20 {
                                            println!(
                                                "  ... and {} more matches",
                                                matches.len() - 20
                                            );
                                        }
                                    }
                                    Err(e) => println!("{}: {}", "CSS Query Error".red(), e),
                                },
                                Err(e) => println!("{}: {}", "DOM Parsing Error".red(), e),
                            },
                            None => println!(
                                "{}",
                                "No active document. Run 'fetch <url>' first.".yellow()
                            ),
                        }
                    }
                    "xpath" => {
                        if parts.len() < 2 {
                            println!("{}", "Usage: xpath <expression>".red());
                            continue;
                        }
                        let expr = &line_str[6..].trim();
                        match &current_html {
                            Some(html) => match Document::parse(html) {
                                Ok(doc) => match doc.xpath(expr) {
                                    Ok(matches) => {
                                        println!(
                                            "Found {} matches:",
                                            matches.len().to_string().green().bold()
                                        );
                                        for (i, m) in matches.iter().take(20).enumerate() {
                                            println!("  [{}] {}", i + 1, m);
                                        }
                                    }
                                    Err(e) => println!("{}: {}", "XPath Query Error".red(), e),
                                },
                                Err(e) => println!("{}: {}", "DOM Parsing Error".red(), e),
                            },
                            None => println!(
                                "{}",
                                "No active document. Run 'fetch <url>' first.".yellow()
                            ),
                        }
                    }
                    "find" => {
                        if parts.len() < 2 {
                            println!("{}", "Usage: find <text>".red());
                            continue;
                        }
                        let text = &line_str[5..].trim();
                        match &current_html {
                            Some(html) => match Document::parse(html) {
                                Ok(doc) => {
                                    let matches = doc.find_by_text(text, None);
                                    println!(
                                        "Found {} text matches:",
                                        matches.len().to_string().green().bold()
                                    );
                                    for (i, m) in matches.iter().take(10).enumerate() {
                                        println!("  [{}] {}", i + 1, m);
                                    }
                                }
                                Err(e) => println!("{}: {}", "DOM Parsing Error".red(), e),
                            },
                            None => println!(
                                "{}",
                                "No active document. Run 'fetch <url>' first.".yellow()
                            ),
                        }
                    }
                    "markdown" => match &current_html {
                        Some(html) => {
                            let md = MarkdownExtractor::to_markdown(html);
                            println!("{}", "--- Extracted Clean RAG Markdown ---".bold());
                            println!("{}", md);
                            println!("{}", "------------------------------------".bold());
                        }
                        None => println!(
                            "{}",
                            "No active document. Run 'fetch <url>' first.".yellow()
                        ),
                    },
                    unknown => {
                        println!(
                            "{}: '{}'. Type 'help' for available commands.",
                            "Unknown command".red(),
                            unknown
                        );
                    }
                }
            }
            Err(ReadlineError::Interrupted) | Err(ReadlineError::Eof) => {
                println!("{}", "Exiting shell...".green());
                break;
            }
            Err(err) => {
                println!("{}: {:?}", "Error".red(), err);
                break;
            }
        }
    }

    Ok(())
}
