//! Burn.st Guard — the protections that sit next to the network shield:
//!
//! * `phishing`: local heuristic scoring of URLs (homoglyphs, look-alike
//!   domains, brand abuse, deceptive userinfo, risky TLDs, …). No network call,
//!   no telemetry: the URL never leaves the machine.
//! * `download`: magic-byte sniffing, script / macro / shortcut / HTML
//!   smuggling analysis, entropy checks, embedded URLs and EICAR detection.
//! * `defender`: optional bridge to Microsoft Defender's command-line scanner
//!   when it is installed.
//!
//! These are **heuristics**, not a cloud reputation database: they stop the
//! common pharmacy of phishing kits and malicious download lures, and they
//! fail open on sophisticated targeted attacks. See the README for the
//! threat model.

pub mod defender;
pub mod download;
pub mod phishing;

pub use defender::{defender_available, defender_scan, DefenderReport};
pub use download::{quarantine_file, restore_quarantined, scan_bytes, scan_file, FileKind, Finding, ScanReport, Verdict};
pub use phishing::{analyze_url, PhishReport, RiskLevel};
