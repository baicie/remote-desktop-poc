use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use uuid::Uuid;

use crate::benchmark::{run_capture_benchmark, CaptureBenchmarkOptions};
use crate::capture::{capture_once, list_displays};
use crate::config::HostConfig;
use crate::protocol::{now_ms, ClientMessage, ServerMessage};
use crate::stats::RuntimeStats;

pub async fn run(config: HostConfig) -> Result<()> {
  let listener = TcpListener::bind(&config.listen_addr)
    .await
    .with_context(|| format!("failed to bind {}", config.listen_addr))?;

  let stats = RuntimeStats::new();

  tracing::info!(
    listen_addr = %config.listen_addr,
    "host-agent websocket server listening"
  );

  loop {
    let (stream, addr) = listener.accept().await?;
    let stats = Arc::clone(&stats);
    tracing::info!(client_addr = %addr, "client connected");

    tokio::spawn(async move {
      if let Err(error) = handle_client(stream, stats).await {
        tracing::error!(%error, "client session failed");
      }
    });
  }
}

async fn handle_client(stream: TcpStream, stats: Arc<RuntimeStats>) -> Result<()> {
  stats.connection_opened();

  let session_id = Uuid::new_v4().to_string();

  let ws = accept_async(stream).await?;
  let (mut write, read) = ws.split();

  let hello = ServerMessage::ServerHello {
    server_name: "host-agent".to_string(),
    version: env!("CARGO_PKG_VERSION").to_string(),
    session_id: session_id.clone(),
    timestamp: now_ms(),
  };
  send_json(&mut write, &hello).await?;

  let mut stats_interval = tokio::time::interval(Duration::from_secs(1));

  handle_client_messages(&mut write, read, &stats, &session_id, &mut stats_interval).await;

  stats.connection_closed();
  Ok(())
}

async fn handle_client_messages<W>(
  write: &mut W,
  mut read: impl StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin,
  stats: &Arc<RuntimeStats>,
  session_id: &str,
  stats_interval: &mut tokio::time::Interval,
) where
  W: SinkExt<Message> + Unpin,
  W::Error: std::error::Error + Send + Sync + 'static,
{
  loop {
    tokio::select! {
      _ = stats_interval.tick() => {
        let message = ServerMessage::Stats {
          uptime_ms: stats.uptime_ms(),
          active_connections: stats.active_connections(),
          timestamp: now_ms(),
        };
        if let Err(error) = send_json(write, &message).await {
          tracing::error!(%error, "failed to send stats");
          break;
        }
      }
      message = read.next() => {
        match message {
          Some(Ok(Message::Text(text))) => {
            if let Err(error) = handle_text_message(write, &text).await {
              tracing::error!(%error, "failed to handle text message");
              break;
            }
          }
          Some(Ok(Message::Binary(bytes))) => {
            tracing::debug!(len = bytes.len(), "binary message ignored in phase 1");
          }
          Some(Ok(Message::Close(_))) | None => {
            tracing::info!(session_id = %session_id, "client disconnected");
            break;
          }
          Some(Err(error)) => {
            tracing::error!(%error, "websocket error");
            break;
          }
          Some(Ok(_)) => {}
        }
      }
    }
  }
}

async fn handle_text_message<W>(write: &mut W, text: &str) -> Result<()>
where
  W: SinkExt<Message> + Unpin,
  W::Error: std::error::Error + Send + Sync + 'static,
{
  let message = serde_json::from_str::<ClientMessage>(text);

  match message {
    Ok(ClientMessage::ClientHello {
      client_name,
      version,
      timestamp,
    }) => {
      tracing::info!(
        client_name = %client_name,
        version = %version,
        client_timestamp = timestamp,
        "received client hello"
      );
    }

    Ok(ClientMessage::Ping { timestamp }) => {
      let pong = ServerMessage::Pong {
        timestamp: now_ms(),
        client_timestamp: timestamp,
      };
      send_json(write, &pong).await?;
    }

    Ok(ClientMessage::StartPreview { timestamp }) => {
      tracing::info!(client_timestamp = timestamp, "start_preview ignored in phase 1");
    }

    Ok(ClientMessage::StopPreview { timestamp }) => {
      tracing::info!(client_timestamp = timestamp, "stop_preview ignored in phase 1");
    }

    Ok(ClientMessage::ListDisplays { timestamp }) => {
      tracing::info!(client_timestamp = timestamp, "list displays");

      let result = tokio::task::spawn_blocking(list_displays).await?;

      match result {
        Ok(displays) => {
          let message = ServerMessage::DisplayList {
            displays,
            timestamp: now_ms(),
          };
          send_json(write, &message).await?;
        }
        Err(error) => {
          send_error(write, "list_displays_failed", error.to_string()).await?;
        }
      }
    }

    Ok(ClientMessage::CaptureOnce {
      display_id,
      output_dir,
      timestamp,
    }) => {
      tracing::info!(
        ?display_id,
        ?output_dir,
        client_timestamp = timestamp,
        "capture once"
      );

      let output_dir = output_dir.map(PathBuf::from);

      let result = tokio::task::spawn_blocking(move || capture_once(display_id, output_dir)).await?;

      match result {
        Ok(result) => {
          let message = ServerMessage::CaptureSaved {
            result,
            timestamp: now_ms(),
          };
          send_json(write, &message).await?;
        }
        Err(error) => {
          send_error(write, "capture_once_failed", error.to_string()).await?;
        }
      }
    }

    Ok(ClientMessage::CaptureBenchmark {
      display_id,
      duration_ms,
      target_fps,
      timestamp,
    }) => {
      tracing::info!(
        ?display_id,
        duration_ms,
        target_fps,
        client_timestamp = timestamp,
        "capture benchmark"
      );

      let options = CaptureBenchmarkOptions {
        display_id,
        duration_ms,
        target_fps,
      };

      let result =
        tokio::task::spawn_blocking(move || run_capture_benchmark(options)).await?;

      match result {
        Ok(report) => {
          let message = ServerMessage::CaptureBenchmarkResult {
            report,
            timestamp: now_ms(),
          };
          send_json(write, &message).await?;
        }
        Err(error) => {
          send_error(write, "capture_benchmark_failed", error.to_string()).await?;
        }
      }
    }

    Err(error) => {
      send_error(write, "invalid_message", error.to_string()).await?;
    }
  }

  Ok(())
}

async fn send_json<W>(write: &mut W, message: &ServerMessage) -> Result<()>
where
  W: SinkExt<Message> + Unpin,
  W::Error: std::error::Error + Send + Sync + 'static,
{
  let text = serde_json::to_string(message)?;
  write.send(Message::Text(text)).await?;
  Ok(())
}

async fn send_error<W>(write: &mut W, code: &str, error_message: String) -> Result<()>
where
  W: SinkExt<Message> + Unpin,
  W::Error: std::error::Error + Send + Sync + 'static,
{
  let message = ServerMessage::Error {
    code: code.to_string(),
    message: error_message,
    timestamp: now_ms(),
  };
  send_json(write, &message).await
}
