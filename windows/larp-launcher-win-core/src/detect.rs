//! Detección del equipo y utilidades de Windows.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Other,
    Unknown,
}

impl GpuVendor {
    pub fn id(self) -> &'static str {
        match self {
            GpuVendor::Nvidia => "nvidia",
            GpuVendor::Amd => "amd",
            GpuVendor::Intel => "intel",
            GpuVendor::Other => "other",
            GpuVendor::Unknown => "unknown",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GpuVendor::Nvidia => "NVIDIA",
            GpuVendor::Amd => "AMD",
            GpuVendor::Intel => "Intel",
            GpuVendor::Other => "Otro",
            GpuVendor::Unknown => "Desconocida",
        }
    }
}

impl Default for GpuVendor {
    fn default() -> Self {
        GpuVendor::Unknown
    }
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Gpu {
    pub name: String,
    pub vendor: GpuVendor,
    pub vram_mb: Option<u64>,
    pub driver: Option<String>,
}

impl Gpu {
    pub fn short_name(&self) -> String {
        let mut name = self.name.trim().to_string();
        for prefix in [
            "NVIDIA GeForce ",
            "NVIDIA ",
            "AMD Radeon ",
            "AMD ",
            "Radeon ",
            "Intel(R) ",
            "Intel ",
        ] {
            if name
                .to_ascii_lowercase()
                .starts_with(&prefix.to_ascii_lowercase())
            {
                name = name[prefix.len()..].to_string();
                break;
            }
        }
        if name.is_empty() {
            self.vendor.label().to_string()
        } else {
            name
        }
    }

    pub fn vram_gb(&self) -> Option<u64> {
        self.vram_mb.map(|mb| (mb as f64 / 1024.0).round() as u64)
    }
}

pub fn hidden(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn which(cmd: &str) -> Option<PathBuf> {
    let path = Path::new(cmd);
    if path.is_absolute() && path.is_file() {
        return Some(path.to_path_buf());
    }
    let exts: Vec<String> = std::env::var("PATHEXT")
        .unwrap_or_else(|_| ".EXE;.CMD;.BAT;.COM".into())
        .split(';')
        .map(|s| s.trim().to_string())
        .collect();
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(sys) = std::env::var_os("SystemRoot") {
        let sys = PathBuf::from(sys);
        dirs.push(sys.join("System32"));
        dirs.push(sys.join("System32/WindowsPowerShell/v1.0"));
    }
    for dir in dirs {
        for ext in &exts {
            let candidate = dir.join(format!("{cmd}{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        let candidate = dir.join(cmd);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn clean_path(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    let text = text.strip_prefix("\\\\?\\").unwrap_or(&text);
    PathBuf::from(text)
}

pub fn ps_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

pub fn write_utf8_bom(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut bytes = Vec::with_capacity(text.len() + 3);
    bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    bytes.extend_from_slice(text.as_bytes());
    std::fs::write(path, bytes)
}

fn ps_json(script: &str) -> Option<serde_json::Value> {
    let out = hidden("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.is_empty() {
        return None;
    }
    serde_json::from_str(text).ok()
}

fn vendor_of(name: &str) -> GpuVendor {
    let lower = name.to_ascii_lowercase();
    if lower.contains("nvidia") {
        GpuVendor::Nvidia
    } else if lower.contains("amd") || lower.contains("radeon") || lower.contains("ati ") {
        GpuVendor::Amd
    } else if lower.contains("intel") {
        GpuVendor::Intel
    } else {
        GpuVendor::Other
    }
}

fn nvidia_smi() -> Option<(String, u64, Option<String>)> {
    let exe = which("nvidia-smi").or_else(|| {
        std::env::var_os("ProgramFiles")
            .map(|p| PathBuf::from(p).join("NVIDIA Corporation/NVSMI/nvidia-smi.exe"))
    })?;
    let out = hidden(exe)
        .args([
            "--query-gpu=name,memory.total,driver_version",
            "--format=csv,noheader,nounits",
        ])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut parts = text.lines().next()?.split(',').map(str::trim);
    let name = parts.next()?.to_string();
    let vram = parts.next()?.parse::<u64>().ok()?;
    let driver = parts.next().map(|s| s.to_string());
    Some((name, vram, driver))
}

fn registry_gpus() -> Vec<(String, Option<u64>, Option<String>)> {
    let script = r#"$ErrorActionPreference='SilentlyContinue'; $base='HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}'; Get-ChildItem $base -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -match '^\d{4}$' } | ForEach-Object { $p=Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue; if ($p.DriverDesc) { [pscustomobject]@{Name=[string]$p.DriverDesc; Mem=[uint64]$p.'HardwareInformation.qwMemorySize'; Driver=[string]$p.DriverVersion} } } | ConvertTo-Json -Compress"#;
    let Some(value) = ps_json(script) else {
        return Vec::new();
    };
    let items = match value {
        serde_json::Value::Array(items) => items,
        other => vec![other],
    };
    items
        .into_iter()
        .filter_map(|item| {
            let name = item.get("Name")?.as_str()?.to_string();
            let mem = item.get("Mem").and_then(|v| v.as_u64());
            let driver = item
                .get("Driver")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            Some((name, mem.map(|b| b / 1024 / 1024), driver))
        })
        .collect()
}

fn cim_gpus() -> Vec<(String, Option<u64>)> {
    let script = r#"$ErrorActionPreference='SilentlyContinue'; Get-CimInstance Win32_VideoController | Where-Object { $_.Name } | Select-Object Name,AdapterRAM | ConvertTo-Json -Compress"#;
    let Some(value) = ps_json(script) else {
        return Vec::new();
    };
    let items = match value {
        serde_json::Value::Array(items) => items,
        other => vec![other],
    };
    items
        .into_iter()
        .filter_map(|item| {
            let name = item.get("Name")?.as_str()?.to_string();
            let mem = item
                .get("AdapterRAM")
                .and_then(|v| v.as_u64())
                .map(|b| b / 1024 / 1024)
                .filter(|v| *v > 0);
            Some((name, mem))
        })
        .collect()
}

/// GPU dedicada preferida (la de más VRAM entre AMD/NVIDIA).
pub fn gpu() -> Gpu {
    let mut candidates: Vec<Gpu> = Vec::new();

    if let Some((name, vram, driver)) = nvidia_smi() {
        candidates.push(Gpu {
            name,
            vendor: GpuVendor::Nvidia,
            vram_mb: Some(vram),
            driver,
        });
    }

    for (name, mem, driver) in registry_gpus() {
        let vendor = vendor_of(&name);
        candidates.push(Gpu {
            name,
            vendor,
            vram_mb: mem,
            driver,
        });
    }

    for (name, mem) in cim_gpus() {
        if candidates.iter().any(|g| g.name == name) {
            continue;
        }
        candidates.push(Gpu {
            name: name.clone(),
            vendor: vendor_of(&name),
            vram_mb: mem,
            driver: None,
        });
    }

    candidates
        .into_iter()
        .filter(|g| {
            matches!(
                g.vendor,
                GpuVendor::Nvidia | GpuVendor::Amd | GpuVendor::Intel
            )
        })
        .max_by_key(|g| g.vram_mb.unwrap_or(0))
        .unwrap_or_else(|| Gpu {
            name: "GPU no detectada".into(),
            vendor: GpuVendor::Unknown,
            vram_mb: None,
            driver: None,
        })
}

pub fn default_console(gpu: &Gpu) -> &'static str {
    match gpu.vram_mb {
        Some(v) if v >= 14 * 1024 => "series-x",
        Some(_) => "series-s",
        None => "series-x",
    }
}

pub fn drives() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for letter in b'C'..=b'Z' {
        let root = PathBuf::from(format!("{}:\\", letter as char));
        if root.is_dir() {
            out.push(root);
        }
    }
    out
}

pub fn is_install(dir: &Path) -> bool {
    dir.join("bin/larp.exe").is_file() && dir.join("series-x.cmd").is_file()
}

pub fn find_install() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("LARP_INSTALL_DIR") {
        let path = PathBuf::from(dir);
        if is_install(&path) {
            return Some(clean_path(&path));
        }
    }
    let mut candidates = Vec::new();
    if let Some(home) = std::env::var_os("USERPROFILE") {
        let home = PathBuf::from(home);
        candidates.push(home.join("Larp"));
        candidates.push(home.join("larp"));
        candidates.push(home.join("Larp-AMD"));
        candidates.push(home.join("Larp-amd"));
        candidates.push(home.join("Desktop/Larp"));
        candidates.push(home.join("Downloads/Larp"));
    }
    for drive in drives() {
        candidates.push(drive.join("Larp"));
        candidates.push(drive.join("larp"));
        candidates.push(drive.join("Larp-AMD"));
        candidates.push(drive.join("Larp-amd"));
        candidates.push(drive.join("Games/Larp"));
        candidates.push(drive.join("Games/larp"));
        if let Ok(entries) = std::fs::read_dir(&drive) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    candidates.push(path.join("Larp"));
                    candidates.push(path.join("larp"));
                }
            }
        }
    }
    candidates
        .into_iter()
        .find(|candidate| is_install(candidate))
        .map(|path| clean_path(&path))
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct GameInfo {
    pub dir: PathBuf,
    pub exe: PathBuf,
    pub version: Option<String>,
    pub warnings: Vec<String>,
}

/// Valida el ejecutable del título elegido por el usuario.
pub fn validate_game(path: &Path) -> Result<GameInfo, Vec<String>> {
    if !path.is_file() {
        return Err(vec!["selecciona el ejecutable del título".into()]);
    }
    let dir = path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| path.to_path_buf());
    Ok(GameInfo {
        dir: clean_path(&dir),
        exe: clean_path(path),
        version: None,
        warnings: Vec::new(),
    })
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LarpPaths {
    pub cache: PathBuf,
    pub data: PathBuf,
    pub logs: PathBuf,
    pub play_log: PathBuf,
    pub saves: PathBuf,
}

/// Primera subcarpeta de `data` que contenga `saves` o `storage`.
pub fn saves_dir(paths: &LarpPaths) -> Option<PathBuf> {
    let entries = std::fs::read_dir(&paths.saves).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && (path.join("saves").is_dir() || path.join("storage").is_dir()) {
            return Some(path);
        }
    }
    None
}

pub fn larp_paths(install_dir: &Path) -> LarpPaths {
    let data = install_dir.join("data");
    LarpPaths {
        cache: install_dir.join("cache"),
        logs: install_dir.join("logs"),
        play_log: install_dir.join("logs").join("play.log"),
        saves: data.clone(),
        data,
    }
}

pub fn default_fork_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(|h| PathBuf::from(h).join("Larp-AMD"))
        .unwrap_or_else(|| PathBuf::from("Larp-AMD"))
}

/// Perfil y versión anotados por el lanzador tras instalar.
pub fn launcher_state(install_dir: &Path) -> Option<(String, String)> {
    let text = std::fs::read_to_string(install_dir.join(".larp-launcher-state")).ok()?;
    let mut profile = String::new();
    let mut version = String::new();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        match k.trim() {
            "profile" => profile = v.trim().to_string(),
            "version" => version = v.trim().to_string(),
            _ => {}
        }
    }
    (!profile.is_empty()).then_some((profile, version))
}

pub fn installed_profile(install_dir: &Path) -> Option<&'static str> {
    if let Some((profile, _)) = launcher_state(install_dir) {
        return match profile.as_str() {
            "larp-amd" => Some("larp-amd"),
            "official" => Some("official"),
            _ => None,
        };
    }
    let line = build_line(install_dir)?;
    if line.contains("iceboerg00/larp-amd") {
        Some("larp-amd")
    } else if line.contains("[AMD]") || line.contains("Windows NVIDIA") {
        Some("official")
    } else {
        None
    }
}

pub fn build_line(install_dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(install_dir.join("BUILD.txt")).ok()?;
    text.lines().next().map(|s| s.trim().to_string())
}

pub fn installed_version(install_dir: &Path) -> Option<String> {
    let line = build_line(install_dir)?;
    // Los paquetes del fork anotan la fecha: "built 2026-12-05".
    for token in line.split_whitespace() {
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
    for token in line.split_whitespace() {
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

pub fn installed_channel(install_dir: &Path) -> Option<&'static str> {
    let line = build_line(install_dir)?;
    if line.contains("[AMD]") || line.contains("amd-test") {
        Some("amd")
    } else if line.contains("Windows NVIDIA") || line.contains("nvidia") {
        Some("nvidia")
    } else {
        None
    }
}

pub fn game_running() -> bool {
    let Ok(out) = hidden("tasklist")
        .args(["/FI", "IMAGENAME eq larp.exe", "/NH", "/FO", "CSV"])
        .stdin(Stdio::null())
        .output()
    else {
        return false;
    };
    String::from_utf8_lossy(&out.stdout)
        .to_ascii_lowercase()
        .contains("larp.exe")
}

pub fn capture_hidden(program: &Path, args: &[&str]) -> std::io::Result<(bool, String)> {
    let out = hidden(program).args(args).stdin(Stdio::null()).output()?;
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.stderr.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&String::from_utf8_lossy(&out.stderr));
    }
    Ok((out.status.success(), text))
}

pub fn nv_profile_status(larp_exe: &Path) -> String {
    match capture_hidden(larp_exe, &["nv-profile"]) {
        Ok((_ok, text)) if !text.trim().is_empty() => text.trim().to_string(),
        _ => "no se pudo leer el perfil de NVIDIA".into(),
    }
}

fn run_powershell(script: &str) -> Result<std::process::ExitStatus, String> {
    hidden("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .stdin(Stdio::null())
        .status()
        .map_err(|e| e.to_string())
}

pub fn apply_nv_profile(larp_exe: &Path, mb: u16) -> Result<(), String> {
    let quoted = ps_quote(&larp_exe.to_string_lossy());
    let script = format!(
        "$p = Start-Process -FilePath {quoted} -ArgumentList @('nv-profile','--mb','{mb}') -Verb RunAs -Wait -PassThru; exit $p.ExitCode"
    );
    let status = run_powershell(&script)?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "el perfil no se aplicó (código {:?}); ¿cancelaste el UAC?",
            status.code()
        ))
    }
}

pub fn remove_nv_profile(larp_exe: &Path) -> Result<(), String> {
    let quoted = ps_quote(&larp_exe.to_string_lossy());
    let script = format!(
        "$p = Start-Process -FilePath {quoted} -ArgumentList @('nv-profile','--remove') -Verb RunAs -Wait -PassThru; exit $p.ExitCode"
    );
    let status = run_powershell(&script)?;
    if status.success() {
        Ok(())
    } else {
        Err("no se pudo quitar el perfil (¿UAC cancelado?)".into())
    }
}

pub fn open_path(path: &Path) -> std::io::Result<()> {
    hidden("explorer.exe").arg(path).spawn()?;
    Ok(())
}

pub fn open_editor(path: &Path) -> std::io::Result<()> {
    hidden("notepad.exe").arg(path).spawn()?;
    Ok(())
}

pub fn open_url(url: &str) -> std::io::Result<()> {
    hidden("cmd.exe")
        .args(["/C", "start", "", url])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

pub fn open_graphics_settings() -> std::io::Result<()> {
    hidden("cmd.exe")
        .args(["/C", "start", "ms-settings:display-advancedgraphics"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

pub fn powershell_available() -> bool {
    which("powershell.exe").is_some()
}
