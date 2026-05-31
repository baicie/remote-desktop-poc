use serde::{Deserialize, Serialize};

use crate::benchmark::CaptureBenchmarkReport;
use crate::capture::{CaptureOnceResult, DisplayInfo};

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

  #[serde(rename = "list_displays")]
  ListDisplays {
    timestamp: u64,
  },

  #[serde(rename = "capture_once")]
  CaptureOnce {
    #[serde(rename = "displayId")]
    display_id: Option<u32>,
    #[serde(rename = "outputDir")]
    output_dir: Option<String>,
    timestamp: u64,
  },

  #[serde(rename = "capture_benchmark")]
  CaptureBenchmark {
    #[serde(rename = "displayId")]
    display_id: Option<u32>,
    #[serde(rename = "durationMs")]
    duration_ms: u64,
    #[serde(rename = "targetFps")]
    target_fps: u32,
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

  #[serde(rename = "display_list")]
  DisplayList {
    displays: Vec<DisplayInfo>,
    timestamp: u64,
  },

  #[serde(rename = "capture_saved")]
  CaptureSaved {
    result: CaptureOnceResult,
    timestamp: u64,
  },

  #[serde(rename = "capture_benchmark_result")]
  CaptureBenchmarkResult {
    report: CaptureBenchmarkReport,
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
