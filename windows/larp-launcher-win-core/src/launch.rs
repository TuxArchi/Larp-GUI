//! Generación del script de lanzamiento y arranque del título.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Result};

use crate::detect::{self, ps_quote, write_utf8_bom, CREATE_NO_WINDOW};
use crate::settings::Settings;

pub const SCRIPT_NAME: &str = "launch-larp.ps1";

/// Escribe `launch-larp.ps1` con el entorno y el comando exactos. Escribe
/// `logs\play.log` y reenvía la salida, para que el Job del lanzador la vea.
pub fn write_launch_script(
    install_dir: &Path,
    game_exe: &Path,
    settings: &Settings,
) -> Result<PathBuf> {
    let larp = install_dir.join("bin/larp.exe");
    if !larp.is_file() {
        bail!("no encuentro {}", larp.display());
    }
    if !game_exe.is_file() {
        bail!("no encuentro {}", game_exe.display());
    }
    let log = install_dir.join("logs").join("play.log");
    let mut script = String::new();
    script.push_str("$ErrorActionPreference = 'Continue'\r\n");
    script.push_str(
        "Get-ChildItem env:LARP_* -ErrorAction SilentlyContinue | ForEach-Object { Remove-Item \"env:$($_.Name)\" }\r\n",
    );
    for (key, value) in settings.launch_env(install_dir) {
        script.push_str(&format!("$env:{} = {}\r\n", key, ps_quote(&value)));
    }
    script.push_str(&format!(
        "$log = {}\r\n$utf8 = New-Object System.Text.UTF8Encoding($false)\r\nNew-Item -ItemType Directory -Force -Path (Split-Path -Parent $log) | Out-Null\r\n[System.IO.File]::WriteAllText($log, '', $utf8)\r\n",
        ps_quote(&log.to_string_lossy())
    ));
    let mut args: Vec<String> = vec![
        "run".into(),
        ps_quote(&game_exe.to_string_lossy()),
        "--execute".into(),
    ];
    if settings.console() == "series-s" {
        args.push("--console".into());
        args.push("series-s".into());
    }
    if settings.stream_budget != "default" && !settings.stream_budget.trim().is_empty() {
        args.push("--stream-budget".into());
        args.push(settings.stream_budget.trim().to_string());
    }
    args.push("--".into());
    if settings.skip_intro {
        args.push("-skipToIIS".into());
    }
    script.push_str(&format!(
        "& {} {} 2>&1 | ForEach-Object {{ $line = \"$_\"; [System.IO.File]::AppendAllText($log, $line + \"`r`n\", $utf8); Write-Output $line }}\r\n",
        ps_quote(&larp.to_string_lossy()),
        args.join(" ")
    ));
    script.push_str(
        "$rc = $LASTEXITCODE\r\n\
         $exitLine = \"[larp exited with code $rc]\"\r\n\
         [System.IO.File]::AppendAllText($log, $exitLine + \"`r`n\", $utf8)\r\n\
         Write-Output $exitLine\r\n\
         exit $rc\r\n",
    );
    let path = install_dir.join(SCRIPT_NAME);
    write_utf8_bom(&path, &script)?;
    Ok(path)
}

pub fn script_command(script: &Path, install_dir: &Path) -> Command {
    let mut cmd = Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
    ])
    .arg(script)
    .current_dir(install_dir)
    .creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Lanza el script sin capturar la salida (el título sigue si el lanzador cierra).
pub fn spawn_detached(script: &Path, install_dir: &Path) -> std::io::Result<u32> {
    let mut child = script_command(script, install_dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    let pid = child.id();
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(pid)
}

pub fn launch_args(script: &Path) -> Vec<String> {
    vec![
        "-NoProfile".into(),
        "-NonInteractive".into(),
        "-ExecutionPolicy".into(),
        "Bypass".into(),
        "-File".into(),
        script.to_string_lossy().to_string(),
    ]
}

pub fn write_shortcut(install_dir: &Path) -> Result<PathBuf> {
    let cmd = install_dir.join("Jugar (larp).cmd");
    let text = "@echo off\r\npowershell -NoProfile -ExecutionPolicy Bypass -File \"%~dp0launch-larp.ps1\"\r\npause\r\n";
    std::fs::write(&cmd, text.as_bytes())?;
    Ok(cmd)
}

pub fn open_graphic_settings() -> std::io::Result<()> {
    detect::open_graphics_settings()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_has_env_and_console() {
        let base = std::env::temp_dir().join(format!("larp-win-launch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("bin")).unwrap();
        std::fs::write(base.join("bin/larp.exe"), b"x").unwrap();
        std::fs::write(base.join("game.exe"), b"x").unwrap();
        let mut settings = Settings::default();
        settings.console = "series-s".into();
        settings.stream_budget = "2500".into();
        settings.upscaler = "off".into();
        settings.skip_intro = true;
        let path = write_launch_script(&base, &base.join("game.exe"), &settings).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("LARP_CACHE_DIR"));
        assert!(text.contains("--console series-s"));
        assert!(text.contains("--stream-budget 2500"));
        assert!(text.contains("$env:LARP_UPSCALER = 'off'"));
        assert!(text.contains("-skipToIIS"));
        let _ = std::fs::remove_dir_all(&base);
    }
}
