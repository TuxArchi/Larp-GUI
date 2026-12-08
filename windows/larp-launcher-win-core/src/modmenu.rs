//! Menú de mods (Z-ROX): instalación, configuración y lanzamiento.
//!
//! El menú se instala desde los Ajustes dentro de `<instalación>/modmenu/`.
//! La tecla que abre el menú se guarda en `zrox.toml`, junto al ejecutable
//! del título (la sección `[keys]`, clave `menu`). Al jugar, si el menú está
//! activado y instalado, se lanza `Z-ROX.exe` junto con el título: espera a
//! que el juego arranque y lo inyecta solo.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::Result;

use crate::detect::CREATE_NO_WINDOW;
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
/// No reescribe el archivo si ya es idéntico: Windows no deja reemplazar un
/// .exe que se está ejecutando.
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

/// Prepara la carpeta del store del trainer junto al juego y, por si el host
/// resuelve el módulo a `larp.exe`, también junto a éste.
fn prepare_store(install_dir: &Path, game_dir: &Path) {
    let _ = std::fs::create_dir_all(game_dir.join("mods").join("zrox-trainer"));
    let _ = std::fs::create_dir_all(
        install_dir.join("bin").join("mods").join("zrox-trainer"),
    );
}

/// Lanza el puente del mando. Queda vivo mientras dure la partida y termina
/// solo cuando desaparece el proceso del juego.
pub fn spawn_pad(install_dir: &Path) -> std::io::Result<u32> {
    ensure_pad(install_dir)?;
    let exe = dir(install_dir).join(PAD_EXE);
    let child = Command::new(&exe)
        .current_dir(dir(install_dir))
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(child.id())
}

/// Lanza `Z-ROX.exe` junto con el título, sin capturar su salida. Z-ROX
/// espera a que el juego esté en marcha y lo inyecta solo, así que puede
/// llamarse tan pronto como arranca el título.
///
/// El directorio de trabajo es el del JUEGO: así su búsqueda de la copia del
/// título (cuando no puede leer la línea de comandos del host) encuentra
/// `game_scarlett_master.exe` en vez de abrir un diálogo de archivo.
pub fn spawn(install_dir: &Path, game_dir: &Path) -> std::io::Result<u32> {
    let exe = exe_path(install_dir);
    if !exe.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "el menú de mods no está instalado",
        ));
    }
    prepare_store(install_dir, game_dir);
    let child = Command::new(&exe)
        .current_dir(game_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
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