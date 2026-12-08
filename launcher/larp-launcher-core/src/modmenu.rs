//! Menú de mods (Z-ROX): instalación, configuración y lanzamiento.
//!
//! El menú se instala desde los Ajustes dentro de `<instalación>/modmenu/`.
//! La tecla que abre el menú se guarda en `zrox.toml`, junto al ejecutable
//! del título (la sección `[keys]`, clave `menu`). Al jugar, si el menú está
//! activado y instalado, se lanza `Z-ROX.exe` con el mismo Proton y prefijo
//! que el título: espera a que el juego arranque y lo inyecta solo.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::Result;

use crate::envfile::wine_path;
use crate::Sink;

/// Carpeta del menú dentro de la instalación de larp.
pub const DIR: &str = "modmenu";
/// Ejecutable del menú de mods.
pub const EXE: &str = "Z-ROX.exe";
/// Puente que publica el mando para el menú cuando el host no es VIctory.
pub const PAD_EXE: &str = "zrox-pad.exe";
/// Archivo de configuración que lee Z-ROX junto al título.
pub const CONFIG_FILE: &str = "zrox.toml";

const ZROX_EXE: &[u8] = include_bytes!("../assets/zrox/Z-ROX.exe");
const ZROX_README: &[u8] = include_bytes!("../assets/zrox/README.txt");
const ZROX_PAD: &[u8] = include_bytes!("../assets/zrox/zrox-pad.exe");

/// Teclas disponibles para abrir el menú (las que entiende Z-ROX).
pub const KEYS: &[&str] = &[
    "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
];

/// Tecla por defecto del menú.
pub const DEFAULT_KEY: &str = "F4";

/// Carpeta del menú de mods dentro de la instalación.
pub fn dir(install_dir: &Path) -> PathBuf {
    install_dir.join(DIR)
}

/// Ruta de `Z-ROX.exe` instalado.
pub fn exe_path(install_dir: &Path) -> PathBuf {
    dir(install_dir).join(EXE)
}

/// `true` si el menú de mods está instalado.
pub fn is_installed(install_dir: &Path) -> bool {
    exe_path(install_dir).is_file()
}

/// Escribe o actualiza el menú de mods en la instalación.
pub fn install(install_dir: &Path, sink: &dyn Sink) -> Result<()> {
    let target = dir(install_dir);
    sink.log(&format!("creando {}", target.display()));
    std::fs::create_dir_all(&target)?;
    sink.progress(Some(0.2));
    let exe = target.join(EXE);
    std::fs::write(&exe, ZROX_EXE)?;
    sink.log(&format!(
        "{} ({:.1} KB)",
        EXE,
        ZROX_EXE.len() as f64 / 1024.0
    ));
    sink.progress(Some(0.8));
    std::fs::write(target.join(PAD_EXE), ZROX_PAD)?;
    sink.log(&format!(
        "{} ({:.1} KB)",
        PAD_EXE,
        ZROX_PAD.len() as f64 / 1024.0
    ));
    std::fs::write(target.join("README.txt"), ZROX_README)?;
    sink.log("README.txt escrito");
    sink.progress(Some(1.0));
    Ok(())
}

/// Deja el puente del mando junto a Z-ROX, también en instalaciones antiguas.
///
/// No reescribe el archivo si ya es idéntico: en Linux, abrir para escritura
/// un ejecutable que aún se está ejecutando falla con `ETXTBSY`.
pub fn ensure_pad(install_dir: &Path) -> std::io::Result<()> {
    let target = dir(install_dir).join(PAD_EXE);
    if std::fs::read(&target).ok().as_deref() == Some(ZROX_PAD) {
        return Ok(());
    }
    std::fs::create_dir_all(dir(install_dir))?;
    std::fs::write(target, ZROX_PAD)
}

/// Borra la carpeta del menú de mods.
pub fn uninstall(install_dir: &Path) -> std::io::Result<()> {
    let target = dir(install_dir);
    if target.is_dir() {
        std::fs::remove_dir_all(target)?;
    }
    Ok(())
}

/// Escribe la tecla del menú en `zrox.toml` junto al título, conservando el
/// resto del archivo. `key` puede ser una tecla (`F4`) o `none` para dejar
/// el menú sin tecla (solo mando).
pub fn write_menu_config(game_dir: &Path, key: &str) -> std::io::Result<()> {
    let path = game_dir.join(CONFIG_FILE);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let entry = format!("menu = \"{key}\"");

    let mut keys_section: Option<usize> = None;
    let mut menu_line: Option<usize> = None;
    let mut in_keys = false;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_keys = trimmed.trim_start_matches('[').trim_end_matches(']') == "keys";
            if in_keys {
                keys_section = Some(i);
            }
            continue;
        }
        if !in_keys {
            continue;
        }
        let (name, _) = trimmed.split_once('=').unwrap_or((trimmed, ""));
        if name.trim().eq_ignore_ascii_case("menu") {
            menu_line = Some(i);
        }
    }

    match (keys_section, menu_line) {
        (_, Some(i)) => lines[i] = entry,
        (Some(section), None) => lines.insert(section + 1, entry),
        (None, None) => {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.push("[keys]".into());
            lines.push(entry);
        }
    }

    let mut out = lines.join("\n");
    out.push('\n');
    std::fs::write(path, out)
}

/// Lanza el puente del mando en el mismo prefijo que el título.
///
/// El puente crea la página que Z-ROX espera del host y publica en ella el
/// estado del mando. Debe seguir vivo mientras dure la partida; termina solo
/// cuando el proceso del juego desaparece.
pub fn spawn_pad(
    install_dir: &Path,
    prefix: &Path,
    proton: Option<&Path>,
) -> std::io::Result<u32> {
    let exe = dir(install_dir).join(PAD_EXE);
    if !exe.is_file() {
        ensure_pad(install_dir)?;
    }
    let mut cmd = Command::new("umu-run");
    cmd.current_dir(install_dir)
        .env("PATH", crate::detect::enriched_path())
        .env("WINEPREFIX", prefix)
        .env("GAMEID", "umu-default")
        .env("STEAM_COMPAT_DATA_PATH", prefix)
        .env("PROTON_VERB", "run")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(proton) = proton {
        cmd.env("PROTONPATH", proton);
    }
    let rw: Vec<String> = [dir(install_dir), prefix.to_path_buf()]
        .iter()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    cmd.env("PRESSURE_VESSEL_FILESYSTEMS_RW", rw.join(":"));
    let child = cmd.arg(&exe).spawn()?;
    Ok(child.id())
}

/// Lanza `Z-ROX.exe` dentro del mismo Proton y prefijo que el título.
/// Z-ROX espera a que el juego esté en marcha y lo inyecta solo, así que
/// puede llamarse tan pronto como arranca el título.
pub fn spawn_wine(
    install_dir: &Path,
    game_dir: &Path,
    prefix: &Path,
    proton: Option<&Path>,
) -> std::io::Result<u32> {
    let exe = exe_path(install_dir);
    if !exe.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "el menú de mods no está instalado",
        ));
    }
    let mut cmd = Command::new("umu-run");
    cmd.current_dir(install_dir)
        .env("PATH", crate::detect::enriched_path())
        .env("WINEPREFIX", prefix)
        .env("GAMEID", "umu-default")
        .env("STEAM_COMPAT_DATA_PATH", prefix)
        // umu defaults to Proton's `waitforexitandrun`, which runs
        // `wineserver -w` before launching anything. Z-ROX shares the game's
        // Wine prefix, so that wait would block until the game exits while
        // Z-ROX itself waits for the game: a deadlock. `run` skips the wait
        // and lets the menu attach to the running game.
        .env("PROTON_VERB", "run")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(proton) = proton {
        cmd.env("PROTONPATH", proton);
    }
    // El sandbox de pressure-vessel sólo deja ver las rutas indicadas.
    let mut rw: Vec<PathBuf> = vec![
        game_dir.to_path_buf(),
        prefix.to_path_buf(),
        dir(install_dir),
    ];
    rw.retain(|p| !p.as_os_str().is_empty());
    let joined: Vec<String> = rw
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    cmd.env("PRESSURE_VESSEL_FILESYSTEMS_RW", joined.join(":"));
    // El store del trainer vive en `mods\<paquete>` junto al ejecutable del
    // JUEGO. `CreateDirectoryW` no crea la carpeta padre, así que se prepara
    // antes de inyectar; si no, no se guardan outfits ni ajustes.
    let _ = std::fs::create_dir_all(game_dir.join("mods").join("zrox-trainer"));
    // Z-ROX has to read the game file to link the trainer. When the launcher
    // is not VIctory, the game's command line does not identify the file, so
    // Z-ROX falls back to searching its own folder and the current folder.
    // Start it with the game's folder as the working directory so that the
    // fallback finds `game_scarlett_master.exe` instead of opening a picker.
    let script = dir(install_dir).join("zrox-launch.cmd");
    let body = format!(
        "@echo off\r\ncd /d \"{}\"\r\n\"{}\"\r\n",
        wine_path(game_dir),
        wine_path(&exe)
    );
    std::fs::write(&script, body)?;
    let child = cmd
        .arg("cmd")
        .arg("/c")
        .arg(wine_path(&script))
        .spawn()?;
    Ok(child.id())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NullSink;
    impl Sink for NullSink {
        fn log(&self, _line: &str) {}
    }

    #[test]
    fn installs_the_menu_into_the_install_dir() {
        let base = std::env::temp_dir().join(format!("larp-modmenu-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        assert!(!is_installed(&base));
        install(&base, &NullSink).unwrap();
        assert!(is_installed(&base));
        assert!(exe_path(&base).is_file());
        assert!(dir(&base).join(PAD_EXE).is_file());
        assert!(dir(&base).join("README.txt").is_file());
        uninstall(&base).unwrap();
        assert!(!is_installed(&base));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn writes_the_menu_key_and_keeps_the_rest() {
        let base = std::env::temp_dir().join(format!("larp-modmenu-cfg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();

        // Sin archivo: lo crea con la sección completa.
        write_menu_config(&base, "F5").unwrap();
        let text = std::fs::read_to_string(base.join(CONFIG_FILE)).unwrap();
        assert!(text.contains("[keys]"));
        assert!(text.contains("menu = \"F5\""));

        // Conserva otras secciones y valores.
        std::fs::write(
            base.join(CONFIG_FILE),
            "[zrox]\nlog_file = true\n\n[keys]\nspawn_vehicle = \"F5\"\nmenu = \"F4\"\n",
        )
        .unwrap();
        write_menu_config(&base, "F8").unwrap();
        let text = std::fs::read_to_string(base.join(CONFIG_FILE)).unwrap();
        assert!(text.contains("log_file = true"));
        assert!(text.contains("spawn_vehicle = \"F5\""));
        assert!(text.contains("menu = \"F8\""));
        assert!(!text.contains("menu = \"F4\""));

        // Sin sección [keys]: la añade al final.
        std::fs::write(base.join(CONFIG_FILE), "[zrox]\nlog_file = true\n").unwrap();
        write_menu_config(&base, "none").unwrap();
        let text = std::fs::read_to_string(base.join(CONFIG_FILE)).unwrap();
        assert!(text.contains("log_file = true"));
        assert!(text.contains("[keys]"));
        assert!(text.contains("menu = \"none\""));

        let _ = std::fs::remove_dir_all(&base);
    }
}