#[derive(Debug, Clone)]
pub struct HostConfig {
  pub listen_addr: String,
}

impl HostConfig {
  pub fn from_env() -> Self {
    let listen_addr = std::env::var("RDP_POC_LISTEN")
      .unwrap_or_else(|_| "127.0.0.1:7878".to_string());

    Self { listen_addr }
  }
}
