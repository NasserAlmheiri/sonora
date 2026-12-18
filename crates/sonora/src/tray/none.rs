//! The tray of a system that has none, as iOS. It never installs, so Sonora runs without one.

use anyhow::Result;
use tokio::sync::mpsc::UnboundedSender;

use super::{Event, Shown};

/// A tray icon that cannot exist, so `Icon::new` always answers `None`.
pub struct Icon;

impl Icon {
    pub fn new(_sender: UnboundedSender<Event>) -> Option<Self> {
        None
    }

    pub fn hosted() -> bool {
        false
    }

    pub fn place(&mut self, _placed: bool) -> Result<()> {
        Ok(())
    }

    pub fn show(&mut self, _shown: &Shown) {}
}
