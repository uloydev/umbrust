use umbrust_cli::{Cli, Commands};

#[tokio::test]
async fn test_main_cli_entrypoint_execution() {
    let demo_cli = Cli {
        command: Commands::Demo,
    };
    let res = umbrust_cli::run_cli(demo_cli).await;
    assert!(res.is_ok());

    let metrics_cli = Cli {
        command: Commands::Metrics { port: 9292 },
    };
    assert!(umbrust_cli::run_cli(metrics_cli).await.is_ok());

    let mcp_cli = Cli {
        command: Commands::Mcp,
    };
    assert!(umbrust_cli::run_cli(mcp_cli).await.is_ok());
}
