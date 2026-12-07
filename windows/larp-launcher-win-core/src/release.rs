//! Releases oficiales de larp para Windows (NVIDIA estable y AMD test).

use std::cmp::Ordering;
use std::path::Path;
use std::time::{Duration, SystemTime};

use anyhow::{anyhow, Context, Result};
use serde::Deserialize;

use crate::detect::{self, GpuVendor};

const API: &str = "https://api.github.com/repos/gamingwithhomie/larp/releases?per_page=100";
const API_AMD: &str = "https://api.github.com/repos/iceboerg00/larp-amd/releases?per_page=100";
const USER_AGENT: &str = concat!("LarpLauncherWin/", env!("CARGO_PKG_VERSION"));

static FROM_CACHE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `true` si la última consulta usó la lista guardada porque GitHub no respondió.
pub fn used_cached_releases() -> bool {
    FROM_CACHE.load(std::sync::atomic::Ordering::Relaxed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Auto,
    Nvidia,
    Amd,
}

impl Channel {
    pub fn id(self) -> &'static str {
        match self {
            Channel::Auto => "auto",
            Channel::Nvidia => "nvidia",
            Channel::Amd => "amd",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Channel::Auto => "Automático",
            Channel::Nvidia => "NVIDIA (estable)",
            Channel::Amd => "AMD Radeon (test)",
        }
    }

    pub fn from_id(value: &str) -> Self {
        match value {
            "nvidia" => Channel::Nvidia,
            "amd" => Channel::Amd,
            _ => Channel::Auto,
        }
    }

    pub fn resolve(self) -> Channel {
        match self {
            Channel::Auto => {
                if detect::gpu().vendor == GpuVendor::Amd {
                    Channel::Amd
                } else {
                    Channel::Nvidia
                }
            }
            other => other,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

#[derive(Debug, Clone, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    body: String,
    #[serde(default)]
    published_at: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Release {
    pub tag: String,
    pub version: String,
    pub channel: &'static str,
    pub prerelease: bool,
    pub full: Asset,
    pub update: Option<Asset>,
    pub notes: String,
    pub published: String,
}

impl Release {
    pub fn label(&self) -> String {
        let mut label = if self.channel == "larp-amd" {
            format!("{} (larp-amd)", self.version)
        } else if self.channel == "amd" {
            format!("v{} (AMD test)", self.version)
        } else {
            format!("v{}", self.version)
        };
        if self.prerelease {
            label.push_str(" · prueba");
        }
        label
    }

    pub fn size_label(&self) -> String {
        format_mb(self.full.size)
    }
}

fn format_mb(bytes: u64) -> String {
    let mb = bytes as f64 / 1024.0 / 1024.0;
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else {
        format!("{mb:.0} MB")
    }
}

fn cache_path() -> std::path::PathBuf {
    crate::settings::cache_dir().join("releases.json")
}

fn cache_path_for(api: &str) -> std::path::PathBuf {
    if api == API_AMD {
        crate::settings::cache_dir().join("releases-larp-amd.json")
    } else {
        cache_path()
    }
}

fn fetch_json() -> Result<Vec<GhRelease>> {
    fetch_api(API)
}

fn fetch_api(api: &str) -> Result<Vec<GhRelease>> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout(Duration::from_secs(30))
        .build();
    let response = agent
        .get(api)
        .set("User-Agent", USER_AGENT)
        .set("Accept", "application/vnd.github+json")
        .call();

    let text = match response {
        Ok(resp) => {
            FROM_CACHE.store(false, std::sync::atomic::Ordering::Relaxed);
            let text = resp
                .into_string()
                .context("no pude leer la respuesta de GitHub")?;
            if let Some(parent) = cache_path_for(api).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(cache_path_for(api), &text);
            text
        }
        Err(err) => {
            let cached = std::fs::read_to_string(cache_path_for(api)).ok();
            let fresh = std::fs::metadata(cache_path_for(api))
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| SystemTime::now().duration_since(t).ok())
                .map(|d| d < Duration::from_secs(7 * 24 * 3600))
                .unwrap_or(false);
            match cached {
                Some(text) if fresh => {
                    FROM_CACHE.store(true, std::sync::atomic::Ordering::Relaxed);
                    text
                }
                _ => return Err(anyhow!("GitHub: {err}")),
            }
        }
    };

    let releases: Vec<GhRelease> =
        serde_json::from_str(&text).context("respuesta inesperada de GitHub")?;
    Ok(releases)
}

fn find_asset<'a>(release: &'a GhRelease, needle: &str) -> Option<&'a GhAsset> {
    release
        .assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().contains(needle))
}

fn to_release(release: GhRelease, channel: &'static str) -> Option<Release> {
    // v1.2.0 cambió los nombres: windows-nvidia-* pasó a windows-*.
    let full_needles: &[&str] = match channel {
        "amd" => &["windows-amd-full.zip"],
        _ => &["windows-nvidia-full.zip", "windows-full.zip"],
    };
    let update_needles: &[&str] = match channel {
        "amd" => &["windows-amd-update.zip"],
        _ => &["windows-nvidia-update.zip", "windows-update.zip"],
    };
    let full = full_needles
        .iter()
        .find_map(|needle| find_asset(&release, needle))?
        .clone();
    let update = update_needles
        .iter()
        .find_map(|needle| find_asset(&release, needle))
        .cloned();
    let version = version_from_tag(&release.tag_name)
        .or_else(|| version_from_asset(&full.name))
        .unwrap_or_else(|| release.tag_name.trim_start_matches('v').to_string());
    Some(Release {
        tag: release.tag_name,
        version,
        channel,
        prerelease: release.prerelease,
        full: Asset {
            name: full.name,
            url: full.browser_download_url,
            size: full.size,
        },
        update: update.map(|a| Asset {
            name: a.name,
            url: a.browser_download_url,
            size: a.size,
        }),
        notes: release.body,
        published: release.published_at,
    })
}

/// Releases del canal, del más nuevo al más viejo.
pub fn list(channel: Channel, _include_prerelease: bool) -> Result<Vec<Release>> {
    let channel = channel.resolve();
    let releases = fetch_json()?;
    let mut out = Vec::new();
    for release in releases {
        if let Some(release) = to_release(release, channel.id()) {
            out.push(release);
        }
    }
    out.sort_by(|a, b| b.published.cmp(&a.published));
    if out.is_empty() {
        return Err(anyhow!(
            "no encontré ningún release de Windows para el canal {}",
            channel.label()
        ));
    }
    out.sort_by(|a, b| compare(&b.version, &a.version));
    Ok(out)
}

pub fn latest(channel: Channel, include_prerelease: bool) -> Result<Release> {
    list(channel, include_prerelease)?
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("no hay releases para el canal {}", channel.label()))
}

pub fn find(channel: Channel, version: &str, include_prerelease: bool) -> Result<Release> {
    let wanted = version.trim().trim_start_matches('v').to_ascii_lowercase();
    if wanted.is_empty() {
        return latest(channel, include_prerelease);
    }
    list(channel, include_prerelease)?
        .into_iter()
        .find(|release| {
            release.version.to_ascii_lowercase() == wanted
                || release.tag.trim_start_matches('v').to_ascii_lowercase() == wanted
        })
        .ok_or_else(|| {
            anyhow!(
                "no encontré la versión {} en el canal {}",
                version,
                channel.label()
            )
        })
}

/// Releases del fork `iceboerg00/larp-amd` (paquetes Windows completos).
pub fn list_larp_amd(_include_prerelease: bool) -> Result<Vec<Release>> {
    let releases = fetch_api(API_AMD)?;
    let mut out = Vec::new();
    for release in releases {
        let full = release.assets.iter().find(|a| {
            let name = a.name.to_ascii_lowercase();
            name.contains("larp-amd-fix") && name.ends_with(".zip")
        });
        let Some(full) = full else {
            continue;
        };
        let version = release.tag_name.trim_start_matches('v').to_string();
        out.push(Release {
            tag: release.tag_name,
            version,
            channel: "larp-amd",
            prerelease: release.prerelease,
            full: asset(full),
            update: None,
            notes: release.body,
            published: release.published_at,
        });
    }
    // La API no siempre devuelve los releases en orden de publicación.
    out.sort_by(|a, b| b.published.cmp(&a.published));
    if out.is_empty() {
        return Err(anyhow!(
            "no encontré paquetes Windows en iceboerg00/larp-amd"
        ));
    }
    Ok(out)
}

pub fn latest_larp_amd(include_prerelease: bool) -> Result<Release> {
    list_larp_amd(include_prerelease)?
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("no hay releases de larp-amd"))
}

pub fn find_larp_amd(version: &str, include_prerelease: bool) -> Result<Release> {
    let wanted = version.trim().trim_start_matches('v').to_ascii_lowercase();
    if wanted.is_empty() {
        return latest_larp_amd(include_prerelease);
    }
    list_larp_amd(include_prerelease)?
        .into_iter()
        .find(|release| {
            release.version.to_ascii_lowercase() == wanted
                || release.tag.trim_start_matches('v').to_ascii_lowercase() == wanted
        })
        .ok_or_else(|| anyhow!("no encontré la versión {} de larp-amd", version))
}

pub fn installed_version(dir: &Path) -> Option<String> {
    detect::installed_version(dir)
}

pub fn installed_channel(dir: &Path) -> Option<&'static str> {
    detect::installed_channel(dir)
}

fn asset(a: &GhAsset) -> Asset {
    Asset {
        name: a.name.clone(),
        url: a.browser_download_url.clone(),
        size: a.size,
    }
}

fn version_from_tag(tag: &str) -> Option<String> {
    let v = tag.trim().trim_start_matches('v');
    let core: String = v
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    (core.split('.').count() >= 2 && !core.is_empty()).then_some(core)
}

fn version_from_asset(name: &str) -> Option<String> {
    for token in name.split('-') {
        let v = token.trim_start_matches('v');
        let core: String = v
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        if core.split('.').count() >= 2 {
            return Some(core);
        }
    }
    None
}

fn parts(v: &str) -> [u64; 3] {
    let mut out = [0; 3];
    for (i, part) in v.split('.').take(3).enumerate() {
        out[i] = part.parse().unwrap_or(0);
    }
    out
}

pub fn compare(a: &str, b: &str) -> Ordering {
    parts(a).cmp(&parts(b))
}

pub fn is_newer(installed: &str, latest: &str) -> bool {
    compare(latest, installed) == Ordering::Greater
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_versions() {
        assert_eq!(version_from_tag("v1.1.6"), Some("1.1.6".into()));
        assert_eq!(version_from_tag("v1.1.6-amd"), Some("1.1.6".into()));
        assert_eq!(
            version_from_asset("larp-v1.1.6-windows-nvidia-FULL.zip"),
            Some("1.1.6".into())
        );
        assert!(is_newer("1.1.5", "1.1.6"));
    }

    #[test]
    fn channels_use_their_assets() {
        let json = r#"[
            {"tag_name":"v1.1.6","prerelease":false,"assets":[
                {"name":"larp-v1.1.6-windows-nvidia-FULL.zip","browser_download_url":"u","size":1},
                {"name":"larp-v1.1.6-windows-nvidia-UPDATE.zip","browser_download_url":"u2","size":2}]},
            {"tag_name":"v1.1.6-amd","prerelease":true,"assets":[
                {"name":"larp-v1.1.6-windows-amd-FULL.zip","browser_download_url":"u3","size":3}]}
        ]"#;
        let releases: Vec<GhRelease> = serde_json::from_str(json).unwrap();
        let nvidia = to_release(releases[0].clone(), "nvidia").unwrap();
        assert_eq!(nvidia.channel, "nvidia");
        assert!(nvidia.update.is_some());
        let amd = to_release(releases[1].clone(), "amd").unwrap();
        assert_eq!(amd.version, "1.1.6");
        assert_eq!(amd.channel, "amd");
    }
}
