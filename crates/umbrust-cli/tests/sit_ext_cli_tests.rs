use clap::Parser;
use umbrust_cli::cli::{Cli, Commands};
use umbrust_cli::mcp::McpServer;

/// SIT-EXT-01: Model Context Protocol (MCP) Stdio JSON-RPC 2.0 Server
#[tokio::test]
async fn test_sit_ext_01_mcp_request_handling() {
    let server = McpServer::new();

    // 1. Tool listing request
    let list_req = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    let list_resp = server
        .handle_request(list_req)
        .await
        .expect("Handle tools/list");
    assert_eq!(list_resp.jsonrpc, "2.0");
    assert!(list_resp.result.is_some());

    // 2. Malformed JSON parsing error (-32700)
    let bad_req = "invalid { json";
    let bad_resp = server
        .handle_request(bad_req)
        .await
        .expect("Handle parse error");
    assert!(bad_resp.error.is_some());
    assert_eq!(bad_resp.error.unwrap().code, -32700);
}

/// SIT-EXT-02: CLI Command Line Parser Integration (Fetch)
#[test]
fn test_sit_ext_02_cli_fetch_command() {
    let args = vec![
        "umbrust",
        "fetch",
        "--url",
        "https://quotes.toscrape.com",
        "--profile",
        "chrome",
    ];
    let parsed = Cli::try_parse_from(args).expect("Parse fetch command");
    match parsed.command {
        Commands::Fetch { url, profile, .. } => {
            assert_eq!(url, "https://quotes.toscrape.com");
            assert_eq!(profile, "chrome");
        }
        _ => panic!("Expected Fetch command"),
    }
}

/// SIT-EXT-03: MCP Call Tool Unknown Tool Handling
#[tokio::test]
async fn test_sit_ext_03_mcp_unknown_tool() {
    let server = McpServer::new();
    let call_req =
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"non_existent_tool"}}"#;
    let resp = server
        .handle_request(call_req)
        .await
        .expect("Handle unknown tool");
    assert!(resp.error.is_some());
    assert_eq!(resp.error.unwrap().code, -32601);
}

/// SIT-EXT-04: CLI Worker Daemon Command Parser Integration
#[test]
fn test_sit_ext_04_cli_worker_command() {
    let args = vec![
        "umbrust",
        "worker",
        "--queue",
        "stream:tasks",
        "--group",
        "node_alpha",
        "--redis",
        "redis://127.0.0.1:6379",
        "--ack-policy",
        "always",
    ];
    let parsed = Cli::try_parse_from(args).expect("Parse worker command");
    match parsed.command {
        Commands::Worker {
            queue,
            group,
            redis,
            ack_policy,
        } => {
            assert_eq!(queue, "stream:tasks");
            assert_eq!(group, "node_alpha");
            assert_eq!(redis, "redis://127.0.0.1:6379");
            assert_eq!(ack_policy, "always");
        }
        _ => panic!("Expected Worker command"),
    }
}

/// SIT-EXT-05: CLI Ui Server Command Parser Integration
#[test]
fn test_sit_ext_05_cli_ui_command() {
    let args = vec!["umbrust", "ui", "--port", "3000", "--host", "0.0.0.0"];
    let parsed = Cli::try_parse_from(args).expect("Parse ui command");
    match parsed.command {
        Commands::Ui { port, host, .. } => {
            assert_eq!(port, 3000);
            assert_eq!(host, "0.0.0.0");
        }
        _ => panic!("Expected Ui command"),
    }
}

/// SIT-EXT-06: CLI Metrics Command Parser Integration
#[test]
fn test_sit_ext_06_cli_metrics_command() {
    let args = vec!["umbrust", "metrics", "--port", "9090"];
    let parsed = Cli::try_parse_from(args).expect("Parse metrics command");
    match parsed.command {
        Commands::Metrics { port } => {
            assert_eq!(port, 9090);
        }
        _ => panic!("Expected Metrics command"),
    }
}
