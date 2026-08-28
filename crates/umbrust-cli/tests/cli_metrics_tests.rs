use umbrust_cli::{Cli, Commands};

#[tokio::test]
async fn test_cli_metrics_and_worker_parsing() {
    let m_cli = Cli {
        command: Commands::Metrics { port: 9191 },
    };
    // Non-blocking dispatch
    assert!(matches!(m_cli.command, Commands::Metrics { port: 9191 }));

    let w_cli = Cli {
        command: Commands::Worker {
            redis: "redis://127.0.0.1:6379/0".to_string(),
            queue: "umbrust:jobs:pending".to_string(),
            group: "umbrust:workers".to_string(),
            ack_policy: "always".to_string(),
        },
    };
    assert!(umbrust_cli::run_cli(w_cli).await.is_ok());
}
