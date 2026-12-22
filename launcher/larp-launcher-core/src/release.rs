//! Releases oficiales de larp en GitHub.

use std::cmp::Ordering;
use std::path::Path;
use std::time::{Duration, SystemTime};

use anyhow::{anyhow, Context, Result};
use serde::Deserialize;

// Fuente oficial actual: larp-more-better (el repositorio antiguo
// gamingwithhomie/larp fue retirado por DMCA).
const API: &str =
    "https://api.github.com/repos/larp-more-better/larp-more-better/releases?per_page=100";
const USER_AGENT: &str = concat!("larp-launcher/", env!("CARGO_PKG_VERSION"));

static FROM_CACHE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `true` si la última consulta usó la lista guardada porque GitHub no respondió.
pub fn used_cached_releases() -> bool {
    FROM_CACHE.load(std::sync::atomic::Ordering::Relaxed)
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
    pub prerelease: bool,
    pub full: Asset,
    pub update: Option<Asset>,
    pub notes: String,
    pub published: String,
}

impl Release {
    pub fn label(&self) -> String {
        if self.prerelease {
            format!("v{} · prueba", self.version)
        } else {
            format!("v{}", self.version)
        }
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
    // Nombre nuevo: la caché anterior (`releases.json`) guarda la lista del
    // repositorio antiguo (gamingwithhomie/larp) y no sirve.
    crate::settings::cache_dir().join("releases-lmb.json")
}

fn fetch_json(include_prerelease: bool) -> Result<Vec<GhRelease>> {
    fetch_api(include_prerelease)
}

fn fetch_api(_include_prerelease: bool) -> Result<Vec<GhRelease>> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout(Duration::from_secs(30))
        .build();
    let response = agent
        .get(API)
        .set("User-Agent", USER_AGENT)
        .set("Accept", "application/vnd.github+json")
        .call();

    let text = match response {
        Ok(resp) => {
            FROM_CACHE.store(false, std::sync::atomic::Ordering::Relaxed);
            let text = resp
                .into_string()
                .context("no pude leer la respuesta de GitHub")?;
            if let Some(parent) = cache_path().parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(cache_path(), &text);
            text
        }
        Err(err) => {
            // Sin red o límite de la API: sirve la última lista durante 7 días.
            let cached = std::fs::read_to_string(cache_path()).ok();
            let fresh = std::fs::metadata(cache_path())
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

/// Paquete completo del repositorio oficial: `LarpMoreBetter-0.8.1.zip` o, en
/// las versiones antiguas, `larp-more-better-v0.6.3-universal.zip`. Excluye
/// los drop-in de actualización, los ZIP de código fuente y los sumarios.
fn is_full_asset(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.ends_with(".zip")
        && (name.contains("larpmorebetter") || name.contains("larp-more-better"))
        && !name.contains("dropin")
        && !name.contains("source")
}

/// Actualización drop-in, atada a una versión concreta:
/// `LarpMoreBetter-0.8.1-dropin-from-0.8.0.zip`.
fn is_dropin_asset(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.ends_with(".zip") && name.contains("dropin")
}

/// Todos los releases que traen paquete completo, del más nuevo al más viejo.
pub fn list(include_prerelease: bool) -> Result<Vec<Release>> {
    let releases = fetch_json(include_prerelease)?;
    let mut out = Vec::new();
    for release in releases {
        let full = release.assets.iter().find(|a| is_full_asset(&a.name));
        let Some(full) = full else {
            continue;
        };
        let update = release
            .assets
            .iter()
            .find(|a| is_dropin_asset(&a.name))
            .cloned();
        let version = version_from_tag(&release.tag_name)
            .or_else(|| version_from_asset(&full.name))
            .unwrap_or_else(|| release.tag_name.trim_start_matches('v').to_string());
        out.push(Release {
            tag: release.tag_name,
            version,
            prerelease: release.prerelease,
            full: asset(full),
            update: update.map(|a| asset(&a)),
            notes: release.body,
            published: release.published_at,
        });
    }
    out.sort_by(|a, b| b.published.cmp(&a.published));
    if out.is_empty() {
        return Err(anyhow!(
            "no encontré ningún release con paquete completo LarpMoreBetter"
        ));
    }
    Ok(out)
}

/// Release estable más reciente que tenga paquete completo.
pub fn latest(include_prerelease: bool) -> Result<Release> {
    list(include_prerelease)?
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("no encontré ningún release con paquete completo"))
}

/// Release concreto por versión (`1.1.4`) o etiqueta (`v1.1.4`).
pub fn find(version: &str, include_prerelease: bool) -> Result<Release> {
    let wanted = version.trim().trim_start_matches('v').to_ascii_lowercase();
    if wanted.is_empty() {
        return latest(include_prerelease);
    }
    list(include_prerelease)?
        .into_iter()
        .find(|release| {
            release.version.to_ascii_lowercase() == wanted
                || release.tag.trim_start_matches('v').to_ascii_lowercase() == wanted
                || release.tag.to_ascii_lowercase() == wanted
        })
        .ok_or_else(|| anyhow!("no encontré la versión {version} de larp"))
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
        // "LarpMoreBetter-0.8.1.zip": la extensión pega un punto final.
        let core = core.trim_end_matches('.');
        if !core.is_empty() && core.split('.').count() >= 2 {
            return Some(core.to_string());
        }
    }
    None
}

/// Versión instalada, leída de `BUILD.txt` (`larp v1.1.6 [...]` en los
/// paquetes antiguos; `LarpMoreBetter 0.8.1 for Windows x64` en los actuales,
/// que lo guardan en `bin/BUILD.txt`).
pub fn installed_version(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("BUILD.txt"))
        .or_else(|_| std::fs::read_to_string(dir.join("bin/BUILD.txt")))
        .ok()?;
    let first = text.lines().next().unwrap_or_default();
    // Los paquetes del fork anotan la fecha: "built 2026-12-05".
    for token in first.split_whitespace() {
        let v = token.trim_matches(|c: char| !c.is_ascii_digit() && c != '-');
        let parts: Vec<&str> = v.split('-').collect();
        if parts.len() == 3
            && parts[0].len() == 4
            && parts[1].len() == 2
            && parts[2].len() == 2
            && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit()))
        {
            return Some(parts.join("."));
        }
    }
    for token in first.split_whitespace() {
        let v = token.trim_start_matches('v').trim_end_matches(',');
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
        assert_eq!(version_from_tag("v0.7.0-hotfix2"), Some("0.7.0".into()));
        assert_eq!(
            version_from_asset("LarpMoreBetter-0.8.1.zip"),
            Some("0.8.1".into())
        );
        assert!(is_newer("1.1.5", "1.1.6"));
        assert!(!is_newer("1.1.6", "1.1.6"));
    }

    #[test]
    fn matches_the_new_package_names() {
        // Paquetes completos del repositorio larp-more-better.
        assert!(is_full_asset("LarpMoreBetter-0.8.1.zip"));
        assert!(is_full_asset("larp-more-better-v0.6.3-universal.zip"));
        // Drop-in, fuente y sumarios: no son paquetes completos.
        assert!(!is_full_asset("LarpMoreBetter-0.8.1-dropin-from-0.8.0.zip"));
        assert!(!is_full_asset("LarpMoreBetter-0.7.0-hotfix2-dropin.zip"));
        assert!(!is_full_asset("larp-more-better-v0.6.0-source-58cf4da.zip"));
        assert!(!is_full_asset("LarpMoreBetter-0.8.1.SHA256SUMS.txt"));
        assert!(!is_full_asset("enable-large-pages.ps1"));
        // Drop-ins de actualización.
        assert!(is_dropin_asset("LarpMoreBetter-0.8.1-dropin-from-0.8.0.zip"));
        assert!(is_dropin_asset("LarpMoreBetter-0.7.0-hotfix2-dropin.zip"));
        assert!(!is_dropin_asset("LarpMoreBetter-0.8.1.zip"));
    }
}
