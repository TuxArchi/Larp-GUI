//! Descarga, extracción y mantenimiento del paquete de larp.

use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{anyhow, bail, Context, Result};

use crate::detect::{self, LarpDirs};
use crate::release::Asset;
use crate::Sink;

const USER_AGENT: &str = concat!("larp-launcher/", env!("CARGO_PKG_VERSION"));

fn work_dir() -> PathBuf {
    crate::settings::cache_dir().join("tmp")
}

fn downloads_dir() -> PathBuf {
    crate::settings::cache_dir().join("downloads")
}

fn unique_temp() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    work_dir().join(format!("{}-{stamp}", std::process::id()))
}

/// Descarga un asset a la caché y devuelve la ruta del ZIP.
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
    let mut last_report = 0u64;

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
            let fraction = (done as f64 / total as f64) as f32;
            sink.progress(Some(fraction.clamp(0.0, 1.0)));
        }
        // Evita inundar la interfaz con repintados.
        if done - last_report > 4 * 1024 * 1024 {
            last_report = done;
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
    if let Ok(meta) = std::fs::metadata(&dest) {
        sink.log(&format!(
            "descargado: {} ({:.1} MB)",
            dest.display(),
            meta.len() as f64 / 1024.0 / 1024.0
        ));
    }
    Ok(dest)
}

/// Extrae el ZIP a una carpeta temporal y devuelve la raíz que contiene `bin/`.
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
        let mode = entry.unix_mode().unwrap_or(0o644);
        let is_symlink = mode & 0o170000 == 0o120000;

        if entry.is_dir() {
            std::fs::create_dir_all(&out)?;
        } else if is_symlink {
            let mut target = String::new();
            entry.read_to_string(&mut target)?;
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let _ = std::fs::remove_file(&out);
            if let Err(err) = std::os::unix::fs::symlink(target.trim(), &out) {
                sink.log(&format!(
                    "aviso: no pude crear el enlace {}: {err}",
                    out.display()
                ));
            }
        } else {
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut writer = BufWriter::new(File::create(&out)?);
            std::io::copy(&mut entry, &mut writer)?;
            writer.flush()?;
            drop(writer);
            if mode & 0o111 != 0 {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&out, std::fs::Permissions::from_mode(mode));
            }
        }
        if index % 32 == 0 || index + 1 == total {
            sink.progress(Some((index + 1) as f32 / total.max(1) as f32));
        }
    }

    // El ZIP oficial trae una carpeta `Larp/` arriba.
    let nested = staging.join("Larp");
    let root = if nested.join("bin/larp.exe").is_file() {
        nested
    } else {
        staging.clone()
    };
    if !root.join("bin/larp.exe").is_file() {
        let _ = std::fs::remove_dir_all(&staging);
        bail!("el paquete no contiene bin/larp.exe");
    }
    Ok(root)
}

/// Copia recursiva que sobrescribe y conserva permisos.
pub fn merge_tree(src: &Path, dst: &Path) -> Result<u64> {
    std::fs::create_dir_all(dst)?;
    let mut copied = 0;
    let entries =
        std::fs::read_dir(src).with_context(|| format!("no pude leer {}", src.display()))?;
    for entry in entries.flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let meta = std::fs::symlink_metadata(&from)?;
        if meta.file_type().is_symlink() {
            let target = std::fs::read_link(&from)?;
            let _ = std::fs::remove_file(&to);
            std::os::unix::fs::symlink(target, &to)?;
        } else if meta.is_dir() {
            copied += merge_tree(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)
                .with_context(|| format!("no pude copiar {}", from.display()))?;
            std::fs::set_permissions(&to, meta.permissions())?;
            copied += 1;
        }
    }
    Ok(copied)
}

/// Instala un ZIP (FULL o UPDATE) sobre `install_dir`.
pub fn install_package(zip: &Path, install_dir: &Path, sink: &dyn Sink) -> Result<u64> {
    let root = extract_package(zip, sink)?;
    std::fs::create_dir_all(install_dir)?;
    sink.stage("instalar");
    sink.log(&format!("copiando en {}", install_dir.display()));
    let copied = merge_tree(&root, install_dir)?;
    crate::runner::make_scripts_executable(install_dir)?;
    // La raíz temporal es el padre de `Larp/` (o el staging mismo).
    let staging = if root.file_name().is_some_and(|n| n == "Larp") {
        root.parent().map(Path::to_path_buf).unwrap_or(root.clone())
    } else {
        root.clone()
    };
    let _ = std::fs::remove_dir_all(&staging);
    sink.log(&format!("{copied} archivos copiados"));
    Ok(copied)
}

/// Copia `linux/` y el README del paquete oficial sobre una instalación del fork.
pub fn overlay_linux_runner(zip: &Path, install_dir: &Path, sink: &dyn Sink) -> Result<u64> {
    let root = extract_package(zip, sink)?;
    let linux = root.join("linux");
    if !linux.join("run.sh").is_file() {
        let staging = if root.file_name().is_some_and(|n| n == "Larp") {
            root.parent().map(Path::to_path_buf).unwrap_or(root.clone())
        } else {
            root.clone()
        };
        let _ = std::fs::remove_dir_all(&staging);
        bail!("el paquete oficial no contiene linux/run.sh");
    }
    sink.log("copiando el runner Linux/Proton oficial");
    let mut copied = merge_tree(&linux, &install_dir.join("linux"))?;
    let readme = root.join("README-LINUX.txt");
    if readme.is_file() {
        std::fs::copy(&readme, install_dir.join("README-LINUX.txt"))?;
        copied += 1;
    }
    crate::runner::make_scripts_executable(install_dir)?;
    let staging = if root.file_name().is_some_and(|n| n == "Larp") {
        root.parent().map(Path::to_path_buf).unwrap_or(root.clone())
    } else {
        root.clone()
    };
    let _ = std::fs::remove_dir_all(&staging);
    Ok(copied)
}

pub fn write_launcher_state(
    install_dir: &Path,
    profile: &str,
    version: &str,
) -> std::io::Result<()> {
    let text = format!("profile={profile}\nversion={version}\n");
    std::fs::write(install_dir.join(".larp-launcher-state"), text)
}

/// Estado leído con `setup.sh --check` (sin modificar nada).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SetupStatus {
    pub rows: Vec<(String, String)>,
    pub raw: String,
    pub ok: bool,
}

pub fn setup_check(install_dir: &Path) -> SetupStatus {
    let script = install_dir.join("linux/setup.sh");
    if !script.is_file() {
        return SetupStatus::default();
    }
    let (ok, text) = crate::runner::capture(
        install_dir,
        "bash",
        &[script.to_string_lossy().as_ref(), "--check"],
    )
    .unwrap_or((false, String::new()));
    let mut rows = Vec::new();
    for line in text.lines() {
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim();
            let value = value.trim();
            if key.is_empty() || value.is_empty() {
                continue;
            }
            rows.push((key.to_string(), value.to_string()));
        }
    }
    SetupStatus {
        rows,
        raw: text,
        ok,
    }
}

/// Borra pipelines y shaders compilados. No toca partidas ni datos.
pub fn clear_cache(dirs: &LarpDirs, sink: &dyn Sink) -> Result<u64> {
    let mut removed = 0;
    for name in [
        "pipelines",
        "shaders",
        "dstorage",
        "gl-shader-cache",
        "images",
    ] {
        let path = dirs.cache.join(name);
        if path.exists() {
            if sink.cancelled() {
                bail!("cancelado");
            }
            std::fs::remove_dir_all(&path)
                .with_context(|| format!("no pude borrar {}", path.display()))?;
            sink.log(&format!("borrado {}", path.display()));
            removed += 1;
        }
    }
    Ok(removed)
}

/// Copia o enlaza las DLL de DLSS que trae el paquete.
pub fn activate_dlss(install_dir: &Path, dirs: &LarpDirs, sink: &dyn Sink) -> Result<u64> {
    let source = install_dir.join("bin/dlss");
    if !source.is_dir() {
        bail!("el paquete no tiene bin/dlss");
    }
    std::fs::create_dir_all(&dirs.dlss)?;
    let mut n = 0;
    for name in ["nvngx_dlss.dll", "nvngx_dlssg.dll", "nvngx_dlssd.dll"] {
        let from = source.join(name);
        if !from.is_file() {
            continue;
        }
        let to = dirs.dlss.join(name);
        if to.exists() {
            sink.log(&format!("ya existe {}", to.display()));
            n += 1;
            continue;
        }
        match std::os::unix::fs::symlink(&from, &to) {
            Ok(()) => sink.log(&format!("enlazado {} → {}", to.display(), from.display())),
            Err(_) => {
                std::fs::copy(&from, &to)?;
                sink.log(&format!("copiado {}", to.display()));
            }
        }
        n += 1;
    }
    if n == 0 {
        bail!("el paquete no trae DLL de DLSS");
    }
    Ok(n)
}

/// Crea una copia ZIP de `saves/` y `storage/`.
pub fn export_saves(dirs: &LarpDirs, dest: &Path, sink: &dyn Sink) -> Result<u64> {
    if !dirs.saves.is_dir() {
        bail!("no hay partidas que exportar");
    }
    let base_dir = if dirs.saves.join("saves").is_dir() || dirs.saves.join("storage").is_dir() {
        dirs.saves.clone()
    } else {
        detect::saves_dir(dirs).ok_or_else(|| anyhow!("no hay partidas que exportar"))?
    };
    let mut count = 0;
    for name in ["saves", "storage"] {
        if base_dir.join(name).is_dir() {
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
        let base = base_dir.join(name);
        if base.is_dir() {
            walk(&mut zip, &base_dir, &base, options, sink, &mut files)?;
        }
    }
    zip.finish()?;
    sink.log(&format!("{} archivos en {}", files, dest.display()));
    Ok(files)
}

/// Crea `controls.ini` desde el ejemplo si aún no existe.
pub fn ensure_controls(install_dir: &Path) -> Result<PathBuf> {
    let target = install_dir.join("controls.ini");
    if target.is_file() {
        return Ok(target);
    }
    let example = install_dir.join("controls.example.ini");
    if example.is_file() {
        std::fs::copy(&example, &target)?;
    } else {
        std::fs::write(&target, b"; controles de larp\n")?;
    }
    Ok(target)
}

/// Comprueba que la GPU detectada puede con el port; devuelve avisos.
pub fn gpu_caveats(gpu: &detect::Gpu) -> Vec<String> {
    let mut out = Vec::new();
    match gpu.vendor {
        detect::GpuVendor::Nvidia => {
            if let Some(vram) = gpu.vram_mb {
                if vram < 6 * 1024 {
                    out.push(format!(
                        "NVIDIA con {} GB de VRAM: usa el perfil bajo y baja el presupuesto de texturas; el port pide 12 GB.",
                        (vram as f64 / 1024.0).round()
                    ));
                } else if vram < 12 * 1024 {
                    out.push(format!(
                        "NVIDIA con {} GB de VRAM: el perfil bajo está recomendado; con el perfil alto baja stream_budget.",
                        (vram as f64 / 1024.0).round()
                    ));
                }
            }
        }
        detect::GpuVendor::Amd => {
            if let Some(vram) = gpu.vram_mb {
                if vram < 8 * 1024 {
                    out.push(format!(
                        "AMD con {} GB de VRAM: se recomienda el perfil bajo y stream_budget bajo.",
                        (vram as f64 / 1024.0).round()
                    ));
                }
            }
        }
        detect::GpuVendor::Intel => {
            out.push(
                "Las GPU Intel no tienen backend en larp. Se puede instalar, pero no arrancará."
                    .into(),
            );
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
    fn merge_copies_files_and_keeps_extras() {
        let base = std::env::temp_dir().join(format!("larp-merge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("dst");
        std::fs::create_dir_all(src.join("bin")).unwrap();
        std::fs::create_dir_all(&dst).unwrap();
        std::fs::write(src.join("bin/larp.exe"), b"nuevo").unwrap();
        std::fs::write(dst.join("mods.txt"), b"conservar").unwrap();
        merge_tree(&src, &dst).unwrap();
        assert!(dst.join("bin/larp.exe").is_file());
        assert!(dst.join("mods.txt").is_file());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn exports_saves_and_storage() {
        let base = std::env::temp_dir().join(format!("larp-saves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("saves/profile")).unwrap();
        std::fs::create_dir_all(base.join("storage")).unwrap();
        std::fs::write(base.join("saves/profile/slot.sav"), b"save").unwrap();
        std::fs::write(base.join("storage/blob"), b"blob").unwrap();
        let dirs = LarpDirs {
            home: base.clone(),
            cache: base.join("cache"),
            prefix: base.join("pfx"),
            dlss: base.join("dlss"),
            play_log: base.join("play.log"),
            saves: base.to_path_buf(),
        };
        let zip = base.with_extension("zip");
        export_saves(&dirs, &zip, &NullSink).unwrap();
        assert!(zip.is_file());
        let file = File::open(&zip).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let mut names = Vec::new();
        for i in 0..archive.len() {
            names.push(archive.by_index(i).unwrap().name().to_string());
        }
        assert!(names.iter().any(|n| n == "saves/profile/slot.sav"));
        assert!(names.iter().any(|n| n == "storage/blob"));
        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::remove_file(&zip);
    }
}
