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
