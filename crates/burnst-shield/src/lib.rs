//! Burn.st Shield — the built-in content blocker.
//!
//! This crate is engine-agnostic: it parses EasyList/uBlock-Origin style
//! filter lists and hosts files and answers questions of the form
//! "should this request be blocked?" and "which cosmetic filters apply to
//! this host?".
//!
//! Supported syntax (stable subset):
//!   * network filters: `||domain^`, `|prefix`, `suffix|`, `*`, `^`, plain substrings
//!   * exceptions: `@@...`
//!   * options: type options (script, image, stylesheet, xmlhttprequest, ...),
//!     `third-party` / `first-party`, `domain=a|~b`, `match-case`, `important`,
//!     `badfilter`
//!   * regex filters `/.../`
//!   * cosmetic filters: `##selector`, `#@#selector`, `domain,~other##selector`
//!   * hosts files: `0.0.0.0 ads.example.com`
//!   * tracking-parameter stripping for URLs

pub mod cosmetic;
pub mod filter;
pub mod psl;
pub mod shield;
pub mod tracking;

pub use filter::{FilterOptions, NetworkRule, ResourceType};
pub use psl::{host_from_url, is_third_party, registrable_domain};
pub use shield::{ListStats, Request, Shield, ShieldStats, Verdict};
pub use tracking::strip_tracking_params;

/// The small curated block list shipped inside Burn.st.
pub const DEFAULT_BLOCKLIST: &str = include_str!("../assets/default-blocklist.txt");
