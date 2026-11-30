use serde::Deserialize;
use std::path::PathBuf;
use tokio::process::Command;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPO_URL: &str = "https://github.com/autistic-aasvin/Helium-Downloader";
const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/autistic-aasvin/Helium-Downloader/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate {
        current: String,
    },
    Available {
        current: String,
        latest: String,
        release_url: String,
        dmg_url: Option<String>,
        download_count: u64,
    },
    Error(String),
}

#[derive(Debug, Deserialize)]
struct ReleaseJson {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    download_count: u64,
}

/// Query GitHub Releases for the latest version of Helium.
pub async fn check_for_updates() -> UpdateStatus {
    let output = match Command::new("/usr/bin/curl")
        .args([
            "-fsSL",
            "-m",
            "12",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: Helium-Downloader",
            LATEST_RELEASE_API,
        ])
        .output()
        .await
    {
        Ok(o) => o,
        Err(err) => return UpdateStatus::Error(format!("Could not run curl: {err}")),
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return UpdateStatus::Error(if stderr.is_empty() {
            format!("Update check failed ({})", output.status)
        } else {
            stderr
        });
    }

    parse_release_json(&output.stdout, APP_VERSION)
}

pub fn parse_release_json(bytes: &[u8], current_version: &str) -> UpdateStatus {
    let parsed: ReleaseJson = match serde_json::from_slice(bytes) {
        Ok(r) => r,
        Err(err) => return UpdateStatus::Error(format!("Invalid release metadata: {err}")),
    };

    let latest = parsed.tag_name.trim().trim_start_matches('v').to_string();
    let current = current_version.trim().trim_start_matches('v').to_string();
    let dmg_url = parsed
        .assets
        .iter()
        .find(|a| a.name.ends_with(".dmg"))
        .map(|a| a.browser_download_url.clone());
    let download_count: u64 = parsed.assets.iter().map(|a| a.download_count).sum();

    if is_newer_version(&latest, &current) {
        UpdateStatus::Available {
            current,
            latest,
            release_url: parsed.html_url,
            dmg_url,
            download_count,
        }
    } else {
        UpdateStatus::UpToDate { current }
    }
}

/// Returns `true` when `candidate` is strictly newer than `current` (`major.minor.patch`).
pub fn is_newer_version(candidate: &str, current: &str) -> bool {
    let parse = |s: &str| -> (u64, u64, u64) {
        let clean = s
            .trim()
            .trim_start_matches('v')
            .split('-')
            .next()
            .unwrap_or("0");
        let mut parts = clean.split('.').filter_map(|p| p.parse::<u64>().ok());
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    parse(candidate) > parse(current)
}

/// Update `yt-dlp` binary in place if writable, returning a status message.
pub async fn update_ytdlp(ytdlp_path: Option<PathBuf>) -> Result<String, String> {
    let Some(path) = ytdlp_path else {
        return Err("yt-dlp binary not found".to_string());
    };
    let output = Command::new(&path)
        .arg("-U")
        .output()
        .await
        .map_err(|e| format!("Failed to launch yt-dlp -U: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if output.status.success() {
        Ok(if stdout.is_empty() {
            "yt-dlp is up to date.".to_string()
        } else {
            stdout.lines().last().unwrap_or("yt-dlp updated.").to_string()
        })
    } else {
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_cleanly() {
        assert!(is_newer_version("v0.2.0", "0.1.0"));
        assert!(is_newer_version("1.0.0", "0.9.9"));
        assert!(!is_newer_version("v0.1.0", "0.1.0"));
        assert!(!is_newer_version("0.0.9", "0.1.0"));
    }

    #[test]
    fn parses_github_release_payload() {
        let json = br#"{
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/example/repo/releases/tag/v0.2.0",
            "assets": [
                {
                    "name": "Helium-0.2.0-macOS-arm64.dmg",
                    "browser_download_url": "https://github.com/example/repo/releases/download/v0.2.0/Helium.dmg",
                    "download_count": 42
                }
            ]
        }"#;
        let status = parse_release_json(json, "0.1.0");
        match status {
            UpdateStatus::Available {
                latest,
                download_count,
                dmg_url,
                ..
            } => {
                assert_eq!(latest, "0.2.0");
                assert_eq!(download_count, 42);
                assert!(dmg_url.is_some());
            }
            _ => panic!("expected Available"),
        }
    }
}
