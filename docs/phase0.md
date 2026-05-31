我看了下 baicie/remote-desktop-poc，当前仓库已经存在，但基本是空仓库：size: 0，默认分支是 main，你有完整 push/admin 权限。

所以 Phase 0 的目标不是做屏幕采集，而是先把项目骨架搭好，让后续 Phase 1 可以直接进入 capture 实现。

⸻

Phase 0 目标

Phase 0 只做四件事：

1. 建立 pnpm + Rust 双 workspace
2. 建立 Web Client 最小页面
3. 建立 Rust Host Agent 最小 WebSocket 服务
4. 定义第一版协议与开发脚本

验收标准：

pnpm install
pnpm dev
pnpm host:dev

能够做到：

1. Web Client 启动在 http://localhost:5173
2. Host Agent 启动在 ws://127.0.0.1:7878
3. Client 能连接 Host
4. Host 返回 hello / stats
5. Client 页面展示连接状态

⸻

Phase 0 后的目录结构

建议直接按这个结构初始化：

remote-desktop-poc/
├── apps/
│ └── client-web/
│ ├── src/
│ │ ├── App.tsx
│ │ ├── main.tsx
│ │ ├── index.css
│ │ ├── components/
│ │ │ ├── ConnectionPanel.tsx
│ │ │ └── StatsPanel.tsx
│ │ └── protocol/
│ │ └── messages.ts
│ ├── index.html
│ ├── package.json
│ ├── tsconfig.json
│ └── vite.config.ts
│
├── crates/
│ └── host-agent/
│ ├── src/
│ │ ├── main.rs
│ │ ├── server.rs
│ │ ├── protocol.rs
│ │ ├── stats.rs
│ │ └── config.rs
│ └── Cargo.toml
│
├── packages/
│ └── protocol/
│ ├── src/
│ │ └── index.ts
│ ├── package.json
│ └── tsconfig.json
│
├── docs/
│ ├── roadmap.md
│ ├── architecture.md
│ └── protocol.md
│
├── Cargo.toml
├── package.json
├── pnpm-workspace.yaml
├── README.md
├── .gitignore
└── .editorconfig

⸻

1. 根目录配置

package.json

{
"name": "remote-desktop-poc",
"version": "0.0.1",
"private": true,
"description": "Remote desktop technical proof of concept.",
"type": "module",
"scripts": {
"dev": "pnpm --filter @remote-desktop-poc/client-web dev",
"build": "pnpm --filter @remote-desktop-poc/client-web build",
"preview": "pnpm --filter @remote-desktop-poc/client-web preview",
"typecheck": "pnpm --filter @remote-desktop-poc/client-web typecheck",
"host:dev": "cargo run -p host-agent",
"host:check": "cargo check -p host-agent",
"check": "pnpm typecheck && cargo check --workspace"
},
"devDependencies": {
"@types/node": "^22.10.0",
"typescript": "^5.7.2"
},
"packageManager": "pnpm@9.15.0"
}

⸻

pnpm-workspace.yaml

packages:

- "apps/\*"
- "packages/\*"

⸻

Cargo.toml

[workspace]
members = [
"crates/host-agent"
]
resolver = "2"
[workspace.package]
edition = "2021"
license = "MIT"
repository = "https://github.com/baicie/remote-desktop-poc"
[workspace.dependencies]
anyhow = "1"
bytes = "1"
futures-util = "0.3"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tokio = { version = "1", features = ["full"] }
tokio-tungstenite = "0.24"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt"] }
uuid = { version = "1", features = ["v4"] }

⸻

.gitignore

node*modules
dist
target
.DS_Store
*.log
.env
.env.local
.vscode/\_
!.vscode/extensions.json

⸻

.editorconfig

root = true
[*]
charset = utf-8
end_of_line = lf
insert_final_newline = true
indent_style = space
indent_size = 2
[*.rs]
indent_size = 4

⸻

2. Web Client 实现

apps/client-web/package.json

{
"name": "@remote-desktop-poc/client-web",
"version": "0.0.1",
"private": true,
"type": "module",
"scripts": {
"dev": "vite --host 0.0.0.0",
"build": "tsc --noEmit && vite build",
"preview": "vite preview",
"typecheck": "tsc --noEmit"
},
"dependencies": {
"@remote-desktop-poc/protocol": "workspace:\*",
"@vitejs/plugin-react": "^4.3.4",
"vite": "^6.0.6",
"react": "^19.0.0",
"react-dom": "^19.0.0"
},
"devDependencies": {
"@types/react": "^19.0.1",
"@types/react-dom": "^19.0.2",
"typescript": "^5.7.2"
}
}

⸻

apps/client-web/index.html

<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <title>remote-desktop-poc</title>
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  </head>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>

⸻

apps/client-web/vite.config.ts

import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
export default defineConfig({
plugins: [react()],
server: {
port: 5173,
},
})

⸻

apps/client-web/tsconfig.json

{
"compilerOptions": {
"target": "ES2022",
"useDefineForClassFields": true,
"lib": ["DOM", "DOM.Iterable", "ES2022"],
"allowJs": false,
"skipLibCheck": true,
"esModuleInterop": true,
"allowSyntheticDefaultImports": true,
"strict": true,
"forceConsistentCasingInFileNames": true,
"module": "ESNext",
"moduleResolution": "Bundler",
"resolveJsonModule": true,
"isolatedModules": true,
"jsx": "react-jsx",
"noEmit": true
},
"include": ["src"]
}

⸻

apps/client-web/src/main.tsx

import React from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './App'
import './index.css'
createRoot(document.getElementById('root')!).render(
<React.StrictMode>
<App />
</React.StrictMode>,
)

⸻

apps/client-web/src/index.css

- {
  box-sizing: border-box;
  }
  html,
  body,
  #root {
  width: 100%;
  height: 100%;
  margin: 0;
  }
  body {
  font-family:
  Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI",
  sans-serif;
  background: #0a0a0a;
  color: #f5f5f5;
  }
  button,
  input {
  font: inherit;
  }
  .app {
  min-height: 100%;
  display: grid;
  grid-template-columns: 320px 1fr;
  }
  .sidebar {
  border-right: 1px solid #262626;
  padding: 16px;
  background: #111;
  }
  .workspace {
  padding: 16px;
  }
  .card {
  border: 1px solid #262626;
  border-radius: 12px;
  padding: 16px;
  background: #171717;
  }
  .card + .card {
  margin-top: 16px;
  }
  .input {
  width: 100%;
  padding: 10px 12px;
  color: #f5f5f5;
  border: 1px solid #333;
  border-radius: 8px;
  background: #0a0a0a;
  }
  .button {
  width: 100%;
  margin-top: 12px;
  padding: 10px 12px;
  color: #0a0a0a;
  border: none;
  border-radius: 8px;
  background: #f5f5f5;
  cursor: pointer;
  }
  .button.secondary {
  color: #f5f5f5;
  border: 1px solid #333;
  background: transparent;
  }
  .status {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  }
  .dot {
  width: 8px;
  height: 8px;
  border-radius: 999px;
  background: #737373;
  }
  .dot.connected {
  background: #22c55e;
  }
  .dot.connecting {
  background: #eab308;
  }
  .dot.error {
  background: #ef4444;
  }
  .log {
  margin-top: 16px;
  min-height: 360px;
  padding: 12px;
  overflow: auto;
  border: 1px solid #262626;
  border-radius: 12px;
  background: #050505;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 13px;
  line-height: 1.6;
  white-space: pre-wrap;
  }

⸻

apps/client-web/src/App.tsx

import { useCallback, useRef, useState } from 'react'
import type {
ClientMessage,
ServerMessage,
} from '@remote-desktop-poc/protocol'
import { ConnectionPanel } from './components/ConnectionPanel'
import { StatsPanel } from './components/StatsPanel'
type ConnectionState = 'idle' | 'connecting' | 'connected' | 'error'
export function App() {
const wsRef = useRef<WebSocket | null>(null)
const [url, setUrl] = useState('ws://127.0.0.1:7878')
const [state, setState] = useState<ConnectionState>('idle')
const [logs, setLogs] = useState<string[]>([])
const [lastMessage, setLastMessage] = useState<ServerMessage | null>(null)
const appendLog = useCallback((message: string) => {
const time = new Date().toLocaleTimeString()
setLogs(prev => [`[${time}] ${message}`, ...prev].slice(0, 100))
}, [])
const send = useCallback((message: ClientMessage) => {
const ws = wsRef.current
if (!ws || ws.readyState !== WebSocket.OPEN) {
appendLog('send skipped: websocket is not open')
return
}
ws.send(JSON.stringify(message))
}, [appendLog])
const connect = useCallback(() => {
if (wsRef.current) {
wsRef.current.close()
wsRef.current = null
}
setState('connecting')
appendLog(`connecting to ${url}`)
const ws = new WebSocket(url)
wsRef.current = ws
ws.onopen = () => {
setState('connected')
appendLog('connected')
send({
type: 'client_hello',
clientName: 'client-web',
version: '0.0.1',
timestamp: Date.now(),
})
}
ws.onmessage = event => {
if (typeof event.data !== 'string') {
appendLog(`received binary message: ${event.data.byteLength} bytes`)
return
}
try {
const message = JSON.parse(event.data) as ServerMessage
setLastMessage(message)
appendLog(`received: ${message.type}`)
} catch (error) {
appendLog(`failed to parse message: ${String(error)}`)
}
}
ws.onerror = () => {
setState('error')
appendLog('websocket error')
}
ws.onclose = event => {
setState(prev => (prev === 'error' ? prev : 'idle'))
appendLog(`closed: code=${event.code}, reason=${event.reason || '-'}`)
}
}, [appendLog, send, url])
const disconnect = useCallback(() => {
wsRef.current?.close()
wsRef.current = null
setState('idle')
appendLog('manual disconnect')
}, [appendLog])
const ping = useCallback(() => {
send({
type: 'ping',
timestamp: Date.now(),
})
}, [send])
return (

<main className="app">
<aside className="sidebar">
<ConnectionPanel
          url={url}
          state={state}
          onUrlChange={setUrl}
          onConnect={connect}
          onDisconnect={disconnect}
          onPing={ping}
        />
<StatsPanel lastMessage={lastMessage} />
</aside>
<section className="workspace">
<div className="card">
<h1>remote-desktop-poc</h1>
<p>
Phase 0 only verifies project bootstrap, WebSocket connection,
protocol handshake, and basic runtime stats.
</p>
</div>
<div className="log">
{logs.length === 0 ? 'No logs yet.' : logs.join('\n')}
</div>
</section>
</main>
)
}

⸻

apps/client-web/src/components/ConnectionPanel.tsx

type Props = {
url: string
state: 'idle' | 'connecting' | 'connected' | 'error'
onUrlChange: (url: string) => void
onConnect: () => void
onDisconnect: () => void
onPing: () => void
}
export function ConnectionPanel(props: Props) {
const connected = props.state === 'connected'
return (

<div className="card">
<h2>Connection</h2>
<p className="status">
<span className={`dot ${props.state}`} />
{props.state}
</p>
<label>
<p>Host WebSocket URL</p>
<input
className="input"
value={props.url}
onChange={event => props.onUrlChange(event.target.value)}
/>
</label>
{!connected ? (
<button className="button" onClick={props.onConnect}>
Connect
</button>
) : (
<>
<button className="button" onClick={props.onPing}>
Ping
</button>
<button className="button secondary" onClick={props.onDisconnect}>
Disconnect
</button>
</>
)}
</div>
)
}

⸻

apps/client-web/src/components/StatsPanel.tsx

import type { ServerMessage } from '@remote-desktop-poc/protocol'
type Props = {
lastMessage: ServerMessage | null
}
export function StatsPanel(props: Props) {
return (

<div className="card">
<h2>Last Message</h2>
<pre>
{props.lastMessage
? JSON.stringify(props.lastMessage, null, 2)
: 'No message'}
</pre>
</div>
)
}

⸻

3. 共享协议包

packages/protocol/package.json

{
"name": "@remote-desktop-poc/protocol",
"version": "0.0.1",
"private": true,
"type": "module",
"exports": {
".": "./src/index.ts"
},
"devDependencies": {
"typescript": "^5.7.2"
}
}

⸻

packages/protocol/tsconfig.json

{
"compilerOptions": {
"target": "ES2022",
"lib": ["ES2022", "DOM"],
"module": "ESNext",
"moduleResolution": "Bundler",
"strict": true,
"noEmit": true
},
"include": ["src"]
}

⸻

packages/protocol/src/index.ts

export type ClientHelloMessage = {
type: 'client_hello'
clientName: string
version: string
timestamp: number
}
export type PingMessage = {
type: 'ping'
timestamp: number
}
export type StartPreviewMessage = {
type: 'start_preview'
timestamp: number
}
export type StopPreviewMessage = {
type: 'stop_preview'
timestamp: number
}
export type ClientMessage =
| ClientHelloMessage
| PingMessage
| StartPreviewMessage
| StopPreviewMessage
export type ServerHelloMessage = {
type: 'server_hello'
serverName: string
version: string
sessionId: string
timestamp: number
}
export type PongMessage = {
type: 'pong'
timestamp: number
clientTimestamp: number
}
export type ServerStatsMessage = {
type: 'stats'
uptimeMs: number
activeConnections: number
timestamp: number
}
export type ServerErrorMessage = {
type: 'error'
code: string
message: string
timestamp: number
}
export type ServerMessage =
| ServerHelloMessage
| PongMessage
| ServerStatsMessage
| ServerErrorMessage

⸻

4. Host Agent 实现

crates/host-agent/Cargo.toml

[package]
name = "host-agent"
version = "0.0.1"
edition.workspace = true
license.workspace = true
repository.workspace = true
[dependencies]
anyhow.workspace = true
futures-util.workspace = true
serde.workspace = true
serde_json.workspace = true
thiserror.workspace = true
tokio.workspace = true
tokio-tungstenite.workspace = true
tracing.workspace = true
tracing-subscriber.workspace = true
uuid.workspace = true

⸻

crates/host-agent/src/main.rs

mod config;
mod protocol;
mod server;
mod stats;
use anyhow::Result;
use config::HostConfig; #[tokio::main]
async fn main() -> Result<()> {
init*tracing();
let config = HostConfig::from_env();
tracing::info!(
listen_addr = %config.listen_addr,
"remote desktop poc host-agent starting"
);
server::run(config).await
}
fn init_tracing() {
use tracing_subscriber::{fmt, EnvFilter};
let filter = EnvFilter::try_from_default_env()
.unwrap_or_else(|*| EnvFilter::new("host_agent=debug,info"));
fmt()
.with_env_filter(filter)
.with_target(true)
.compact()
.init();
}

⸻

crates/host-agent/src/config.rs

#[derive(Debug, Clone)]
pub struct HostConfig {
pub listen*addr: String,
}
impl HostConfig {
pub fn from_env() -> Self {
let listen_addr = std::env::var("RDP_POC_LISTEN")
.unwrap_or_else(|*| "127.0.0.1:7878".to_string());
Self { listen_addr }
}
}

⸻

crates/host-agent/src/protocol.rs

use serde::{Deserialize, Serialize}; #[derive(Debug, Deserialize)] #[serde(tag = "type")]
pub enum ClientMessage { #[serde(rename = "client_hello")]
ClientHello { #[serde(rename = "clientName")]
client_name: String,
version: String,
timestamp: u64,
}, #[serde(rename = "ping")]
Ping {
timestamp: u64,
}, #[serde(rename = "start_preview")]
StartPreview {
timestamp: u64,
}, #[serde(rename = "stop_preview")]
StopPreview {
timestamp: u64,
},
} #[derive(Debug, Serialize)] #[serde(tag = "type")]
pub enum ServerMessage { #[serde(rename = "server_hello")]
ServerHello { #[serde(rename = "serverName")]
server_name: String,
version: String, #[serde(rename = "sessionId")]
session_id: String,
timestamp: u64,
}, #[serde(rename = "pong")]
Pong {
timestamp: u64, #[serde(rename = "clientTimestamp")]
client_timestamp: u64,
}, #[serde(rename = "stats")]
Stats { #[serde(rename = "uptimeMs")]
uptime_ms: u128, #[serde(rename = "activeConnections")]
active_connections: usize,
timestamp: u64,
}, #[serde(rename = "error")]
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

⸻

crates/host-agent/src/stats.rs

use std::sync::{
atomic::{AtomicUsize, Ordering},
Arc,
};
use std::time::Instant; #[derive(Debug)]
pub struct RuntimeStats {
started_at: Instant,
active_connections: AtomicUsize,
}
impl RuntimeStats {
pub fn new() -> Arc<Self> {
Arc::new(Self {
started_at: Instant::now(),
active_connections: AtomicUsize::new(0),
})
}
pub fn connection_opened(&self) {
self.active_connections.fetch_add(1, Ordering::Relaxed);
}
pub fn connection_closed(&self) {
self.active_connections.fetch_sub(1, Ordering::Relaxed);
}
pub fn uptime_ms(&self) -> u128 {
self.started_at.elapsed().as_millis()
}
pub fn active_connections(&self) -> usize {
self.active_connections.load(Ordering::Relaxed)
}
}

⸻

crates/host-agent/src/server.rs

use std::sync::Arc;
use std::time::Duration;
use anyhow::{Context, Result};
use futures\*util::{SinkExt, StreamExt};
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

- = stats*interval.tick() => {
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
  Some(Ok(Message::Close(*))) | None => {
  tracing::info!(session*id = %session_id, "client disconnected");
  break;
  }
  Some(Ok(*)) => {}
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

⸻

5. 文档

README.md

# remote-desktop-poc

A technical proof of concept for a remote desktop pipeline.

## Goal

Validate the core remote desktop chain:

````txt
screen capture
  -> encode
  -> transport
  -> render
  -> input return
  -> input injection

Phase 0

Phase 0 only validates:

* workspace bootstrap
* Web Client bootstrap
* Host Agent bootstrap
* WebSocket connection
* protocol handshake
* runtime stats

It does not implement screen capture yet.

Development

Install dependencies:

pnpm install

Run Web Client:

pnpm dev

Run Host Agent:

pnpm host:dev

Open:

http://localhost:5173

Default Host Agent WebSocket URL:

ws://127.0.0.1:7878

Roadmap

* Phase 0: bootstrap
* Phase 1: screen capture benchmark
* Phase 2: WebSocket + JPEG preview
* Phase 3: input control
* Phase 4: benchmark panel
* Phase 5: WebRTC transport
* Phase 6: H.264 / hardware encoding

---
## `docs/architecture.md`
```md
# Architecture
## Phase 0 Architecture
```txt
┌──────────────────────────────┐
│        Client Web             │
│  React + Vite                 │
│                              │
│  ConnectionPanel              │
│  StatsPanel                   │
└───────────────┬──────────────┘
                │ WebSocket JSON
┌───────────────▼──────────────┐
│        Host Agent             │
│  Rust + Tokio                 │
│                              │
│  WebSocket Server             │
│  Protocol Handler             │
│  Runtime Stats                │
└──────────────────────────────┘

Future Architecture

Host Agent
  capture
  encode
  transport
  input injection
Client
  decode
  render
  input capture
Signal / Relay
  WebRTC signaling
  TURN / relay fallback
---
## `docs/protocol.md`
```md
# Protocol
## Phase 0
All Phase 0 messages are JSON text messages over WebSocket.
## Client -> Server
### client_hello
```json
{
  "type": "client_hello",
  "clientName": "client-web",
  "version": "0.0.1",
  "timestamp": 1730000000000
}

ping

{
  "type": "ping",
  "timestamp": 1730000000000
}

Server -> Client

server_hello

{
  "type": "server_hello",
  "serverName": "host-agent",
  "version": "0.0.1",
  "sessionId": "uuid",
  "timestamp": 1730000000000
}

pong

{
  "type": "pong",
  "timestamp": 1730000000100,
  "clientTimestamp": 1730000000000
}

stats

{
  "type": "stats",
  "uptimeMs": 1000,
  "activeConnections": 1,
  "timestamp": 1730000000100
}
---
## `docs/roadmap.md`
```md
# Roadmap
## Phase 0: Bootstrap
Goal:
- initialize workspace
- initialize host-agent
- initialize client-web
- connect client to host through WebSocket
- exchange hello / ping / stats messages
Exit criteria:
- `pnpm dev` starts client
- `pnpm host:dev` starts host
- client can connect to `ws://127.0.0.1:7878`
- client can display server messages
## Phase 1: Screen Capture Benchmark
Goal:
- implement capture trait
- implement Windows capture adapter
- capture primary display
- save screenshot
- print capture FPS and capture cost
## Phase 2: WebSocket + JPEG Preview
Goal:
- encode captured frames to JPEG
- send binary frames over WebSocket
- render frames to canvas
- display FPS and latency
## Phase 3: Input Control
Goal:
- capture mouse/keyboard events on client
- send input messages to host
- inject input on Windows host

⸻

6. Phase 0 验收命令

初始化后执行：

pnpm install
pnpm host:check
pnpm typecheck
pnpm dev
pnpm host:dev

浏览器打开：

http://localhost:5173

点击 Connect 后应该看到：

server_hello
stats

点击 Ping 后应该看到：

pong

⸻

7. Phase 0 不要做什么

这一阶段不要做：

screen capture
JPEG encode
canvas frame render
mouse injection
keyboard injection
WebRTC
Tauri
TURN/Relay
token auth

原因是现在仓库是空的，第一步应该先保证：

工程能跑
前后端能连
协议能通
日志能看

否则后面屏幕采集、WebRTC、输入注入都会混在一起，不好排查。

⸻

8. 建议提交信息

git checkout -b feat/phase-0-bootstrap
git add .
git commit -m "feat: bootstrap remote desktop poc"

PR title：

feat: bootstrap remote desktop poc

PR description：

## Summary
Bootstrap remote-desktop-poc Phase 0.
## Changes
- add pnpm workspace
- add Rust workspace
- add client-web app
- add host-agent crate
- add WebSocket JSON protocol
- add hello / ping / stats messages
- add architecture and protocol docs
## Validation
- pnpm install
- pnpm typecheck
- cargo check --workspace
- pnpm dev
- pnpm host:dev

⸻

9. 下一步 Phase 1 预留点

Phase 0 完成后，Phase 1 可以直接新增：

crates/host-agent/src/capture/
  mod.rs
  mock.rs
  windows.rs

核心 trait：

pub trait ScreenCapturer {
    fn capture_frame(&mut self) -> anyhow::Result<CapturedFrame>;
}

然后 Host Agent 增加：

capture benchmark command
save screenshot command
capture FPS stats

⸻

最终结论：

当前仓库是空的，所以 Phase 0 应该先搭工程底座：pnpm workspace + Rust workspace + Web Client + Host Agent + WebSocket 协议。不要急着做屏幕采集。等这套最小链路稳定后，再进入 Phase 1 的 Windows 屏幕采集基准验证。
````
