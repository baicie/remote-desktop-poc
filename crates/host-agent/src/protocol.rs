use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
  #[serde(rename = "client_hello")]
  ClientHello {
    #[serde(rename = "clientName")]
    client_name: String,
    version: String,
    timestamp: u64,
  },

  #[serde(rename = "ping")]
  Ping {
    timestamp: u64,
  },

  #[serde(rename = "start_preview")]
  StartPreview {
    timestamp: u64,
  },

  #[serde(rename = "stop_preview")]
  StopPreview {
    timestamp: u64,
  },
}

#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub enum ServerMessage {
  #[serde(rename = "server_hello")]
  ServerHello {
    #[serde(rename = "serverName")]
    server_name: String,
    version: String,
    #[serde(rename = "sessionId")]
    session_id: String,
    timestamp: u64,
  },

  #[serde(rename = "pong")]
  Pong {
    timestamp: u64,
    #[serde(rename = "clientTimestamp")]
    client_timestamp: u64,
  },

  #[serde(rename = "stats")]
  Stats {
    #[serde(rename = "uptimeMs")]
    uptime_ms: u128,
    #[serde(rename = "activeConnections")]
    active_connections: usize,
    timestamp: u64,
  },

  #[serde(rename = "error")]
  Error {
    code: String,
    message: String,
    timestamp: u64,
  },
}

pub fn now_ms() -> u64 {
  use std::time::{SystemTime, UNIX_EPOCH};

  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default()
    .as_millis() as u64
}
