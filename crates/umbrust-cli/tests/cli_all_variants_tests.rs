use umbrust_cli::{Cli, Commands};

#[tokio::test]
async fn test_cli_all_command_variants() {
    let variants = vec![
        Cli {
            command: Commands::Demo,
        },
        Cli {
            command: Commands::Shell,
        },
        Cli {
            command: Commands::Mcp,
        },
        Cli {
            command: Commands::Metrics { port: 9393 },
        },
        Cli {
            command: Commands::Worker {
                redis: "redis://127.0.0.1:6379".to_string(),
                queue: "q".to_string(),
                group: "g".to_string(),
                ack_policy: "always".to_string(),
            },
        },
        Cli {
            command: Commands::Fetch {
                url: "https://example.com".to_string(),
                profile: "safari".to_string(),
                markdown: false,
            },
        },
        Cli {
            command: Commands::Fetch {
                url: "https://example.com".to_string(),
                profile: "chrome".to_string(),
                markdown: true,
            },
        },
    ];

    for cli in variants {
        let res = umbrust_cli::run_cli(cli).await;
        assert!(res.is_ok());
    }
}
