//! `burnst-preview` — standalone window running the Burn.st interface.
//!
//! Build with `cargo run -p burnst-ui --features preview --bin burnst-preview`.

fn main() -> eframe::Result<()> {
    burnst_ui::preview::run()
}
