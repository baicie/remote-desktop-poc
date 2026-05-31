use anyhow::{anyhow, Result};
use screenshots::Screen;
use std::path::Path;

use super::{measure_once, CaptureOnceResult, CapturedFrame, DisplayInfo, PixelFormat, ScreenCapturer};

pub fn list_displays() -> Result<Vec<DisplayInfo>> {
  let screens = Screen::all()?;

  let displays = screens
    .into_iter()
    .enumerate()
    .map(|(_index, screen)| {
      let info = screen.display_info;

      DisplayInfo {
        id: info.id,
        name: format!("Display {}", info.id),
        x: info.x,
        y: info.y,
        width: info.width,
        height: info.height,
        scale_factor: info.scale_factor as f64,
        primary: info.is_primary,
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
      scale_factor: info.scale_factor as f64,
      primary: info.is_primary,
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
