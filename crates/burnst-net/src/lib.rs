//! Burn.st networking helpers.
//!
//! Burn.st does not embed a Tor implementation. It speaks SOCKS5h to a Tor
//! daemon (Tor Browser, Expert Bundle or a system service), can drive the
//! daemon through its control port (bootstrap status, new circuit) and can
//! launch a local `tor` binary when the user enables it.

pub mod tor;

pub use tor::{
    find_tor_binary, free_local_port, is_socks_reachable, launch_tor, new_circuit, probe, quick_connect,
    socks_reachable, wait_for_socks, ControlClient, TorConnectResult, TorInfo, TorLauncherConfig,
};
