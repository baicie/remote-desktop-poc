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
