//! Burn.st core model: every user-facing customisation lives here as plain,
//! serialisable data so the browser shell, the settings page and the CLI all
//! agree on a single source of truth.

pub mod bookmarks;
pub mod search;
pub mod settings;
pub mod theme;

pub use bookmarks::{burnst_host, unix_now, Bookmark, BookmarkStore};
pub use search::{default_search_engines, resolve_address_bar, SearchEngine};
pub use settings::*;
pub use theme::{parse_hex_color, Theme, ThemeName};
