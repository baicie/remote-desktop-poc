use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use uuid::Uuid;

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
  let (mut write, mut read) = ws.split();

  let hello = ServerMessage::ServerHello {
    server_name: "host-agent".to_string(),
    version: env!("CARGO_PKG_VERSION").to_string(),
    session_id: session_id.clone(),
    timestamp: now_ms(),
  };
  send_json(&mut write, &hello).await?;

  let mut stats_interval = tokio::time::interval(Duration::from_secs(1));

  loop {
    tokio::select! {
      _ = stats_interval.tick() => {
        let message = ServerMessage::Stats {
          uptime_ms: stats.uptime_ms(),
          active_connections: stats.active_connections(),
          timestamp: now_ms(),
        };
        send_json(&mut write, &message).await?;
      }
      message = read.next() => {
        match message {
          Some(Ok(Message::Text(text))) => {
            handle_text_message(&mut write, &text).await?;
          }
          Some(Ok(Message::Binary(bytes))) => {
            tracing::debug!(len = bytes.len(), "binary message ignored in phase 0");
          }
          Some(Ok(Message::Close(_))) | None => {
            tracing::info!(session_id = %session_id, "client disconnected");
            break;
          }
          Some(Ok(_)) => {}
          Some(Err(error)) => {
            return Err(error.into());
          }
        }
      }
    }
  }

  stats.connection_closed();
  Ok(())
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
      tracing::info!(client_timestamp = timestamp, "start_preview ignored in phase 0");
    }
    Ok(ClientMessage::StopPreview { timestamp }) => {
      tracing::info!(client_timestamp = timestamp, "stop_preview ignored in phase 0");
    }
    Err(error) => {
      let message = ServerMessage::Error {
        code: "invalid_message".to_string(),
        message: error.to_string(),
        timestamp: now_ms(),
      };
      send_json(write, &message).await?;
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
