use umbrust_cli::{Cli, Commands};

#[tokio::test]
async fn test_main_cli_entrypoint_execution() {
    let demo_cli = Cli {
        command: Commands::Demo,
    };
    let res = umbrust_cli::run_cli(demo_cli).await;
    assert!(res.is_ok());

    let metrics_cli = Cli {
        command: Commands::Metrics { port: 19292 },
    };
    let handle = tokio::spawn(async move {
        let _ = umbrust_cli::run_cli(metrics_cli).await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    handle.abort();

    let mcp_cli = Cli {
        command: Commands::Mcp,
    };
    let handle = tokio::spawn(async move {
        let _ = umbrust_cli::run_cli(mcp_cli).await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    handle.abort();
}
