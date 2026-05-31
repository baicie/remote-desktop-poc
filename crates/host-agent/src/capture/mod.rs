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
#[allow(dead_code)]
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
