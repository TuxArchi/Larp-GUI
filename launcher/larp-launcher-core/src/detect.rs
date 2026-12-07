//! Detección del equipo: GPU, Proton, herramientas, título e instalación.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::envfile::EnvFile;

#[derive(Debug, Clone, serde::Serialize)]
pub struct Distro {
    pub id: String,
    pub name: String,
    pub arch: bool,
}

pub fn distro() -> Distro {
    let (mut id, mut name) = (String::from("unknown"), String::from("Linux"));
    if let Ok(text) = std::fs::read_to_string("/etc/os-release") {
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("ID=") {
                id = v.trim_matches('"').to_string();
            }
            if let Some(v) = line.strip_prefix("PRETTY_NAME=") {
                name = v.trim_matches('"').to_string();
            }
        }
    }
    let arch = Path::new("/etc/arch-release").exists() || id == "arch" || id == "artix";
    Distro { id, name, arch }
}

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

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Gpu {
    pub name: String,
    pub vendor: GpuVendor,
    pub vram_mb: Option<u64>,
    pub driver: Option<String>,
}

impl Default for GpuVendor {
    fn default() -> Self {
        GpuVendor::Unknown
    }
}

impl Gpu {
    pub fn short_name(&self) -> String {
        let name = self.name.trim();
        if name.is_empty() {
            return self.vendor.label().to_string();
        }
        let inner = name
            .rfind('[')
            .and_then(|start| {
                name[start + 1..]
                    .find(']')
                    .map(|end| &name[start + 1..start + 1 + end])
            })
            .unwrap_or(name);
        inner
            .split('/')
            .next()
            .unwrap_or(inner)
            .trim_start_matches("Radeon ")
            .trim()
            .to_string()
    }

    pub fn vram_gb(&self) -> Option<u64> {
        self.vram_mb.map(|mb| (mb as f64 / 1024.0).round() as u64)
    }
}

fn sysfs_gpu_vendors() -> Vec<(GpuVendor, PathBuf)> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return out;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let device = entry.path().join("device");
        let Ok(vendor) = std::fs::read_to_string(device.join("vendor")) else {
            continue;
        };
        let vendor = vendor.trim().to_ascii_lowercase();
        let kind = match vendor.as_str() {
            "0x10de" => GpuVendor::Nvidia,
            "0x1002" => GpuVendor::Amd,
            "0x8086" => GpuVendor::Intel,
            _ => GpuVendor::Other,
        };
        out.push((kind, device));
    }
    out
}

fn lspci_name(vendor: GpuVendor) -> Option<String> {
    let out = Command::new("lspci").arg("-nn").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let needle = match vendor {
        GpuVendor::Nvidia => "[10de:",
        GpuVendor::Amd => "[1002:",
        GpuVendor::Intel => "[8086:",
        _ => return None,
    };
    for line in text.lines() {
        if !(line.contains("VGA compatible controller")
            || line.contains("3D controller")
            || line.contains("Display controller"))
        {
            continue;
        }
        if !line.contains(needle) {
            continue;
        }
        let after = line.split_once(": ")?.1;
        let name = match after.rsplit_once(" [") {
            Some((head, _)) => head,
            None => after,
        };
        return Some(name.trim().to_string());
    }
    None
}

fn nvidia_smi() -> Vec<(String, u64, Option<String>)> {
    let Ok(out) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total,driver_version",
            "--format=csv,noheader,nounits",
        ])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let mut parts = line.split(',').map(str::trim);
            let name = parts.next()?.to_string();
            let vram = parts.next()?.parse::<u64>().ok()?;
            let driver = parts.next().map(|s| s.to_string());
            Some((name, vram, driver))
        })
        .collect()
}

fn amd_vram(device: &Path) -> Option<u64> {
    let bytes = std::fs::read_to_string(device.join("mem_info_vram_total"))
        .ok()?
        .trim()
        .parse::<u64>()
        .ok()?;
    Some(bytes / 1024 / 1024)
}

/// Primera GPU de AMD o NVIDIA, prefiriendo la que más VRAM tenga.
pub fn gpu() -> Gpu {
    let sys = sysfs_gpu_vendors();
    let nums = nvidia_smi();

    let mut best: Option<Gpu> = None;
    for (vendor, device) in &sys {
        if !matches!(vendor, GpuVendor::Nvidia | GpuVendor::Amd) {
            continue;
        }
        let vram = match vendor {
            GpuVendor::Nvidia => nums.first().map(|n| n.1),
            GpuVendor::Amd => amd_vram(device),
            _ => None,
        };
        let name = match vendor {
            GpuVendor::Nvidia => nums
                .first()
                .map(|n| n.0.clone())
                .or_else(|| lspci_name(*vendor))
                .unwrap_or_else(|| "NVIDIA".into()),
            GpuVendor::Amd => lspci_name(*vendor).unwrap_or_else(|| "AMD Radeon".into()),
            _ => String::new(),
        };
        let driver = match vendor {
            GpuVendor::Nvidia => nums.first().and_then(|n| n.2.clone()),
            _ => None,
        };
        let candidate = Gpu {
            name,
            vendor: *vendor,
            vram_mb: vram,
            driver,
        };
        let better = match &best {
            None => true,
            Some(current) => candidate.vram_mb.unwrap_or(0) > current.vram_mb.unwrap_or(0),
        };
        if better {
            best = Some(candidate);
        }
    }

    best.unwrap_or_else(|| Gpu {
        name: "GPU no detectada".into(),
        vendor: GpuVendor::Unknown,
        vram_mb: None,
        driver: None,
    })
}

// ------------------------------------------------------------------ Proton

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Proton {
    pub label: String,
    pub path: PathBuf,
}

impl Proton {
    pub fn is_experimental(&self) -> bool {
        self.label.contains("Experimental")
    }
    pub fn is_ge(&self) -> bool {
        self.label.starts_with("GE-Proton")
    }
}

pub fn steam_roots() -> Vec<PathBuf> {
    let home = match std::env::var_os("HOME") {
        Some(h) => PathBuf::from(h),
        None => return Vec::new(),
    };
    vec![
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".steam/root"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.steam/steam"),
    ]
}

pub fn protons() -> Vec<Proton> {
    protons_in(&steam_roots())
}

/// Partes de una etiqueta de Proton para ordenarla por versión:
/// texto y números separados, de modo que 10 > 9 y 11-17 > 9-9.
#[derive(Debug, PartialEq, Eq)]
enum LabelPart {
    Text(String),
    Num(u64),
}

impl Ord for LabelPart {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (LabelPart::Text(a), LabelPart::Text(b)) => a.cmp(b),
            (LabelPart::Num(a), LabelPart::Num(b)) => a.cmp(b),
            (LabelPart::Num(_), LabelPart::Text(_)) => std::cmp::Ordering::Less,
            (LabelPart::Text(_), LabelPart::Num(_)) => std::cmp::Ordering::Greater,
        }
    }
}

impl PartialOrd for LabelPart {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn label_parts(label: &str) -> Vec<LabelPart> {
    let mut parts: Vec<LabelPart> = Vec::new();
    let mut text = String::new();
    let mut chars = label.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch.is_ascii_digit() {
            if !text.is_empty() {
                parts.push(LabelPart::Text(std::mem::take(&mut text)));
            }
            let mut num = String::new();
            num.push(ch);
            while matches!(chars.peek(), Some(c) if c.is_ascii_digit()) {
                num.push(chars.next().unwrap());
            }
            parts.push(LabelPart::Num(num.parse().unwrap_or(0)));
        } else {
            text.extend(ch.to_lowercase());
        }
    }
    if !text.is_empty() {
        parts.push(LabelPart::Text(text));
    }
    parts
}

fn protons_in(roots: &[PathBuf]) -> Vec<Proton> {
    let mut found: Vec<Proton> = Vec::new();
    // `~/.steam/steam` y `~/.steam/root` suelen apuntar al mismo Steam que
    // `~/.local/share/Steam`: sin resolver symlinks la misma versión se
    // detecta varias veces con rutas distintas.
    let mut seen_roots: Vec<PathBuf> = Vec::new();
    for root in roots {
        let real_root = root.canonicalize().unwrap_or_else(|_| root.clone());
        if !seen_roots.contains(&real_root) {
            seen_roots.push(real_root);
        } else {
            continue;
        }
        for base in [
            root.join("steamapps/common"),
            root.join("compatibilitytools.d"),
        ] {
            let Ok(entries) = std::fs::read_dir(&base) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.join("proton").is_file() {
                    continue;
                }
                let label = entry.file_name().to_string_lossy().to_string();
                if !(label.starts_with("Proton") || label.starts_with("GE-Proton")) {
                    continue;
                }
                // Mismo directorio visto a través de symlinks: guarda solo la ruta real.
                let real = path.canonicalize().unwrap_or_else(|_| path.clone());
                if !found.iter().any(|p| p.path == real) {
                    found.push(Proton { label, path: real });
                }
            }
        }
    }
    found.sort_by(|a, b| {
        // Experimental primero, luego GE, ambos de más nuevo a más viejo.
        (!a.is_experimental())
            .cmp(&(!b.is_experimental()))
            .then_with(|| (!a.is_ge()).cmp(&(!b.is_ge())))
            .then_with(|| label_parts(&b.label).cmp(&label_parts(&a.label)))
    });
    found
}

pub fn proton_auto() -> Option<Proton> {
    protons().into_iter().next()
}

pub fn proton_at(path: &Path) -> Option<Proton> {
    path.join("proton").is_file().then(|| Proton {
        label: path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string()),
        path: path.to_path_buf(),
    })
}

// ----------------------------------------------------------- herramientas

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Tools {
    pub umu_run: bool,
    pub winetricks: bool,
    pub cabextract: bool,
    pub pkexec: bool,
    pub xdg_open: bool,
    pub bash: bool,
    pub unzip: bool,
}

impl Tools {
    pub fn missing_deps(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if !self.umu_run {
            out.push("umu-run");
        }
        if !self.winetricks {
            out.push("winetricks");
        }
        out
    }

    pub fn all_deps(&self) -> bool {
        self.missing_deps().is_empty()
    }
}

pub fn tools() -> Tools {
    Tools {
        umu_run: which("umu-run").is_some(),
        winetricks: which("winetricks").is_some(),
        cabextract: which("cabextract").is_some(),
        pkexec: which("pkexec").is_some(),
        xdg_open: which("xdg-open").is_some(),
        bash: which("bash").is_some(),
        unzip: which("unzip").is_some(),
    }
}

pub fn which(cmd: &str) -> Option<PathBuf> {
    if cmd.contains('/') {
        let path = PathBuf::from(cmd);
        return path.is_file().then_some(path);
    }
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        for extra in [
            home.join(".local/bin"),
            home.join(".cargo/bin"),
            home.join(".nix-profile/bin"),
            home.join(".local/share/flatpak/exports/bin"),
            PathBuf::from("/var/lib/flatpak/exports/bin"),
            PathBuf::from("/run/current-system/sw/bin"),
        ] {
            if !dirs.contains(&extra) {
                dirs.push(extra);
            }
        }
    }
    for dir in dirs {
        let candidate = dir.join(cmd);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// `PATH` con `~/.local/bin` delante: los scripts de larp usan `command -v`.
pub fn enriched_path() -> String {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        dirs.push(home.join(".local/bin"));
        dirs.push(home.join(".cargo/bin"));
        dirs.push(home.join(".nix-profile/bin"));
    }
    if let Some(path) = std::env::var_os("PATH") {
        let appdir = std::env::var_os("APPDIR").map(PathBuf::from);
        for dir in std::env::split_paths(&path) {
            let text = dir.to_string_lossy();
            // Nunca dejes el montaje del AppImage en el PATH del título.
            if text.contains("/.mount_") || appdir.as_deref().is_some_and(|a| dir.starts_with(a)) {
                continue;
            }
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
    }
    std::env::join_paths(dirs)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Paquetes de Arch que cubren lo que falta.
pub fn arch_packages(tools: &Tools) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !tools.umu_run {
        out.push("umu-launcher");
    }
    if !tools.winetricks {
        out.push("winetricks");
    }
    if !tools.cabextract {
        out.push("cabextract");
    }
    out
}

#[derive(Debug, Clone)]
pub struct Elevation {
    pub program: String,
    pub args: Vec<String>,
    pub note: String,
}

/// Comando de instalación de dependencias para la distro actual.
pub fn install_deps_command(tools: &Tools) -> Option<Elevation> {
    let distro = distro();
    if which("pkexec").is_none() {
        return None;
    }

    let packages: Vec<&str> = match distro.id.as_str() {
        "arch" | "artix" | "fedora" | "rhel" | "centos" => arch_packages(tools),
        "debian" | "ubuntu" | "linuxmint" | "pop" => arch_packages(tools)
            .into_iter()
            .filter(|pkg| *pkg != "umu-launcher")
            .collect(),
        _ => return None,
    };
    if packages.is_empty() {
        return None;
    }

    let mut args: Vec<String> = Vec::new();
    match distro.id.as_str() {
        "arch" | "artix" => {
            args.extend(["pacman", "-S", "--needed", "--noconfirm"].map(String::from));
        }
        "fedora" | "rhel" | "centos" => {
            args.extend(["dnf", "install", "-y"].map(String::from));
        }
        "debian" | "ubuntu" | "linuxmint" | "pop" => {
            args.extend(["apt-get", "install", "-y"].map(String::from));
        }
        _ => return None,
    }
    args.extend(packages.into_iter().map(str::to_string));

    Some(Elevation {
        program: "pkexec".into(),
        args,
        note: String::new(),
    })
}

// -------------------------------------------------------------- memoria

#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
pub struct Memory {
    pub total_mb: u64,
    pub avail_mb: u64,
}

pub fn memory() -> Memory {
    let Ok(text) = std::fs::read_to_string("/proc/meminfo") else {
        return Memory::default();
    };
    let mut mem = Memory::default();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let key = parts.next().unwrap_or_default();
        let value = parts
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        match key {
            "MemTotal:" => mem.total_mb = value / 1024,
            "MemAvailable:" => mem.avail_mb = value / 1024,
            _ => {}
        }
    }
    mem
}

// ------------------------------------------------------- instalaciones

pub fn default_fork_dir() -> PathBuf {
    std::env::var_os("HOME")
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
    let build = std::fs::read_to_string(install_dir.join("BUILD.txt")).ok()?;
    if build.contains("iceboerg00/larp-amd") {
        Some("larp-amd")
    } else if build.to_ascii_lowercase().contains("larp") {
        Some("official")
    } else {
        None
    }
}

pub fn is_install(dir: &Path) -> bool {
    dir.join("bin/larp.exe").is_file() && dir.join("linux/run.sh").is_file()
}

/// Busca una instalación existente en los sitios habituales.
pub fn find_install() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("LARP_INSTALL_DIR") {
        let path = PathBuf::from(dir);
        if is_install(&path) {
            return Some(path);
        }
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut candidates = Vec::new();
    if let Some(home) = &home {
        candidates.push(home.join("Larp"));
        candidates.push(home.join("larp"));
        candidates.push(home.join("Larp-AMD"));
        candidates.push(home.join("Larp-amd"));
        candidates.push(home.join("Games/Larp"));
        candidates.push(home.join("Games/larp"));
    }
    for root in ["/mnt", "/media", "/run/media"] {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            candidates.push(path.join("Larp"));
            candidates.push(path.join("larp"));
            if let Ok(inner) = std::fs::read_dir(&path) {
                for entry in inner.flatten() {
                    candidates.push(entry.path().join("Larp"));
                    candidates.push(entry.path().join("larp"));
                }
            }
        }
    }
    for candidate in candidates {
        if is_install(&candidate) {
            return Some(candidate);
        }
    }
    None
}

// ---------------------------------------------------------------- título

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
        dir,
        exe: path.to_path_buf(),
        version: None,
        warnings: Vec::new(),
    })
}

// ------------------------------------------------------- datos de larp

#[derive(Debug, Clone, serde::Serialize)]
pub struct LarpDirs {
    pub home: PathBuf,
    pub cache: PathBuf,
    pub prefix: PathBuf,
    pub dlss: PathBuf,
    pub play_log: PathBuf,
    pub saves: PathBuf,
}

pub fn larp_dirs(env: &EnvFile) -> LarpDirs {
    let home = env
        .get("LARP_HOME")
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
                .unwrap_or_else(|| PathBuf::from("/tmp"))
                .join("larp")
        });
    let cache = if env
        .get("LARP_HOME")
        .filter(|v| !v.trim().is_empty())
        .is_some()
    {
        home.join("cache")
    } else {
        std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("larp")
    };
    LarpDirs {
        prefix: home.join("pfx"),
        dlss: home.join("dlss"),
        play_log: home.join("play.log"),
        saves: home.join("data"),
        home,
        cache,
    }
}

/// Primera subcarpeta de `data` que contenga `saves` o `storage`.
pub fn saves_dir(dirs: &LarpDirs) -> Option<PathBuf> {
    let entries = std::fs::read_dir(&dirs.saves).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() && (path.join("saves").is_dir() || path.join("storage").is_dir()) {
            return Some(path);
        }
    }
    None
}

/// `true` si `setup.sh` ya creó el prefijo de Proton.
pub fn prefix_ready(dirs: &LarpDirs) -> bool {
    dirs.prefix.join("pfx/system.reg").is_file() || dirs.prefix.join("system.reg").is_file()
}

/// `true` si el d3dcompiler nativo de Microsoft está instalado.
pub fn native_d3dcompiler(dirs: &LarpDirs) -> bool {
    let dll = dirs
        .prefix
        .join("pfx/drive_c/windows/system32/d3dcompiler_47.dll");
    dll.metadata()
        .map(|m| m.len() >= 1_000_000)
        .unwrap_or(false)
}

pub fn dlss_bundled(dir: &Path) -> PathBuf {
    dir.join("bin/dlss/nvngx_dlss.dll")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_the_selected_executable() {
        let base = std::env::temp_dir().join(format!("larp-title-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let exe = base.join("title.exe");
        std::fs::write(&exe, b"x").unwrap();
        let info = validate_game(&exe).unwrap();
        assert_eq!(info.exe, exe);
        assert_eq!(info.dir, base);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn sorts_proton_labels_by_version() {
        // Orden natural: 10 > 9 y 11-17 > 9-9 (no lexicográfico).
        assert!(label_parts("Proton 10.0") > label_parts("Proton 9.0"));
        assert!(label_parts("GE-Proton11-17") > label_parts("GE-Proton9-9"));
        assert!(label_parts("GE-Proton9-20") > label_parts("GE-Proton9-9"));
        assert!(label_parts("Proton 8.0") > label_parts("Proton 7.0"));
    }

    #[test]
    fn detects_each_proton_once_through_symlinked_roots() {
        let base = std::env::temp_dir().join(format!("larp-protons-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        // Steam real con una herramienta GE en compatibilitytools.d.
        let real = base.join("share/Steam");
        let tool = real.join("compatibilitytools.d/GE-Proton11-17");
        std::fs::create_dir_all(&tool).unwrap();
        std::fs::write(tool.join("proton"), b"#!/bin/sh\n").unwrap();
        // `~/.steam/root` y `~/.steam/steam` apuntan al mismo Steam.
        let steam_home = base.join("home-archi");
        std::fs::create_dir_all(steam_home.join(".steam")).unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&real, steam_home.join(".steam/root")).unwrap();
            std::os::unix::fs::symlink(&real, steam_home.join(".steam/steam")).unwrap();
        }
        let roots = vec![
            real.clone(),                    // ~/.local/share/Steam
            steam_home.join(".steam/root"),  // symlink a la misma raíz
            steam_home.join(".steam/steam"), // symlink a la misma raíz
        ];
        let found = protons_in(&roots);
        assert_eq!(found.len(), 1, "la misma versión no debe repetirse: {:?}", found);
        assert_eq!(found[0].label, "GE-Proton11-17");
        assert_eq!(found[0].path.canonicalize().unwrap(), tool.canonicalize().unwrap());
        let _ = std::fs::remove_dir_all(&base);
    }
}
