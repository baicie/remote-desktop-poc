use std::sync::{
  atomic::{AtomicUsize, Ordering},
  Arc,
};
use std::time::Instant;

#[derive(Debug)]
pub struct RuntimeStats {
  started_at: Instant,
  active_connections: AtomicUsize,
}

impl Default for RuntimeStats {
    fn default() -> Self {
        Self {
            started_at: Instant::now(),
            active_connections: AtomicUsize::new(0),
        }
    }
}

impl RuntimeStats {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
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
