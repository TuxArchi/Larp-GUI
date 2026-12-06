//! Descarga, extracción y mantenimiento del paquete Windows de larp.

use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{anyhow, bail, Context, Result};

use crate::release::Asset;
use crate::settings;
use crate::Sink;

const USER_AGENT: &str = concat!("LarpLauncherWin/", env!("CARGO_PKG_VERSION"));

fn work_dir() -> PathBuf {
    settings::cache_dir().join("tmp")
}

fn downloads_dir() -> PathBuf {
    settings::cache_dir().join("downloads")
}

fn unique_temp() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    work_dir().join(format!("{}-{stamp}", std::process::id()))
}

pub fn download_asset(asset: &Asset, sink: &dyn Sink) -> Result<PathBuf> {
    let dest = downloads_dir().join(&asset.name);
    if let Ok(meta) = std::fs::metadata(&dest) {
        if asset.size == 0 || meta.len() == asset.size {
            sink.log(&format!("ya descargado: {}", dest.display()));
            return Ok(dest);
        }
    }
    std::fs::create_dir_all(dest.parent().unwrap_or(Path::new(".")))?;

    let partial = dest.with_extension("part");
    let _ = std::fs::remove_file(&partial);

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(120))
        .timeout_write(Duration::from_secs(30))
        .build();
    let response = agent
        .get(&asset.url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| anyhow!("{e}"))?;
    let total = response
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|v| *v > 0)
        .or((asset.size > 0).then_some(asset.size));
    let mut reader = response.into_reader();
    let mut file = BufWriter::new(File::create(&partial)?);
    let mut buffer = vec![0u8; 256 * 1024];
    let mut done: u64 = 0;
    let mut last = 0u64;

    loop {
        if sink.cancelled() {
            let _ = std::fs::remove_file(&partial);
            bail!("cancelado");
        }
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        file.write_all(&buffer[..n])?;
        done += n as u64;
        if let Some(total) = total {
            sink.progress(Some((done as f64 / total as f64) as f32));
        }
        if done - last > 4 * 1024 * 1024 {
            last = done;
            sink.log(&format!(
                "descargando… {:.0} MB / {}",
                done as f64 / 1024.0 / 1024.0,
                total
                    .map(|t| format!("{:.0} MB", t as f64 / 1024.0 / 1024.0))
                    .unwrap_or_else(|| "?".into())
            ));
        }
    }
    file.flush()?;
    drop(file);

    if let Some(total) = total {
        if total > 0 && done != total {
            let _ = std::fs::remove_file(&partial);
            bail!("descarga incompleta: {done} de {total} bytes");
        }
    }
    std::fs::rename(&partial, &dest)?;
    sink.log(&format!(
        "descargado: {} ({:.1} MB)",
        dest.display(),
        done as f64 / 1024.0 / 1024.0
    ));
    Ok(dest)
}

/// Extrae el ZIP a una carpeta temporal y devuelve la raíz con `bin\larp.exe`.
pub fn extract_package(zip: &Path, sink: &dyn Sink) -> Result<PathBuf> {
    let staging = unique_temp();
    if staging.exists() {
        let _ = std::fs::remove_dir_all(&staging);
    }
    std::fs::create_dir_all(&staging)?;
    sink.log(&format!("extrayendo en {}", staging.display()));

    let file = File::open(zip).with_context(|| format!("no pude abrir {}", zip.display()))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| anyhow!("{e}"))?;
    let total = archive.len();

    for index in 0..total {
        if sink.cancelled() {
            let _ = std::fs::remove_dir_all(&staging);
            bail!("cancelado");
        }
        let mut entry = archive.by_index(index).map_err(|e| anyhow!("{e}"))?;
        let Some(relative) = entry.enclosed_name() else {
            sink.log(&format!(
                "aviso: entrada con ruta insegura ignorada: {}",
                entry.name()
            ));
            continue;
        };
        let out = staging.join(&relative);
        if entry.is_dir() {
            std::fs::create_dir_all(&out)?;
        } else {
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut writer = BufWriter::new(File::create(&out)?);
            std::io::copy(&mut entry, &mut writer)?;
            writer.flush()?;
        }
        if index % 32 == 0 || index + 1 == total {
            sink.progress(Some((index + 1) as f32 / total.max(1) as f32));
        }
    }

    let nested = staging.join("Larp");
    let root = if nested.join("bin/larp.exe").is_file() {
        nested
    } else {
        staging.clone()
    };
    if !root.join("bin/larp.exe").is_file() {
        let _ = std::fs::remove_dir_all(&staging);
        bail!("el paquete no contiene bin\\larp.exe");
    }
    Ok(root)
}

pub fn merge_tree(src: &Path, dst: &Path) -> Result<u64> {
    std::fs::create_dir_all(dst)?;
    let mut copied = 0;
    for entry in std::fs::read_dir(src)?.flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let meta = std::fs::symlink_metadata(&from)?;
        if meta.file_type().is_symlink() {
            continue;
        } else if meta.is_dir() {
            copied += merge_tree(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)
                .with_context(|| format!("no pude copiar {}", from.display()))?;
            copied += 1;
        }
    }
    Ok(copied)
}

/// Instala un ZIP. `clean_bin` borra `bin\` antes de copiar (FULL, cambio de versión).
pub fn install_package(
    zip: &Path,
    install_dir: &Path,
    clean_bin: bool,
    sink: &dyn Sink,
) -> Result<u64> {
    let root = extract_package(zip, sink)?;
    std::fs::create_dir_all(install_dir)?;
    sink.stage("instalar");
    if clean_bin {
        let bin = install_dir.join("bin");
        if bin.exists() {
            sink.log(&format!("limpiando {}", bin.display()));
            std::fs::remove_dir_all(&bin)
                .with_context(|| format!("no pude borrar {}", bin.display()))?;
        }
    }
    let preserve = [
        "options.ini",
        "bindings.ini",
        "controls.ini",
        "game-dir.txt",
        "launcher.ini",
    ];
    let saved: Vec<(String, Vec<u8>)> = preserve
        .iter()
        .filter_map(|name| {
            let path = install_dir.join(name);
            std::fs::read(&path)
                .ok()
                .map(|bytes| (name.to_string(), bytes))
        })
        .collect();
    sink.log(&format!("copiando en {}", install_dir.display()));
    let copied = merge_tree(&root, install_dir)?;
    for (name, bytes) in saved {
        std::fs::write(install_dir.join(&name), bytes)?;
        sink.log(&format!("conservado {name}"));
    }
    let staging = if root.file_name().is_some_and(|n| n == "Larp") {
        root.parent().map(Path::to_path_buf).unwrap_or(root.clone())
    } else {
        root.clone()
    };
    let _ = std::fs::remove_dir_all(&staging);
    sink.log(&format!("{copied} archivos copiados"));
    Ok(copied)
}

/// Un ZIP FULL contiene las DLL del runtime; un UPDATE sólo larp.exe/shaders.
pub fn is_full_zip(zip: &Path) -> bool {
    let Ok(file) = File::open(zip) else {
        return false;
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return false;
    };
    let mut found = false;
    for name in [
        "Larp/bin/msvcp140.dll",
        "Larp/bin/D3D12/D3D12Core.dll",
        "bin/msvcp140.dll",
        "bin/D3D12/D3D12Core.dll",
    ] {
        if archive.by_name(name).is_ok() {
            found = true;
            break;
        }
    }
    found
}

pub fn write_launcher_state(
    install_dir: &Path,
    profile: &str,
    version: &str,
) -> std::io::Result<()> {
    let text = format!("profile={profile}\nversion={version}\n");
    std::fs::write(install_dir.join(".larp-launcher-state"), text)
}

pub fn write_game_dir(install_dir: &Path, game_dir: &Path) -> std::io::Result<()> {
    let text = format!("{}\r\n", game_dir.display());
    std::fs::write(install_dir.join("game-dir.txt"), text)
}

pub fn clear_cache(install_dir: &Path, sink: &dyn Sink) -> Result<u64> {
    let cache = install_dir.join("cache");
    if cache.exists() {
        std::fs::remove_dir_all(&cache)
            .with_context(|| format!("no pude borrar {}", cache.display()))?;
        sink.log(&format!("borrado {}", cache.display()));
        Ok(1)
    } else {
        Ok(0)
    }
}

pub fn export_saves(install_dir: &Path, dest: &Path, sink: &dyn Sink) -> Result<u64> {
    let data = install_dir.join("data");
    let base = if data.join("saves").is_dir() || data.join("storage").is_dir() {
        data.clone()
    } else {
        let paths = crate::detect::larp_paths(install_dir);
        crate::detect::saves_dir(&paths).ok_or_else(|| anyhow!("no hay partidas que exportar"))?
    };
    if !base.is_dir() {
        bail!("no hay partidas que exportar");
    }
    let mut count = 0;
    for name in ["saves", "storage"] {
        if base.join(name).is_dir() {
            count += 1;
        }
    }
    if count == 0 {
        bail!("no hay partidas que exportar");
    }

    let file = File::create(dest).with_context(|| format!("no pude crear {}", dest.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    fn walk(
        zip: &mut zip::ZipWriter<File>,
        base: &Path,
        dir: &Path,
        options: zip::write::SimpleFileOptions,
        sink: &dyn Sink,
        files: &mut u64,
    ) -> Result<()> {
        for entry in std::fs::read_dir(dir)?.flatten() {
            if sink.cancelled() {
                bail!("cancelado");
            }
            let path = entry.path();
            let rel = path.strip_prefix(base).unwrap_or(&path);
            let name = rel.to_string_lossy().replace('\\', "/");
            let meta = std::fs::symlink_metadata(&path)?;
            if meta.is_dir() {
                zip.add_directory(format!("{name}/"), options)?;
                walk(zip, base, &path, options, sink, files)?;
            } else if meta.is_file() {
                zip.start_file(name, options)?;
                let mut input = File::open(&path)?;
                std::io::copy(&mut input, zip)?;
                *files += 1;
            }
        }
        Ok(())
    }

    let mut files = 0;
    for name in ["saves", "storage"] {
        let dir = base.join(name);
        if dir.is_dir() {
            walk(&mut zip, &base, &dir, options, sink, &mut files)?;
        }
    }
    zip.finish()?;
    sink.log(&format!("{} archivos en {}", files, dest.display()));
    Ok(files)
}

pub fn ensure_controls(install_dir: &Path) -> Result<PathBuf> {
    let target = install_dir.join("controls.ini");
    if target.is_file() {
        return Ok(target);
    }
    let example = install_dir.join("controls.example.ini");
    if example.is_file() {
        std::fs::copy(&example, &target)?;
    } else {
        std::fs::write(&target, b"; controles de larp\r\n")?;
    }
    Ok(target)
}

pub fn gpu_caveats(gpu: &crate::detect::Gpu, channel: crate::release::Channel) -> Vec<String> {
    let mut out = Vec::new();
    if channel == crate::release::Channel::Amd {
        out.push(
            "Canal AMD Radeon (test): usa el binario AMD, no el de NVIDIA. Puede ser una versión pre-release."
                .into(),
        );
    }
    match gpu.vendor {
        crate::detect::GpuVendor::Nvidia => {
            if let Some(vram) = gpu.vram_mb {
                if vram < 6 * 1024 {
                    out.push(format!(
                        "NVIDIA con {} GB de VRAM: usa el perfil bajo y baja el presupuesto de texturas.",
                        (vram as f64 / 1024.0).round()
                    ));
                } else if vram < 12 * 1024 {
                    out.push(format!(
                        "NVIDIA con {} GB de VRAM: el perfil bajo suele ir mejor; con el perfil alto baja stream_budget.",
                        (vram as f64 / 1024.0).round()
                    ));
                }
            }
        }
        crate::detect::GpuVendor::Amd => {
            if channel != crate::release::Channel::Amd {
                out.push("En AMD usa el canal AMD Radeon (test), no el estable de NVIDIA.".into());
            }
            out.push(
                "En RDNA2/8 GB, si el gameplay sale negro con FSR, elige Upscaler Ninguno.".into(),
            );
        }
        crate::detect::GpuVendor::Intel => {
            out.push("Las GPU Intel no tienen backend en larp.".into());
        }
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NullSink;
    impl Sink for NullSink {
        fn log(&self, _line: &str) {}
    }

    #[test]
    fn merge_keeps_user_files() {
        let base = std::env::temp_dir().join(format!("larp-win-merge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("dst");
        std::fs::create_dir_all(src.join("bin")).unwrap();
        std::fs::create_dir_all(dst.join("data")).unwrap();
        std::fs::write(src.join("bin/larp.exe"), b"nuevo").unwrap();
        std::fs::write(dst.join("data/save"), b"conservar").unwrap();
        merge_tree(&src, &dst).unwrap();
        assert!(dst.join("bin/larp.exe").is_file());
        assert!(dst.join("data/save").is_file());
        let _ = std::fs::remove_dir_all(&base);
    }
}
