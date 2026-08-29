use umbrust_cli::cli::{run_cli, Cli, Commands};

#[tokio::test]
async fn test_cli_ui_command_parsing_and_execution() {
    let cli = Cli {
        command: Commands::Ui {
            host: "127.0.0.1".into(),
            port: 19992,
            db: None,
            redis: None,
        },
    };

    // Spawn execution in background and terminate quickly
    let handle = tokio::spawn(async move {
        let _ = run_cli(cli).await;
    });

    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    handle.abort();
}
