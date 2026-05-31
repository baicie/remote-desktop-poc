use anyhow::Result;
use std::path::Path;

use super::{CaptureOnceResult, CapturedFrame, DisplayInfo, PixelFormat, ScreenCapturer};

#[allow(dead_code)]
#[derive(Debug)]
pub struct MockCapturer {
  display_info: DisplayInfo,
}

impl Default for MockCapturer {
  fn default() -> Self {
    Self::new()
  }
}

impl MockCapturer {
  #[allow(dead_code)]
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

  #[allow(dead_code)]
  pub fn with_resolution(width: u32, height: u32) -> Self {
    Self {
      display_info: DisplayInfo {
        id: 0,
        name: "Mock Display".to_string(),
        x: 0,
        y: 0,
        width,
        height,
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
