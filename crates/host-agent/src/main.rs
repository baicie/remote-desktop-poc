mod benchmark;
mod capture;
mod config;
mod protocol;
mod server;
mod stats;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
  init_tracing();

  let config = config::HostConfig::from_env();

  tracing::info!(
    listen_addr = %config.listen_addr,
    "remote desktop poc host-agent starting"
  );

  server::run(config).await
}

fn init_tracing() {
  use tracing_subscriber::{fmt, EnvFilter};

  let filter = EnvFilter::try_from_default_env()
    .unwrap_or_else(|_| EnvFilter::new("host_agent=debug,info"));

  fmt()
    .with_env_filter(filter)
    .with_target(true)
    .compact()
    .init();
}
