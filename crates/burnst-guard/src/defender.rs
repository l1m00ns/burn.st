//! Optional bridge to Microsoft Defender's command-line scanner.
//!
//! Windows ships `MpCmdRun.exe` with Defender. When the user enables the
//! bridge, Burn.st runs an on-demand scan of the file (no cloud submission of
//! the file by Burn.st itself; Defender's own cloud protection settings apply)
//! and folds the result into the download report.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefenderReport {
    /// `true` when Defender reported a threat.
    pub threat: bool,
    /// Exit code returned by MpCmdRun.exe (0 clean, 2 threat).
    pub exit_code: Option<i32>,
    pub output: String,
    pub scanner: String,
}

/// Locate `MpCmdRun.exe` in the standard Defender locations, preferring the
/// newest platform version. Returns `None` when Defender is absent.
pub fn find_scanner() -> Option<PathBuf> {
    #[cfg(not(windows))]
    {
        None
    }
    #[cfg(windows)]
    {
        let candidates = [
            std::env::var_os("ProgramFiles").map(|p| PathBuf::from(p).join("Windows Defender").join("MpCmdRun.exe")),
            std::env::var_os("ProgramData").map(|p| {
                PathBuf::from(p)
                    .join("Microsoft")
                    .join("Windows Defender")
                    .join("Platform")
            }),
        ];
        let mut found: Vec<PathBuf> = Vec::new();
        for c in candidates.into_iter().flatten() {
            if c.is_file() {
                found.push(c);
            } else if c.is_dir() {
                // Platform/<version>/MpCmdRun.exe — pick the lexicographically highest version.
                let mut versions: Vec<PathBuf> = std::fs::read_dir(&c)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path().join("MpCmdRun.exe"))
                    .filter(|p| p.is_file())
                    .collect();
                versions.sort();
                if let Some(v) = versions.pop() {
                    found.push(v);
                }
            }
        }
        found.into_iter().next()
    }
}

/// Whether the Defender bridge can be used on this machine.
pub fn defender_available() -> bool {
    find_scanner().is_some()
}

/// Run `MpCmdRun.exe -Scan -ScanType 3 -File <path> -DisableRemediation` with
/// a timeout. The file is only inspected; remediation is left to the user's
/// quarantine flow so Burn.st keeps control of the download.
pub fn defender_scan(path: &Path, timeout: Duration) -> Result<DefenderReport, String> {
    let scanner = find_scanner().ok_or_else(|| "Microsoft Defender (MpCmdRun.exe) est introuvable sur cette machine".to_string())?;
    if !path.is_file() {
        return Err(format!("{} n'est pas un fichier", path.display()));
    }
    let mut child = Command::new(&scanner)
        .arg("-Scan")
        .arg("-ScanType")
        .arg("3")
        .arg("-File")
        .arg(path)
        .arg("-DisableRemediation")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("impossible de lancer Defender : {e}"))?;
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if started.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("Defender n'a pas terminé en {} s", timeout.as_secs()));
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(format!("erreur en attendant Defender : {e}")),
        }
    };
    let output = child
        .wait_with_output()
        .map_err(|e| format!("impossible de lire la sortie de Defender : {e}"))?;
    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
    let err = String::from_utf8_lossy(&output.stderr);
    if !err.trim().is_empty() {
        text.push('\n');
        text.push_str(&err);
    }
    let code = status.code();
    let lower = text.to_ascii_lowercase();
    // Exit code 2 = threat found. Also catch localized output ("menace", "threat").
    let threat = code == Some(2) || lower.contains("threat found") || lower.contains("menace trouvée") || lower.contains("found threat");
    Ok(DefenderReport {
        threat,
        exit_code: code,
        output: text.trim().to_string(),
        scanner: scanner.display().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_is_consistent_with_finder() {
        assert_eq!(defender_available(), find_scanner().is_some());
    }

    #[test]
    fn missing_file_is_rejected_before_spawning() {
        let missing = std::env::temp_dir().join("burnst-defender-does-not-exist-xyz.bin");
        let err = defender_scan(&missing, Duration::from_secs(1)).unwrap_err();
        assert!(!err.is_empty());
    }
}
