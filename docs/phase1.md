下面给你 **Phase 1：屏幕采集基准验证** 的详细设计与代码草案。

我看了当前仓库，Phase 0 已经基本落地：根目录已有 `dev / host:dev / host:check / check` 脚本，Host 端已经有 Rust workspace 和 `host-agent`，并且 Host 现在已经能跑 WebSocket、发送 `server_hello / stats / pong`。  

---

# Phase 1 定位

Phase 1 **不做远程画面预览**，只做：

```txt
Host 侧屏幕采集
保存截图
采集性能 benchmark
把采集结果通过 WebSocket JSON 返回给 Client
```

也就是说，这一阶段验证的是：

```txt
Host 能不能稳定拿到桌面帧？
1080p/2K 下采集耗时是多少？
连续采集 10s/30s 是否稳定？
是否能保存一张真实截图？
```

暂时不做：

```txt
JPEG 推流
Canvas 实时渲染
鼠标键盘控制
WebRTC
H.264
输入注入
```

---

# 当前代码基线

现在 Host 端 `protocol.rs` 已经有：

```txt
client_hello
ping
start_preview
stop_preview
```

但 `start_preview / stop_preview` 在 server 里只是打印 ignored。 

Phase 1 我建议新增几个更明确的协议，不要直接滥用 `start_preview`：

```txt
list_displays
capture_once
capture_benchmark
```

对应返回：

```txt
display_list
capture_saved
capture_benchmark_result
```

这样 Phase 2 再让 `start_preview` 真正变成实时预览。

---

# Phase 1 目标

## 必须完成

```txt
1. 新增 capture 模块
2. 支持枚举显示器
3. 支持采集主显示器一帧
4. 支持保存截图到 artifacts/captures/
5. 支持执行采集 benchmark
6. Client 能点击按钮触发 list/capture/benchmark
7. Host 返回采集结果 JSON
```

## 验收标准

```txt
pnpm host:dev
pnpm dev

浏览器连接 ws://127.0.0.1:7878 后：

1. 点击 List Displays，能看到显示器列表
2. 点击 Capture Once，能在 artifacts/captures/ 下生成 png
3. 点击 Benchmark，能返回：
   - frames
   - avg_capture_ms
   - min_capture_ms
   - max_capture_ms
   - fps
   - width
   - height
```

---

# Phase 1 目录变更

建议新增：

```txt
crates/host-agent/src/
├── capture/
│   ├── mod.rs
│   ├── screenshots_backend.rs
│   └── mock.rs
├── benchmark.rs
```

修改：

```txt
crates/host-agent/src/main.rs
crates/host-agent/src/protocol.rs
crates/host-agent/src/server.rs
crates/host-agent/Cargo.toml
Cargo.toml
packages/protocol/src/index.ts
apps/client-web/src/App.tsx
apps/client-web/src/components/CapturePanel.tsx
```

---

# 1. Cargo 依赖调整

当前 workspace 依赖里还没有截图相关依赖，只有 `anyhow / serde / tokio / tokio-tungstenite / tracing / uuid` 这些基础能力。

## 修改根目录 `Cargo.toml`

增加：

```toml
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

# Phase 1
screenshots = "0.8"
```

> `screenshots` 只作为 Phase 1 快速验证方案。后续 Phase 2/Phase 6 再考虑 Windows Graphics Capture / DXGI / 硬件编码路线。

## 修改 `crates/host-agent/Cargo.toml`

当前 `host-agent` 依赖也只有基础 WebSocket/Serde/Tokio 等。

增加：

```toml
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

# Phase 1
screenshots.workspace = true
```

---

# 2. Host 入口修改

## 修改 `crates/host-agent/src/main.rs`

当前 main 只注册了 `config / protocol / server / stats`。

改成：

```rust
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

  let filter =
    EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("host_agent=debug,info"));

  fmt()
    .with_env_filter(filter)
    .with_target(true)
    .compact()
    .init();
}
```

---

# 3. 新增 capture 模块

## `crates/host-agent/src/capture/mod.rs`

```rust
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Instant;

pub mod mock;
pub mod screenshots_backend;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PixelFormat {
  Rgba8,
  Bgra8,
  Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayInfo {
  pub id: u32,
  pub name: String,
  pub x: i32,
  pub y: i32,
  pub width: u32,
  pub height: u32,
  pub scale_factor: f64,
  pub primary: bool,
}

#[derive(Debug, Clone)]
pub struct CapturedFrame {
  pub display_id: u32,
  pub width: u32,
  pub height: u32,
  pub pixel_format: PixelFormat,
  pub data: Vec<u8>,
  pub capture_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureOnceResult {
  pub display_id: u32,
  pub width: u32,
  pub height: u32,
  pub capture_ms: f64,
  pub output_path: String,
  pub timestamp: u64,
}

pub trait ScreenCapturer {
  fn display_info(&self) -> DisplayInfo;

  fn capture_frame(&mut self) -> Result<CapturedFrame>;

  fn save_png(&mut self, output_path: &Path) -> Result<CaptureOnceResult>;
}

#[derive(Debug, Clone)]
pub struct CaptureOptions {
  pub display_id: Option<u32>,
}

pub fn list_displays() -> Result<Vec<DisplayInfo>> {
  screenshots_backend::list_displays()
}

pub fn create_capturer(options: CaptureOptions) -> Result<Box<dyn ScreenCapturer + Send>> {
  screenshots_backend::ScreenshotsCapturer::new(options.display_id)
    .map(|capturer| Box::new(capturer) as Box<dyn ScreenCapturer + Send>)
}

pub fn default_capture_dir() -> PathBuf {
  PathBuf::from("artifacts").join("captures")
}

pub fn capture_once(display_id: Option<u32>, output_dir: Option<PathBuf>) -> Result<CaptureOnceResult> {
  let output_dir = output_dir.unwrap_or_else(default_capture_dir);
  std::fs::create_dir_all(&output_dir)?;

  let mut capturer = create_capturer(CaptureOptions { display_id })?;
  let display = capturer.display_info();

  let file_name = format!(
    "capture-display-{}-{}.png",
    display.id,
    crate::protocol::now_ms()
  );

  let output_path = output_dir.join(file_name);
  capturer.save_png(&output_path)
}

pub fn measure_once<F, T>(f: F) -> Result<(T, f64)>
where
  F: FnOnce() -> Result<T>,
{
  let started_at = Instant::now();
  let result = f()?;
  let elapsed = started_at.elapsed().as_secs_f64() * 1000.0;
  Ok((result, elapsed))
}
```

---

## `crates/host-agent/src/capture/screenshots_backend.rs`

```rust
use anyhow::{anyhow, Result};
use screenshots::Screen;
use std::path::Path;

use super::{measure_once, CaptureOnceResult, CapturedFrame, DisplayInfo, PixelFormat, ScreenCapturer};

pub fn list_displays() -> Result<Vec<DisplayInfo>> {
  let screens = Screen::all()?;

  let displays = screens
    .into_iter()
    .enumerate()
    .map(|(index, screen)| {
      let info = screen.display_info;

      DisplayInfo {
        id: info.id,
        name: format!("Display {}", info.id),
        x: info.x,
        y: info.y,
        width: info.width,
        height: info.height,
        scale_factor: info.scale_factor,
        primary: index == 0,
      }
    })
    .collect();

  Ok(displays)
}

pub struct ScreenshotsCapturer {
  screen: Screen,
  display_info: DisplayInfo,
}

impl ScreenshotsCapturer {
  pub fn new(display_id: Option<u32>) -> Result<Self> {
    let screens = Screen::all()?;

    let selected = match display_id {
      Some(display_id) => screens
        .into_iter()
        .find(|screen| screen.display_info.id == display_id)
        .ok_or_else(|| anyhow!("display not found: {}", display_id))?,

      None => screens
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("no display found"))?,
    };

    let info = selected.display_info;

    let display_info = DisplayInfo {
      id: info.id,
      name: format!("Display {}", info.id),
      x: info.x,
      y: info.y,
      width: info.width,
      height: info.height,
      scale_factor: info.scale_factor,
      primary: display_id.is_none(),
    };

    Ok(Self {
      screen: selected,
      display_info,
    })
  }
}

impl ScreenCapturer for ScreenshotsCapturer {
  fn display_info(&self) -> DisplayInfo {
    self.display_info.clone()
  }

  fn capture_frame(&mut self) -> Result<CapturedFrame> {
    let display_id = self.display_info.id;

    let (image, capture_ms) = measure_once(|| {
      let image = self.screen.capture()?;
      Ok(image)
    })?;

    let width = image.width();
    let height = image.height();
    let data = image.as_raw().to_vec();

    Ok(CapturedFrame {
      display_id,
      width,
      height,
      pixel_format: PixelFormat::Rgba8,
      data,
      capture_ms,
    })
  }

  fn save_png(&mut self, output_path: &Path) -> Result<CaptureOnceResult> {
    let display_id = self.display_info.id;

    let (image, capture_ms) = measure_once(|| {
      let image = self.screen.capture()?;
      Ok(image)
    })?;

    let width = image.width();
    let height = image.height();

    image.save(output_path)?;

    Ok(CaptureOnceResult {
      display_id,
      width,
      height,
      capture_ms,
      output_path: output_path.to_string_lossy().to_string(),
      timestamp: crate::protocol::now_ms(),
    })
  }
}
```

---

## `crates/host-agent/src/capture/mock.rs`

这个 mock 后面做测试会有用。

```rust
use anyhow::Result;
use std::path::Path;

use super::{CaptureOnceResult, CapturedFrame, DisplayInfo, PixelFormat, ScreenCapturer};

pub struct MockCapturer {
  display_info: DisplayInfo,
}

impl MockCapturer {
  pub fn new() -> Self {
    Self {
      display_info: DisplayInfo {
        id: 0,
        name: "Mock Display".to_string(),
        x: 0,
        y: 0,
        width: 1280,
        height: 720,
        scale_factor: 1.0,
        primary: true,
      },
    }
  }
}

impl ScreenCapturer for MockCapturer {
  fn display_info(&self) -> DisplayInfo {
    self.display_info.clone()
  }

  fn capture_frame(&mut self) -> Result<CapturedFrame> {
    let width = self.display_info.width;
    let height = self.display_info.height;
    let data = vec![0; width as usize * height as usize * 4];

    Ok(CapturedFrame {
      display_id: self.display_info.id,
      width,
      height,
      pixel_format: PixelFormat::Rgba8,
      data,
      capture_ms: 0.1,
    })
  }

  fn save_png(&mut self, output_path: &Path) -> Result<CaptureOnceResult> {
    std::fs::write(output_path, [])?;

    Ok(CaptureOnceResult {
      display_id: self.display_info.id,
      width: self.display_info.width,
      height: self.display_info.height,
      capture_ms: 0.1,
      output_path: output_path.to_string_lossy().to_string(),
      timestamp: crate::protocol::now_ms(),
    })
  }
}
```

---

# 4. 新增 benchmark 模块

## `crates/host-agent/src/benchmark.rs`

```rust
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::thread;
use std::time::{Duration, Instant};

use crate::capture::{create_capturer, CaptureOptions};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureBenchmarkOptions {
  pub display_id: Option<u32>,
  pub duration_ms: u64,
  pub target_fps: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureBenchmarkReport {
  pub display_id: u32,
  pub width: u32,
  pub height: u32,

  pub duration_ms: u64,
  pub target_fps: u32,

  pub frames: u64,
  pub fps: f64,

  pub avg_capture_ms: f64,
  pub min_capture_ms: f64,
  pub max_capture_ms: f64,

  pub avg_frame_bytes: f64,
  pub total_frame_bytes: u64,

  pub started_at: u64,
  pub ended_at: u64,
}

pub fn run_capture_benchmark(options: CaptureBenchmarkOptions) -> Result<CaptureBenchmarkReport> {
  let started_at = crate::protocol::now_ms();

  let duration = Duration::from_millis(options.duration_ms.max(1000));
  let target_fps = options.target_fps.clamp(1, 120);
  let frame_interval = Duration::from_secs_f64(1.0 / target_fps as f64);

  let mut capturer = create_capturer(CaptureOptions {
    display_id: options.display_id,
  })?;

  let display = capturer.display_info();

  let benchmark_started_at = Instant::now();

  let mut frames = 0_u64;
  let mut total_capture_ms = 0.0_f64;
  let mut min_capture_ms = f64::MAX;
  let mut max_capture_ms = 0.0_f64;
  let mut total_frame_bytes = 0_u64;

  while benchmark_started_at.elapsed() < duration {
    let loop_started_at = Instant::now();

    let frame = capturer.capture_frame()?;

    frames += 1;
    total_capture_ms += frame.capture_ms;
    min_capture_ms = min_capture_ms.min(frame.capture_ms);
    max_capture_ms = max_capture_ms.max(frame.capture_ms);
    total_frame_bytes += frame.data.len() as u64;

    let elapsed = loop_started_at.elapsed();
    if elapsed < frame_interval {
      thread::sleep(frame_interval - elapsed);
    }
  }

  let real_duration = benchmark_started_at.elapsed();
  let real_duration_ms = real_duration.as_millis() as u64;
  let fps = frames as f64 / real_duration.as_secs_f64();

  let avg_capture_ms = if frames == 0 {
    0.0
  } else {
    total_capture_ms / frames as f64
  };

  let avg_frame_bytes = if frames == 0 {
    0.0
  } else {
    total_frame_bytes as f64 / frames as f64
  };

  Ok(CaptureBenchmarkReport {
    display_id: display.id,
    width: display.width,
    height: display.height,

    duration_ms: real_duration_ms,
    target_fps,

    frames,
    fps,

    avg_capture_ms,
    min_capture_ms: if min_capture_ms == f64::MAX { 0.0 } else { min_capture_ms },
    max_capture_ms,

    avg_frame_bytes,
    total_frame_bytes,

    started_at,
    ended_at: crate::protocol::now_ms(),
  })
}
```

---

# 5. Rust 协议扩展

## 修改 `crates/host-agent/src/protocol.rs`

当前 `ServerMessage` 只有 `server_hello / pong / stats / error`。

扩展为：

```rust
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
```

---

# 6. 修改 server 处理逻辑

## `crates/host-agent/src/server.rs`

核心是给 `handle_text_message` 增加三个 match：

```rust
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

// run 和 handle_client 保持你当前结构即可。
// 主要替换 handle_text_message。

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

      let result = tokio::task::spawn_blocking(move || run_capture_benchmark(options)).await?;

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

async fn send_error<W>(write: &mut W, code: &str, message: String) -> Result<()>
where
  W: SinkExt<Message> + Unpin,
  W::Error: std::error::Error + Send + Sync + 'static,
{
  let message = ServerMessage::Error {
    code: code.to_string(),
    message,
    timestamp: now_ms(),
  };

  send_json(write, &message).await
}
```

注意：你当前 `server.rs` 的结构是 `run -> handle_client -> handle_text_message -> send_json`，可以直接沿用，不需要重构整个 server。

---

# 7. TS 协议扩展

## 修改 `packages/protocol/src/index.ts`

当前 TS 协议里也只有 hello/ping/start/stop/stats/error。

改成：

```ts
export type ClientHelloMessage = {
  type: 'client_hello';
  clientName: string;
  version: string;
  timestamp: number;
};

export type PingMessage = {
  type: 'ping';
  timestamp: number;
};

export type StartPreviewMessage = {
  type: 'start_preview';
  timestamp: number;
};

export type StopPreviewMessage = {
  type: 'stop_preview';
  timestamp: number;
};

export type ListDisplaysMessage = {
  type: 'list_displays';
  timestamp: number;
};

export type CaptureOnceMessage = {
  type: 'capture_once';
  displayId?: number;
  outputDir?: string;
  timestamp: number;
};

export type CaptureBenchmarkMessage = {
  type: 'capture_benchmark';
  displayId?: number;
  durationMs: number;
  targetFps: number;
  timestamp: number;
};

export type ClientMessage =
  | ClientHelloMessage
  | PingMessage
  | StartPreviewMessage
  | StopPreviewMessage
  | ListDisplaysMessage
  | CaptureOnceMessage
  | CaptureBenchmarkMessage;

export type ServerHelloMessage = {
  type: 'server_hello';
  serverName: string;
  version: string;
  sessionId: string;
  timestamp: number;
};

export type PongMessage = {
  type: 'pong';
  timestamp: number;
  clientTimestamp: number;
};

export type ServerStatsMessage = {
  type: 'stats';
  uptimeMs: number;
  activeConnections: number;
  timestamp: number;
};

export type DisplayInfo = {
  id: number;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  scale_factor: number;
  primary: boolean;
};

export type DisplayListMessage = {
  type: 'display_list';
  displays: DisplayInfo[];
  timestamp: number;
};

export type CaptureOnceResult = {
  display_id: number;
  width: number;
  height: number;
  capture_ms: number;
  output_path: string;
  timestamp: number;
};

export type CaptureSavedMessage = {
  type: 'capture_saved';
  result: CaptureOnceResult;
  timestamp: number;
};

export type CaptureBenchmarkReport = {
  display_id: number;
  width: number;
  height: number;

  duration_ms: number;
  target_fps: number;

  frames: number;
  fps: number;

  avg_capture_ms: number;
  min_capture_ms: number;
  max_capture_ms: number;

  avg_frame_bytes: number;
  total_frame_bytes: number;

  started_at: number;
  ended_at: number;
};

export type CaptureBenchmarkResultMessage = {
  type: 'capture_benchmark_result';
  report: CaptureBenchmarkReport;
  timestamp: number;
};

export type ServerErrorMessage = {
  type: 'error';
  code: string;
  message: string;
  timestamp: number;
};

export type ServerMessage =
  | ServerHelloMessage
  | PongMessage
  | ServerStatsMessage
  | DisplayListMessage
  | CaptureSavedMessage
  | CaptureBenchmarkResultMessage
  | ServerErrorMessage;
```

---

# 8. 前端新增 CapturePanel

现在 `App.tsx` 已经有 `send(message: ClientMessage)`，并且 Ping 就是通过这个函数发出去的。 

所以 Phase 1 只要加一个 `CapturePanel`。

## 新增 `apps/client-web/src/components/CapturePanel.tsx`

```tsx
import type { ServerMessage } from '@remote-desktop-poc/protocol';

type Props = {
  connected: boolean;
  lastMessage: ServerMessage | null;
  onListDisplays: () => void;
  onCaptureOnce: () => void;
  onBenchmark: () => void;
};

export function CapturePanel(props: Props) {
  const disabled = !props.connected;

  return (
    <div className="card">
      <h2>Capture</h2>

      <button className="button secondary" disabled={disabled} onClick={props.onListDisplays}>
        List Displays
      </button>

      <button className="button secondary" disabled={disabled} onClick={props.onCaptureOnce}>
        Capture Once
      </button>

      <button className="button secondary" disabled={disabled} onClick={props.onBenchmark}>
        Benchmark 10s / 30 FPS
      </button>

      {props.lastMessage?.type === 'display_list' && (
        <pre>{JSON.stringify(props.lastMessage.displays, null, 2)}</pre>
      )}

      {props.lastMessage?.type === 'capture_saved' && (
        <pre>{JSON.stringify(props.lastMessage.result, null, 2)}</pre>
      )}

      {props.lastMessage?.type === 'capture_benchmark_result' && (
        <pre>{JSON.stringify(props.lastMessage.report, null, 2)}</pre>
      )}
    </div>
  );
}
```

---

## 修改 `apps/client-web/src/App.tsx`

新增 import：

```tsx
import { CapturePanel } from './components/CapturePanel';
```

在 `App` 内新增三个方法：

```tsx
const listDisplays = useCallback(() => {
  send({
    type: 'list_displays',
    timestamp: Date.now(),
  });
}, [send]);

const captureOnce = useCallback(() => {
  send({
    type: 'capture_once',
    timestamp: Date.now(),
  });
}, [send]);

const benchmark = useCallback(() => {
  send({
    type: 'capture_benchmark',
    durationMs: 10_000,
    targetFps: 30,
    timestamp: Date.now(),
  });
}, [send]);
```

然后在 sidebar 里加：

```tsx
<CapturePanel
  connected={state === 'connected'}
  lastMessage={lastMessage}
  onListDisplays={listDisplays}
  onCaptureOnce={captureOnce}
  onBenchmark={benchmark}
/>
```

放在：

```tsx
<ConnectionPanel ... />
<CapturePanel ... />
<StatsPanel lastMessage={lastMessage} />
```

之间即可。

---

# 9. 样式补充

当前按钮样式已经有 `.button` 和 `.button.secondary`，只需要补 disabled：

```css
.button:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
```

---

# 10. Benchmark 脚本

新增：

## `scripts/bench-capture.ps1`

```powershell
$env:RUST_LOG = "host_agent=debug,info"
cargo run -p host-agent
```

后续也可以做 CLI 子命令，但 Phase 1 先通过 WebSocket 触发就够了。

---

# 11. Phase 1 测试流程

启动 Host：

```bash
pnpm host:dev
```

启动 Client：

```bash
pnpm dev
```

浏览器打开：

```txt
http://localhost:5173
```

操作：

```txt
1. Connect
2. List Displays
3. Capture Once
4. Benchmark 10s / 30 FPS
```

检查文件：

```txt
artifacts/captures/
```

应该出现类似：

```txt
capture-display-1-1760000000000.png
```

Benchmark 结果示例：

```json
{
  "display_id": 1,
  "width": 1920,
  "height": 1080,
  "duration_ms": 10024,
  "target_fps": 30,
  "frames": 300,
  "fps": 29.92,
  "avg_capture_ms": 7.4,
  "min_capture_ms": 4.1,
  "max_capture_ms": 18.2,
  "avg_frame_bytes": 8294400,
  "total_frame_bytes": 2488320000,
  "started_at": 1760000000000,
  "ended_at": 1760000010024
}
```

---

# 12. Phase 1 成功判断

## 可继续进入 Phase 2 的标准

```txt
1080p:
  avg_capture_ms <= 15ms
  fps >= 30
  连续 10s benchmark 不崩

2K:
  avg_capture_ms <= 25ms
  fps >= 20
```

## 需要停下来优化采集的情况

```txt
1080p avg_capture_ms > 30ms
benchmark 过程中频繁卡顿
截图保存失败
显示器枚举异常
多屏时坐标/分辨率明显不对
```

---

# 13. 下一阶段衔接

Phase 1 完成后，Phase 2 才开始做：

```txt
capture_frame
  -> encode_jpeg
  -> binary websocket frame
  -> client canvas drawImage
```

也就是从：

```txt
保存截图 + benchmark JSON
```

升级为：

```txt
实时预览
```

Phase 1 留下来的核心资产是：

```txt
capture trait
display info
capture benchmark
capture once
性能指标结构
```

这些后续都能继续复用。

---

# 建议提交

分支名：

```txt
feat/phase-1-capture-benchmark
```

commit：

```txt
feat: add screen capture benchmark
```

PR title：

```txt
feat: add screen capture benchmark
```

PR 描述：

```md
## Summary

Implement Phase 1 screen capture benchmark.

## Changes

- add capture module
- add screenshots backend
- add display enumeration
- add capture once command
- add capture benchmark command
- extend websocket protocol
- add client capture panel

## Validation

- pnpm host:check
- pnpm typecheck
- pnpm host:dev
- pnpm dev
- List Displays works
- Capture Once saves png
- Benchmark returns capture stats
```

最终 Phase 1 的核心判断是：

> **先证明 Host 端能稳定、高频、低成本地采集桌面；只有这个成立，Phase 2 的 JPEG/WebSocket 预览才值得做。**
