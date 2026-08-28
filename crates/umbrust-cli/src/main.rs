#[tokio::main]
async fn main() -> Result<(), umbrust_core::error::UmbrustError> {
    let cli = <umbrust_cli::Cli as clap::Parser>::parse();
    umbrust_cli::run_cli(cli).await
}
