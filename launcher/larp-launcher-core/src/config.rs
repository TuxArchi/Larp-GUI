//! Estado de configuración que se proyecta sobre `linux.env` y `options.ini`.

use std::path::{Path, PathBuf};

use crate::detect::Gpu;
use crate::envfile::{wine_path, EnvFile};
use crate::options::OptionsIni;

#[derive(Debug, Clone)]
pub struct Config {
    pub game_exe: String,
    pub game_dir: String,
    pub proton: String,
    pub larp_home: String,
    pub gpu: String,
    pub dlss_source: String,
    pub display_mode: String,
    pub frame_rate: String,
    pub upscaler: String,
    pub upscaler_scale: String,
    pub frame_generation: String,
    pub frame_generator: String,
    pub reflex: String,
    pub controls: String,
    pub prompts: String,
    pub mouse_sens: String,
    pub invert_y: bool,
    pub keyboard_driving: bool,
    pub ds_triggers: bool,
    pub resolution: String,
    pub hdr: bool,
    pub exposure: String,
    pub skip_intro: bool,
    pub preload_threads: String,
    pub dstorage_workers: String,
    pub dstorage_staging_mb: String,
    pub language: String,
    pub stream_budget: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            game_exe: String::new(),
            game_dir: String::new(),
            proton: String::new(),
            larp_home: String::new(),
            gpu: "auto".into(),
            dlss_source: String::new(),
            display_mode: "borderless".into(),
            frame_rate: "60".into(),
            upscaler: "auto".into(),
            upscaler_scale: "balanced".into(),
            frame_generation: "off".into(),
            frame_generator: "auto".into(),
            reflex: "auto".into(),
            controls: "auto".into(),
            prompts: "auto".into(),
            mouse_sens: "1.0".into(),
            invert_y: false,
            keyboard_driving: false,
            ds_triggers: false,
            resolution: String::new(),
            hdr: false,
            exposure: "0.0".into(),
            skip_intro: false,
            preload_threads: "auto".into(),
            dstorage_workers: "auto".into(),
            dstorage_staging_mb: "auto".into(),
            language: "auto".into(),
            stream_budget: "default".into(),
        }
    }
}

fn get(env: &EnvFile, key: &str) -> String {
    env.get(key).unwrap_or_default()
}

fn non_empty(env: &EnvFile, key: &str, fallback: &str) -> String {
    let value = get(env, key);
    if value.trim().is_empty() {
        fallback.to_string()
    } else {
        value
    }
}

fn boolean(env: &EnvFile, key: &str) -> bool {
    matches!(
        get(env, key).trim().to_ascii_lowercase().as_str(),
        "1" | "on" | "true" | "yes"
    )
}

impl Config {
    pub fn load(env: &EnvFile, options: &OptionsIni, game_exe: Option<&Path>) -> Self {
        let exe_path = game_exe.map(Path::to_path_buf).or_else(|| {
            env.get("LARP_GAME_EXE")
                .filter(|v| !v.trim().is_empty())
                .map(PathBuf::from)
                .filter(|p| p.is_file())
        });
        let game_exe = exe_path
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let game_dir = exe_path
            .as_ref()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        let mut cfg = Self {
            game_exe,
            game_dir,
            proton: non_empty(env, "PROTONPATH", ""),
            larp_home: non_empty(env, "LARP_HOME", ""),
            gpu: non_empty(env, "LARP_LINUX_GPU", "auto"),
            dlss_source: non_empty(env, "LARP_DLSS_SOURCE_DIR", ""),
            display_mode: non_empty(env, "LARP_DISPLAY_MODE", "borderless"),
            frame_rate: non_empty(
                env,
                "LARP_FRAME_RATE",
                &options.get("frame_rate").unwrap_or_else(|| "60".into()),
            ),
            upscaler: non_empty(env, "LARP_UPSCALER", "auto"),
            upscaler_scale: non_empty(env, "LARP_UPSCALER_SCALE", "balanced"),
            frame_generation: non_empty(env, "LARP_FRAME_GENERATION", "off"),
            frame_generator: non_empty(env, "LARP_FRAME_GENERATOR", "auto"),
            reflex: non_empty(env, "LARP_REFLEX", "auto"),
            controls: non_empty(env, "LARP_CONTROLS", "auto"),
            prompts: non_empty(env, "LARP_PROMPTS", "auto"),
            mouse_sens: non_empty(env, "LARP_MOUSE_SENS", "1.0"),
            invert_y: boolean(env, "LARP_MOUSE_INVERT_Y"),
            keyboard_driving: boolean(env, "LARP_KEYBOARD_DRIVING"),
            ds_triggers: boolean(env, "LARP_DS_TRIGGERS"),
            resolution: get(env, "LARP_RESOLUTION"),
            hdr: boolean(env, "LARP_HDR"),
            exposure: non_empty(env, "LARP_EXPOSURE", "0.0"),
            skip_intro: boolean(env, "LARP_SKIP_INTRO"),
            preload_threads: non_empty(env, "LARP_PRELOAD_THREADS", "auto"),
            dstorage_workers: non_empty(env, "LARP_DSTORAGE_WORKERS", "auto"),
            dstorage_staging_mb: non_empty(env, "LARP_DSTORAGE_STAGING_MB", "auto"),
            language: non_empty(env, "LARP_LANGUAGE", "auto"),
            stream_budget: options
                .get("stream_budget")
                .unwrap_or_else(|| "default".into()),
        };
        if cfg.frame_generation.trim().is_empty() {
            cfg.frame_generation = "off".into();
        }
        if cfg.frame_generation == "0" {
            cfg.frame_generation = "off".into();
        }
        if cfg.upscaler.trim().is_empty() {
            cfg.upscaler = "auto".into();
        }
        cfg
    }

    pub fn game_exe(&self) -> Option<PathBuf> {
        let path = PathBuf::from(self.game_exe.trim());
        path.is_file().then_some(path)
    }

    /// Escribe las claves gestionadas, quitando las que vuelven a `auto`.
    pub fn apply_to(&self, env: &mut EnvFile, install_dir: &Path, gpu: &Gpu) {
        if self.game_exe.trim().is_empty() {
            env.remove("LARP_GAME_EXE");
        } else {
            env.set("LARP_GAME_EXE", self.game_exe.trim());
        }
        set_or_remove(env, "PROTONPATH", self.proton.trim());
        set_or_remove(env, "LARP_HOME", self.larp_home.trim());
        if self.gpu == "auto" {
            env.remove("LARP_LINUX_GPU");
        } else {
            env.set("LARP_LINUX_GPU", &self.gpu);
        }
        set_or_remove(env, "LARP_DLSS_SOURCE_DIR", self.dlss_source.trim());
        set_or_remove(env, "LARP_DISPLAY_MODE", self.display_mode.trim());
        set_or_remove(env, "LARP_FRAME_RATE", self.frame_rate.trim());

        if self.upscaler == "auto" {
            env.remove("LARP_UPSCALER");
        } else {
            env.set("LARP_UPSCALER", &self.upscaler);
        }
        env.set("LARP_UPSCALER_SCALE", &self.upscaler_scale);

        if matches!(self.frame_generation.as_str(), "off" | "") {
            env.remove("LARP_FRAME_GENERATION");
            env.remove("LARP_FRAME_GENERATOR");
        } else {
            env.set("LARP_FRAME_GENERATION", &self.frame_generation);
            if matches!(self.frame_generator.as_str(), "auto" | "") {
                env.remove("LARP_FRAME_GENERATOR");
            } else {
                env.set("LARP_FRAME_GENERATOR", &self.frame_generator);
            }
        }
        if self.reflex == "auto" {
            env.remove("LARP_REFLEX");
        } else {
            env.set("LARP_REFLEX", &self.reflex);
        }

        if self.controls == "auto" {
            env.remove("LARP_CONTROLS");
        } else {
            env.set("LARP_CONTROLS", &self.controls);
        }
        if self.prompts == "auto" {
            env.remove("LARP_PROMPTS");
        } else {
            env.set("LARP_PROMPTS", &self.prompts);
        }
        env.set("LARP_MOUSE_SENS", &self.mouse_sens);
        bool_key(env, "LARP_MOUSE_INVERT_Y", self.invert_y);
        bool_key(env, "LARP_KEYBOARD_DRIVING", self.keyboard_driving);
        bool_key(env, "LARP_DS_TRIGGERS", self.ds_triggers);
        set_or_remove(env, "LARP_RESOLUTION", self.resolution.trim());
        bool_key(env, "LARP_HDR", self.hdr);
        if self.exposure.trim() == "0.0" || self.exposure.trim().is_empty() {
            env.remove("LARP_EXPOSURE");
        } else {
            env.set("LARP_EXPOSURE", self.exposure.trim());
        }
        bool_key(env, "LARP_SKIP_INTRO", self.skip_intro);
        set_or_remove(
            env,
            "LARP_PRELOAD_THREADS",
            auto_empty(&self.preload_threads),
        );
        set_or_remove(
            env,
            "LARP_DSTORAGE_WORKERS",
            auto_empty(&self.dstorage_workers),
        );
        set_or_remove(
            env,
            "LARP_DSTORAGE_STAGING_MB",
            auto_empty(&self.dstorage_staging_mb),
        );
        if self.language == "auto" {
            env.remove("LARP_LANGUAGE");
        } else {
            env.set("LARP_LANGUAGE", &self.language);
        }

        // En AMD, run.sh sólo activa FSR si le damos la carpeta del paquete.
        let vendor = if self.gpu == "auto" {
            gpu.vendor
        } else if self.gpu == "amd" {
            crate::detect::GpuVendor::Amd
        } else if self.gpu == "nvidia" {
            crate::detect::GpuVendor::Nvidia
        } else {
            gpu.vendor
        };
        let fsr = install_dir.join("bin/fsr");
        let fsr_path = env.get("LARP_FSR_PATH").unwrap_or_default();
        if vendor == crate::detect::GpuVendor::Amd {
            if self.upscaler == "fsr" && fsr.is_dir() {
                if fsr_path.trim().is_empty() || managed_fsr_path(&fsr_path) {
                    env.set("LARP_FSR_PATH", &wine_path(&fsr));
                }
            } else if self.upscaler == "auto" && managed_fsr_path(&fsr_path) {
                env.remove("LARP_FSR_PATH");
            }
        }
    }

    /// `options.ini`: frame rate y presupuesto de texturas.
    pub fn apply_options(&self, install_dir: &Path) {
        let path = install_dir.join("options.ini");
        if !path.is_file() {
            return;
        }
        let mut options = OptionsIni::load(&path);
        if !self.frame_rate.trim().is_empty() {
            options.set("frame_rate", self.frame_rate.trim());
        }
        if !self.stream_budget.trim().is_empty() {
            options.set("stream_budget", self.stream_budget.trim());
        }
        let _ = options.save(&path);
    }
}

/// Variables propias de larp-amd. Se quitan al volver al perfil oficial.
pub fn apply_fork(env: &mut EnvFile, settings: &crate::settings::Settings) {
    if !settings.is_fork() {
        for key in [
            "LARP_HEAP_FIRST_LANE",
            "LARP_HOST_MAX_WAVE",
            "LARP_FSR_FG_VERSION",
            "LARP_MNK",
            "LARP_D3D12_DRED",
        ] {
            env.remove(key);
        }
        return;
    }
    match settings.heap_first_lane.as_str() {
        "on" => env.set("LARP_HEAP_FIRST_LANE", "1"),
        "off" => env.set("LARP_HEAP_FIRST_LANE", "0"),
        _ => {
            env.remove("LARP_HEAP_FIRST_LANE");
        }
    }
    match settings.wave_lanes.as_str() {
        "32" | "64" => env.set("LARP_HOST_MAX_WAVE", settings.wave_lanes.trim()),
        _ => {
            env.remove("LARP_HOST_MAX_WAVE");
        }
    }
    match settings.fsr_fg_version.as_str() {
        "3.1" | "4.0" => env.set("LARP_FSR_FG_VERSION", settings.fsr_fg_version.trim()),
        _ => {
            env.remove("LARP_FSR_FG_VERSION");
        }
    }
    if settings.darner_mouse {
        env.set("LARP_MNK", "1");
    } else {
        env.remove("LARP_MNK");
    }
    if settings.gpu_debug {
        env.set("LARP_D3D12_DRED", "1");
    } else {
        env.remove("LARP_D3D12_DRED");
    }
}

/// Ruta `.../bin/fsr` que generó el propio lanzador para un paquete de larp.
fn managed_fsr_path(value: &str) -> bool {
    let text = value.replace('\\', "/").to_ascii_lowercase();
    text.trim_end_matches('/').ends_with("/bin/fsr")
}

fn auto_empty(value: &str) -> &str {
    if value == "auto" {
        ""
    } else {
        value.trim()
    }
}

fn set_or_remove(env: &mut EnvFile, key: &str, value: &str) {
    if value.trim().is_empty() {
        env.remove(key);
    } else {
        env.set(key, value.trim());
    }
}

fn bool_key(env: &mut EnvFile, key: &str, on: bool) {
    if on {
        env.set(key, "1");
    } else {
        env.remove(key);
    }
}

/// Perfil recomendado de consola según la VRAM.
pub fn default_console(gpu: &Gpu) -> &'static str {
    match gpu.vram_mb {
        Some(v) if v >= 14 * 1024 => "series-x",
        Some(_) => "series-s",
        None => "series-x",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::GpuVendor;

    #[test]
    fn detects_a_managed_fsr_path() {
        assert!(managed_fsr_path("Z:\\ruta\\Larp\\bin\\fsr"));
        assert!(managed_fsr_path("/ruta/Larp/bin/fsr/"));
        assert!(!managed_fsr_path("Z:\\otra\\carpeta\\fsr"));
        assert!(!managed_fsr_path(""));
    }

    #[test]
    fn auto_upscaler_does_not_enable_fsr_by_itself() {
        let gpu = Gpu {
            vendor: GpuVendor::Amd,
            ..Default::default()
        };
        let base = std::env::temp_dir().join(format!("larp-fsr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("bin/fsr")).unwrap();
        let mut env = EnvFile::default();
        env.set("LARP_FSR_PATH", "Z:\\ruta\\Larp\\bin\\fsr");
        let mut cfg = Config::default();
        cfg.upscaler = "auto".into();
        cfg.apply_to(&mut env, &base, &gpu);
        assert!(!env.contains("LARP_FSR_PATH"));

        env.set("LARP_FSR_PATH", "Z:\\ruta\\Larp\\bin\\fsr");
        cfg.upscaler = "fsr".into();
        cfg.apply_to(&mut env, &base, &gpu);
        assert!(env
            .get("LARP_FSR_PATH")
            .is_some_and(|v| v.ends_with("\\bin\\fsr")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn writes_and_removes_managed_keys() {
        let path = std::env::temp_dir().join(format!("larp-config-{}.env", std::process::id()));
        std::fs::write(&path, "OTRA=1\n").unwrap();
        let mut env = EnvFile::load(&path);
        let _ = std::fs::remove_file(&path);
        let gpu = Gpu {
            vendor: GpuVendor::Nvidia,
            ..Default::default()
        };
        let mut cfg = Config::default();
        cfg.game_exe = "/tmp/title.exe".into();
        cfg.hdr = true;
        cfg.upscaler = "dlss".into();
        cfg.apply_to(&mut env, Path::new("/tmp"), &gpu);
        assert_eq!(env.get("LARP_GAME_EXE").as_deref(), Some("/tmp/title.exe"));
        assert_eq!(env.get("LARP_HDR").as_deref(), Some("1"));
        assert_eq!(env.get("LARP_UPSCALER").as_deref(), Some("dlss"));
        assert!(!env.contains("LARP_CONTROLS"));
        assert!(env.contains("OTRA"));
    }
}
