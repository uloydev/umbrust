use umbrust_cli::mcp::McpServer;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_mcp_server_full_coverage() {
    let mock_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/doc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            "<html><body><h1>Hello World</h1><p class=\"target\">Found Text</p></body></html>",
        ))
        .mount(&mock_server)
        .await;

    let server = McpServer::new();

    // 1. Initialize
    let init_req = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {}
    });
    let resp = server.handle_request(&init_req.to_string()).await;
    assert!(resp.is_some());
    assert!(resp.unwrap().result.is_some());

    // 2. Notification (returns None)
    let notif = serde_json::json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    });
    let resp = server.handle_request(&notif.to_string()).await;
    assert!(resp.is_none());

    // 3. Tools list
    let list_req = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list"
    });
    let resp = server.handle_request(&list_req.to_string()).await;
    assert!(resp.is_some());

    // 4. Tools call - fetch_markdown valid
    let fetch_call = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 10,
        "method": "tools/call",
        "params": {
            "name": "fetch_markdown",
            "arguments": { "url": format!("{}/doc", mock_server.uri()) }
        }
    });
    let resp = server.handle_request(&fetch_call.to_string()).await;
    assert!(resp.is_some());
    assert!(resp.unwrap().result.is_some());

    // 5. Tools call - extract_elements valid
    let extract_call = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 11,
        "method": "tools/call",
        "params": {
            "name": "extract_elements",
            "arguments": {
                "url": format!("{}/doc", mock_server.uri()),
                "selector": ".target"
            }
        }
    });
    let resp = server.handle_request(&extract_call.to_string()).await;
    assert!(resp.is_some());
    assert!(resp.unwrap().result.is_some());

    // 6. Tools call - fetch_markdown missing url
    let bad_call = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {
            "name": "fetch_markdown",
            "arguments": {}
        }
    });
    let resp = server.handle_request(&bad_call.to_string()).await;
    assert!(resp.is_some());
    assert!(resp.unwrap().error.is_some());

    // 7. Tools call - extract_elements missing selector
    let bad_call2 = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 4,
        "method": "tools/call",
        "params": {
            "name": "extract_elements",
            "arguments": { "url": "https://example.com" }
        }
    });
    let resp = server.handle_request(&bad_call2.to_string()).await;
    assert!(resp.is_some());
    assert!(resp.unwrap().error.is_some());

    // 8. Tools call - unknown tool
    let bad_tool = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 5,
        "method": "tools/call",
        "params": {
            "name": "non_existent_tool",
            "arguments": {}
        }
    });
    let resp = server.handle_request(&bad_tool.to_string()).await;
    assert!(resp.is_some());
    assert!(resp.unwrap().error.is_some());

    // 9. Unknown RPC method
    let bad_method = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 6,
        "method": "unsupported_method"
    });
    let resp = server.handle_request(&bad_method.to_string()).await;
    assert!(resp.is_some());
    assert!(resp.unwrap().error.is_some());

    // 10. Invalid JSON format
    let resp = server.handle_request("{ bad json }").await;
    assert!(resp.is_some());
    assert_eq!(resp.unwrap().error.unwrap().code, -32700);
}
