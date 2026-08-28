use clap::Parser;
use umbrust_cli::{Cli, Commands};
use umbrust_dom::markdown::MarkdownExtractor;
use umbrust_dom::selector::Document;

#[test]
fn test_cli_parsing() {
    let args = vec![
        "umbrust",
        "fetch",
        "--url",
        "https://example.com",
        "--markdown",
    ];
    let parsed = Cli::try_parse_from(args).unwrap();
    match parsed.command {
        Commands::Fetch {
            url,
            markdown,
            profile,
        } => {
            assert_eq!(url, "https://example.com");
            assert!(markdown);
            assert_eq!(profile, "chrome");
        }
        _ => panic!("Expected Fetch command"),
    }

    let args_worker = vec!["umbrust", "worker", "--group", "grp1"];
    let parsed_worker = Cli::try_parse_from(args_worker).unwrap();
    match parsed_worker.command {
        Commands::Worker { group, .. } => {
            assert_eq!(group, "grp1");
        }
        _ => panic!("Expected Worker command"),
    }

    let args_demo = vec!["umbrust", "demo"];
    let parsed_demo = Cli::try_parse_from(args_demo).unwrap();
    assert!(matches!(parsed_demo.command, Commands::Demo));

    let args_metrics = vec!["umbrust", "metrics", "--port", "9090"];
    let parsed_metrics = Cli::try_parse_from(args_metrics).unwrap();
    match parsed_metrics.command {
        Commands::Metrics { port } => assert_eq!(port, 9090),
        _ => panic!("Expected Metrics command"),
    }
}

#[tokio::test]
async fn test_cli_execution_demo_and_fetch() {
    let demo_cli = Cli {
        command: Commands::Demo,
    };
    assert!(umbrust_cli::run_cli(demo_cli).await.is_ok());

    let fetch_cli = Cli {
        command: Commands::Fetch {
            url: "https://example.com".to_string(),
            profile: "firefox".to_string(),
            markdown: true,
        },
    };
    assert!(umbrust_cli::run_cli(fetch_cli).await.is_ok());

    let shell_cli = Cli {
        command: Commands::Shell,
    };
    assert!(umbrust_cli::run_cli(shell_cli).await.is_ok());
}

#[test]
fn test_mcp_markdown_and_selector_tools() {
    let raw_html = "<html><body><h1>Main Product</h1><p>Description text</p></body></html>";
    let md = MarkdownExtractor::to_markdown(raw_html);
    assert!(md.contains("# Main Product"));

    let doc = Document::parse(raw_html).unwrap();
    let matches = doc.css("h1").unwrap();
    assert_eq!(matches, vec!["Main Product"]);
}
