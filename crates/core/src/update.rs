use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const DEFAULT_MANIFEST_URL: &str =
    "https://github.com/wanglongan587/reading_light/releases/latest/download/latest.json";
pub const RELEASES_PAGE_URL: &str = "https://github.com/wanglongan587/reading_light/releases";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformAsset {
    pub filename: String,
    pub url: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateManifest {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub version: String,
    #[serde(default)]
    pub pub_date: String,
    #[serde(default)]
    pub notes_url: String,
    #[serde(default)]
    pub platforms: HashMap<String, PlatformAsset>,
}

fn default_schema_version() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateCheckOutcome {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub pub_date: String,
    pub notes_url: String,
    pub download_url: String,
    pub asset_filename: Option<String>,
    pub asset_sha256: Option<String>,
    pub asset_size: Option<u64>,
}

/// Parses a semantic version string such as `2.0.0`, `v2.1.3`, or `2.0.0-rc.1`.
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?.trim();
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

/// Returns true when `candidate` is strictly newer than `current` by semantic version.
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

/// Ordered preferred platform artifact keys matching `scripts/generate-update-manifest.py`.
pub fn current_platform_keys() -> &'static [&'static str] {
    #[cfg(target_os = "windows")]
    {
        &["windows-x86_64-installer", "windows-x86_64-portable"]
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        &["darwin-aarch64", "darwin-universal", "darwin-x86_64"]
    }
    #[cfg(all(target_os = "macos", not(target_arch = "aarch64")))]
    {
        &["darwin-x86_64", "darwin-universal"]
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        &[
            "linux-x86_64-deb",
            "linux-x86_64",
            "linux-aarch64-deb",
            "linux-aarch64",
        ]
    }
}

fn validate_https_url(url: &str) -> Result<String> {
    let trimmed = url.trim();
    ensure!(
        trimmed.starts_with("https://") && !trimmed.contains(char::is_whitespace),
        "更新链接必须使用安全的 HTTPS 地址"
    );
    Ok(trimmed.to_owned())
}

/// Parses a `latest.json` update manifest and evaluates whether an update is available.
pub fn evaluate_manifest_json(
    json_str: &str,
    current_version: &str,
    platform_keys: &[&str],
) -> Result<UpdateCheckOutcome> {
    let manifest: UpdateManifest =
        serde_json::from_str(json_str).context("无法解析更新清单 latest.json")?;
    ensure!(
        parse_semver(&manifest.version).is_some(),
        "更新清单中的版本号无效"
    );
    let notes_url = if manifest.notes_url.trim().is_empty() {
        RELEASES_PAGE_URL.to_owned()
    } else {
        validate_https_url(&manifest.notes_url)?
    };
    let picked = platform_keys
        .iter()
        .find_map(|key| manifest.platforms.get(*key));
    let (download_url, asset_filename, asset_sha256, asset_size) = if let Some(asset) = picked {
        let safe_url = validate_https_url(&asset.url)?;
        (
            safe_url,
            Some(asset.filename.clone()),
            (!asset.sha256.trim().is_empty()).then(|| asset.sha256.trim().to_owned()),
            (asset.size > 0).then_some(asset.size),
        )
    } else {
        (notes_url.clone(), None, None, None)
    };
    let latest_version = manifest
        .version
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_owned();
    let current_clean = current_version
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_owned();
    let has_update = is_newer_version(&current_clean, &latest_version);

    Ok(UpdateCheckOutcome {
        current_version: current_clean,
        latest_version,
        has_update,
        pub_date: manifest.pub_date,
        notes_url,
        download_url,
        asset_filename,
        asset_sha256,
        asset_size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_v_prefix_and_ordering() {
        assert_eq!(parse_semver("v2.0.1"), Some((2, 0, 1)));
        assert_eq!(parse_semver("0.1.5"), Some((0, 1, 5)));
        assert_eq!(parse_semver("2.1.0-rc.1"), Some((2, 1, 0)));
        assert!(is_newer_version("0.1.5", "2.0.0"));
        assert!(is_newer_version("2.0.0", "v2.0.1"));
        assert!(!is_newer_version("2.0.0", "2.0.0"));
        assert!(!is_newer_version("2.1.0", "2.0.9"));
    }

    #[test]
    fn evaluates_latest_manifest_picks_platform_asset_and_blocks_http_urls() {
        let json = r#"{
            "schema_version": 1,
            "version": "2.0.0",
            "pub_date": "2026-11-28T18:00:00Z",
            "notes_url": "https://github.com/wanglongan587/reading_light/releases/tag/v2.0.0",
            "platforms": {
                "windows-x86_64-installer": {
                    "filename": "glow-reading-2.0.0-windows-x64-setup.exe",
                    "url": "https://github.com/wanglongan587/reading_light/releases/download/v2.0.0/glow-reading-2.0.0-windows-x64-setup.exe",
                    "sha256": "ABCDEF0123456789",
                    "size": 12345678
                },
                "darwin-aarch64": {
                    "filename": "glow-reading-2.0.0-macos-arm64.dmg",
                    "url": "https://github.com/wanglongan587/reading_light/releases/download/v2.0.0/glow-reading-2.0.0-macos-arm64.dmg",
                    "sha256": "9876543210FEDCBA",
                    "size": 22345678
                }
            }
        }"#;

        let win = evaluate_manifest_json(json, "0.1.5", &["windows-x86_64-installer"]).unwrap();
        assert!(win.has_update);
        assert_eq!(win.latest_version, "2.0.0");
        assert_eq!(
            win.asset_filename.as_deref(),
            Some("glow-reading-2.0.0-windows-x64-setup.exe")
        );
        assert_eq!(win.asset_size, Some(12345678));

        let same = evaluate_manifest_json(json, "2.0.0", &["darwin-aarch64"]).unwrap();
        assert!(!same.has_update);
        assert_eq!(
            same.asset_filename.as_deref(),
            Some("glow-reading-2.0.0-macos-arm64.dmg")
        );

        let insecure = json.replace("https://", "http://");
        assert!(evaluate_manifest_json(&insecure, "0.1.5", &["darwin-aarch64"]).is_err());
    }
}
