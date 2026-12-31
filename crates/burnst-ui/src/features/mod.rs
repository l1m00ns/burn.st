//! Protection and organisation panels: vault, security centre, Tor and
//! bookmarks. The painting lives in one module per panel; this file wires
//! their background workers into the shared UI state.

pub mod bookmarks;
pub mod common;
pub mod security;
pub mod tor;
pub mod vault;

pub use bookmarks::BookmarkPanel;
pub use security::SecurityPanel;
pub use tor::TorPanel;
pub use vault::VaultPanel;

use std::time::{Duration, Instant};

use crate::BurnstUi;

impl BurnstUi {
    /// Poll background workers owned by the protection panels, apply the
    /// clipboard timer and the vault idle lock, and flush debounced settings.
    pub(crate) fn poll_feature_workers(&mut self, ctx: &egui::Context) -> bool {
        let mut changed = false;
        let now = Instant::now();

        // Any pointer or keyboard event resets the vault idle timer.
        if ctx.input(|i| !i.events.is_empty()) {
            self.vault.last_activity = now;
        }

        if let Some(deadline) = self.vault.clipboard_clear_at {
            if now >= deadline {
                ctx.copy_text(String::new());
                self.vault.clipboard_clear_at = None;
                self.vault.message = Some(("Presse-papiers effacé.".into(), false));
                changed = true;
            }
        }

        if self.vault.unlocked.is_some() {
            let minutes = self.settings.security.idle_lock_minutes.clamp(1, 240) as u64;
            if now.saturating_duration_since(self.vault.last_activity) >= Duration::from_secs(minutes * 60) {
                if self.vault.clipboard_clear_at.take().is_some() {
                    ctx.copy_text(String::new());
                }
                self.vault.lock_after_idle();
                changed = true;
            }
        }

        if self.security.poll_worker() {
            changed = true;
        }
        if self.tor.poll_worker(&mut self.settings) {
            changed = true;
            self.queue_settings_save();
        }
        self.flush_queued_settings();
        changed
    }
}
