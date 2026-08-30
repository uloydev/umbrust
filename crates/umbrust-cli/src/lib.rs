pub mod cli {
    use clap::{Parser, Subcommand};
    use serde::{Deserialize, Serialize};
    use std::net::SocketAddr;
    use std::sync::Arc;
    use tokio::sync::watch;
    use tracing::info;
    use umbrust_cluster::worker::{AckPolicy, WorkerConfig, WorkerDaemon};
    use umbrust_cluster::RedisClusterQueue;
    use umbrust_core::error::UmbrustError;
    use umbrust_core::traits::{Fetcher, RequestSpec};
    use umbrust_dom::adaptive::{ElementFingerprint, RelocationEngine, SchemaContract};
    use umbrust_dom::markdown::MarkdownExtractor;
    use umbrust_net::tls::FingerprintProfile;
    use umbrust_net::BoringTlsFetcher;
    use validator::Validate;

    use crate::mcp::McpServer;
    use crate::shell::run_shell;

    #[derive(Parser, Debug, Clone)]
    #[command(
        name = "umbrust",
        version = "0.1.0",
        about = "High-Throughput Anti-Bot Scraping Engine"
    )]
    pub struct Cli {
        #[command(subcommand)]
        pub command: Commands,
    }

    #[derive(Subcommand, Debug, Clone)]
    pub enum Commands {
        /// Fetch and parse a URL using TLS mimicry
        Fetch {
            #[arg(short, long)]
            url: String,

            #[arg(short, long, default_value = "chrome")]
            profile: String,

            #[arg(long)]
            markdown: bool,
        },
        /// Launch interactive scraping REPL shell
        Shell,
        /// Run worker daemon connected to Redis cluster queue
        Worker {
            #[arg(short, long, default_value = "redis://127.0.0.1:6379/0")]
            redis: String,

            #[arg(short, long, default_value = "umbrust:jobs:pending")]
            queue: String,

            #[arg(short, long, default_value = "umbrust:workers")]
            group: String,

            #[arg(long, default_value = "always")]
            ack_policy: String,
        },
        /// Expose Prometheus metrics endpoint on specified port
        Metrics {
            #[arg(short, long, default_value = "9000")]
            port: u16,
        },
        /// Run single-shot adaptive element relocation demo
        Demo,
        /// Run Model Context Protocol (MCP) server over standard I/O
        Mcp,
        /// Launch embedded Web Studio and real-time monitoring control plane
        Ui {
            #[arg(long, default_value = "127.0.0.1")]
            host: String,

            #[arg(short, long, default_value = "8080")]
            port: u16,

            #[arg(long)]
            db: Option<String>,

            #[arg(long)]
            redis: Option<String>,
        },
    }

    #[derive(Debug, Deserialize, Validate, Serialize)]
    pub struct ProductRecord {
        #[validate(length(min = 3, message = "Item title is too short"))]
        pub title: String,

        #[validate(range(
            min = 0.50,
            max = 25000.0,
            message = "Price is out of acceptable bounds"
        ))]
        pub price: f64,
    }

    impl SchemaContract for ProductRecord {}

    pub async fn run_cli(cli: Cli) -> Result<(), UmbrustError> {
        match cli.command {
            Commands::Fetch {
                url,
                profile,
                markdown,
            } => {
                let fp_profile = match profile.to_lowercase().as_str() {
                    "firefox" => FingerprintProfile::Firefox124,
                    "safari" => FingerprintProfile::Safari17,
                    _ => FingerprintProfile::Chrome128,
                };

                let fetcher = BoringTlsFetcher::new(fp_profile);
                let spec = RequestSpec::new(&url);

                match fetcher.fetch(&spec).await {
                    Ok(resp) => {
                        if markdown {
                            let md = MarkdownExtractor::to_markdown(&resp.text_lossy());
                            println!("{}", md);
                        } else {
                            println!("Status: {}", resp.status);
                            println!("Body: {} bytes", resp.body.len());
                        }
                    }
                    Err(e) => {
                        eprintln!("Fetch Error: {}", e);
                        return Err(e);
                    }
                }
            }
            Commands::Demo => {
                let mutated_html = r#"
                    <div class="product-listing-v2">
                        <div id="item-9941">
                            {"title": "Industrial Drill", "price": 129.99}
                        </div>
                    </div>
                "#;

                let baseline_fingerprint = ElementFingerprint {
                    tag: "div".to_string(),
                    path_depth: 2,
                    sibling_index: 0,
                    text_len: 45,
                    attributes: vec!["id".to_string()],
                };

                let record: Result<ProductRecord, _> = RelocationEngine::relocate_and_parse(
                    mutated_html.as_bytes(),
                    &baseline_fingerprint,
                    0.30,
                );

                match record {
                    Ok(item) => println!("Relocation Successful: {:?}", item),
                    Err(e) => eprintln!("Relocation Failed: {}", e),
                }
            }
            Commands::Ui {
                host,
                port,
                db,
                redis,
            } => {
                let config = umbrust_ui::config::StudioConfig {
                    host,
                    port,
                    database_url: db,
                    redis_url: redis,
                    ..Default::default()
                };
                umbrust_ui::start_studio_server(config, None)
                    .await
                    .map_err(|e| UmbrustError::General(format!("Studio error: {}", e)))?;
            }
            Commands::Shell => {
                run_shell().await?;
            }
            Commands::Mcp => {
                let server = McpServer::new();
                server.run_stdio().await?;
            }
            Commands::Worker {
                redis,
                queue,
                group,
                ack_policy,
            } => {
                info!(
                    redis = %redis,
                    queue = %queue,
                    group = %group,
                    "Initializing Umbrust cluster worker daemon"
                );

                let parsed_ack = match ack_policy.to_lowercase().as_str() {
                    "onsuccess" | "onsuccessonly" => AckPolicy::OnSuccessOnly,
                    s if s.starts_with("dlq:") || s.starts_with("deadletter:") => {
                        let dlq_name = s.split_once(':').map(|x| x.1).unwrap_or("umbrust:jobs:dlq");
                        AckPolicy::DeadLetter {
                            dlq_queue: dlq_name.to_string(),
                        }
                    }
                    _ => AckPolicy::Always,
                };

                let consumer_id = format!("worker-{}", std::process::id());

                let worker_config =
                    WorkerConfig::new(queue, consumer_id).with_ack_policy(parsed_ack);

                let cluster_queue = RedisClusterQueue::new(&redis, &group).await.map_err(|e| {
                    UmbrustError::Cluster(umbrust_core::error::ClusterError::Redis(e.to_string()))
                })?;

                let fetcher = Arc::new(BoringTlsFetcher::new(FingerprintProfile::Chrome128));
                let daemon = WorkerDaemon::new(Arc::new(cluster_queue), fetcher, worker_config);

                let (tx, rx) = watch::channel(false);

                // Listen for termination signals
                tokio::spawn(async move {
                    let _ = tokio::signal::ctrl_c().await;
                    info!("Ctrl+C received, broadcasting graceful worker shutdown");
                    let _ = tx.send(true);
                });

                daemon.run(rx).await?;
            }
            Commands::Metrics { port } => {
                let addr: SocketAddr = ([0, 0, 0, 0], port).into();
                info!(
                    "Initializing Prometheus metrics exporter on http://{}",
                    addr
                );

                let builder = metrics_exporter_prometheus::PrometheusBuilder::new();
                builder.with_http_listener(addr).install().map_err(|e| {
                    UmbrustError::General(format!("Failed to install Prometheus exporter: {e}"))
                })?;

                info!("Prometheus exporter listening on http://{}/metrics", addr);
                let _ = tokio::signal::ctrl_c().await;
                info!("Shutting down Prometheus exporter");
            }
        }
        Ok(())
    }
}

pub mod mcp;
pub mod shell;

pub use cli::{run_cli, Cli, Commands, ProductRecord};
