use umbrust_cli::{Cli, Commands};

#[tokio::test]
async fn test_cli_all_command_variants() {
    // 1. Non-blocking Demo command
    let res = umbrust_cli::run_cli(Cli {
        command: Commands::Demo,
    })
    .await;
    assert!(res.is_ok());

    // 2. Fetch variants
    let res = umbrust_cli::run_cli(Cli {
        command: Commands::Fetch {
            url: "https://example.com".to_string(),
            profile: "safari".to_string(),
            markdown: false,
        },
    })
    .await;
    assert!(res.is_ok());

    let res = umbrust_cli::run_cli(Cli {
        command: Commands::Fetch {
            url: "https://example.com".to_string(),
            profile: "chrome".to_string(),
            markdown: true,
        },
    })
    .await;
    assert!(res.is_ok());

    // 3. Spawning long-running commands with quick timeout cancellation
    let long_running = vec![
        Cli {
            command: Commands::Ui {
                host: "127.0.0.1".into(),
                port: 19998,
                db: None,
                redis: None,
            },
        },
        Cli {
            command: Commands::Metrics { port: 19999 },
        },
    ];

    for cli in long_running {
        let handle = tokio::spawn(async move {
            let _ = umbrust_cli::run_cli(cli).await;
        });
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        handle.abort();
    }
}
