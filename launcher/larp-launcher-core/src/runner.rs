//! Utilidades de procesos y del escritorio.

use std::path::Path;
use std::process::{Command, Stdio};

/// Ejecuta un comando y devuelve (éxito, stdout+stderr).
pub fn capture(dir: &Path, program: &str, args: &[&str]) -> std::io::Result<(bool, String)> {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("PATH", crate::detect::enriched_path())
        .stdin(Stdio::null())
        .output()?;
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.stderr.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&String::from_utf8_lossy(&out.stderr));
    }
    Ok((out.status.success(), text))
}

/// Ejecuta un comando heredando la terminal (modo sin interfaz).
pub fn run_inherit(
    dir: &Path,
    program: &str,
    args: &[&str],
) -> std::io::Result<std::process::ExitStatus> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(dir)
        .env("PATH", crate::detect::enriched_path())
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    for var in [
        "APPIMAGE",
        "APPDIR",
        "ARGV0",
        "OWD",
        "LD_LIBRARY_PATH",
        "LD_PRELOAD",
    ] {
        cmd.env_remove(var);
    }
    cmd.status()
}

/// Abre una carpeta o archivo con el gestor del escritorio.
pub fn open_path(path: &Path) -> std::io::Result<()> {
    let opener = if crate::detect::which("xdg-open").is_some() {
        "xdg-open"
    } else {
        "gio"
    };
    let mut cmd = Command::new(opener);
    if opener == "gio" {
        cmd.arg("open");
    }
    cmd.arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

pub fn open_url(url: &str) -> std::io::Result<()> {
    let opener = if crate::detect::which("xdg-open").is_some() {
        "xdg-open"
    } else {
        "gio"
    };
    let mut cmd = Command::new(opener);
    if opener == "gio" {
        cmd.arg("open");
    }
    cmd.arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

/// `true` si hay una partida de larp en marcha.
pub fn game_running() -> bool {
    let ok = Command::new("pgrep")
        .args(["-f", r"larp\.exe run"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    ok || Command::new("pgrep")
        .args(["-f", r"linux/run\.sh"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// `true` cuando `larp.exe` ya está en marcha (el título, no el script).
///
/// Es la señal de que el wineserver de la partida ya existe: se usa para
/// arrancar Z-ROX después y que la inyección funcione.
pub fn title_started() -> bool {
    Command::new("pgrep")
        .args(["-f", r"larp\.exe run"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Detiene restos de una sesión anterior cuando no hay partida en marcha.
///
/// Cada `umu-run` crea un contenedor nuevo y un *user namespace* distinto.
/// El wineserver lee la memoria de los procesos con `process_vm_readv`, así
/// que sólo puede inyectar en procesos de **su** user namespace. Si Z-ROX
/// arranca primero, su contenedor crea el wineserver y éste no puede leer
/// el juego (EPERM); la partida reutiliza ese wineserver y la inyección
/// falla. Por eso hay que empezar de cero: matar Z-ROX y el wineserver que
/// quedaran de la sesión anterior, y lanzar el título antes que el menú.
pub fn stop_stale_wine(prefix: &Path) {
    let _ = Command::new("pkill")
        .args(["-f", "Z-ROX.exe"])
        .status();
    let _ = Command::new("pkill")
        .args(["-f", "zrox-pad.exe"])
        .status();
    let prefix = std::fs::canonicalize(prefix).unwrap_or_else(|_| prefix.to_path_buf());
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
        if comm.trim() != "wineserver" {
            continue;
        }
        let env = std::fs::read(format!("/proc/{pid}/environ")).unwrap_or_default();
        let ours = env.split(|b| *b == 0).any(|kv| {
            let Some(rest) = kv.strip_prefix(b"WINEPREFIX=") else {
                return false;
            };
            let path = std::str::from_utf8(rest).map(Path::new).ok();
            path.is_some_and(|p| p.starts_with(&prefix))
        });
        if ours {
            let _ = Command::new("kill")
                .args(["-9", &pid.to_string()])
                .status();
        }
    }
    // Deja que el servidor y sus servicios terminen antes de crear el nuevo.
    std::thread::sleep(std::time::Duration::from_millis(300));
}

/// Deja `linux/*.sh` ejecutables tras extraer el ZIP.
pub fn make_scripts_executable(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let linux = dir.join("linux");
    let Ok(entries) = std::fs::read_dir(&linux) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "sh") {
            let mut perms = std::fs::metadata(&path)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&path, perms)?;
        }
    }
    Ok(())
}

/// Abre un archivo con el editor de texto del sistema.
pub fn open_editor(path: &Path) -> std::io::Result<()> {
    if crate::detect::which("xdg-open").is_some() {
        return open_path(path);
    }
    for editor in ["kate", "gedit", "mousepad", "nano", "vi"] {
        if crate::detect::which(editor).is_some() {
            Command::new(editor)
                .arg(path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?;
            return Ok(());
        }
    }
    open_path(path)
}
