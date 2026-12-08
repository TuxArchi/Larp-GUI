//! Ajustes persistentes del lanzador de Windows.

use std::path::{Path, PathBuf};

use crate::options::OptionsIni;
use crate::release::Channel;

fn yes() -> bool {
    true
}
fn one() -> f32 {
    1.0
}
fn default_lang() -> String {
    "es".into()
}
fn default_console() -> String {
    String::new()
}
fn default_display() -> String {
    "borderless".into()
}
fn default_frame_rate() -> String {
    "60".into()
}
fn default_stream() -> String {
    "default".into()
}
fn default_upscaler() -> String {
    "auto".into()
}
fn default_scale() -> String {
    "balanced".into()
}
fn default_off() -> String {
    "off".into()
}
fn default_auto() -> String {
    "auto".into()
}
fn default_fork_option() -> String {
    "default".into()
}
fn default_sens() -> String {
    "1.0".into()
}
fn default_exposure() -> String {
    "0.0".into()
}
fn default_mod_menu_key() -> String {
    crate::modmenu::DEFAULT_KEY.into()
}

fn default_profile() -> String {
    "official".into()
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub dir: String,
    /// `official` o `larp-amd`.
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default)]
    pub dir_official: String,
    #[serde(default)]
    pub dir_fork: String,
    #[serde(default)]
    pub include_fork_tests: bool,
    #[serde(default = "default_fork_option")]
    pub heap_first_lane: String,
    #[serde(default = "default_fork_option")]
    pub wave_lanes: String,
    #[serde(default = "default_fork_option")]
    pub fsr_fg_version: String,
    #[serde(default)]
    pub darner_mouse: bool,
    #[serde(default)]
    pub gpu_debug: bool,
    /// `auto`, `nvidia` o `amd`.
    #[serde(default = "default_auto")]
    pub channel: String,
    /// `series-x` o `series-s`.
    #[serde(default = "default_console")]
    pub console: String,
    #[serde(default)]
    pub install_version: String,
    #[serde(default = "yes")]
    pub clear_cache_on_switch: bool,
    #[serde(default = "yes")]
    pub notify_updates: bool,
    #[serde(default)]
    pub auto_update: bool,
    #[serde(default = "yes")]
    pub close_on_play: bool,
    #[serde(default = "default_lang")]
    pub lang: String,
    #[serde(default)]
    pub screen: String,
    #[serde(default = "one")]
    pub zoom: f32,
    #[serde(default)]
    pub win_w: f32,
    #[serde(default)]
    pub win_h: f32,
    #[serde(default)]
    pub win_x: f32,
    #[serde(default)]
    pub win_y: f32,

    #[serde(default, alias = "game_dir")]
    pub game_exe: String,
    #[serde(default = "default_display")]
    pub display_mode: String,
    #[serde(default = "default_frame_rate")]
    pub frame_rate: String,
    #[serde(default = "default_stream")]
    pub stream_budget: String,
    #[serde(default = "yes")]
    pub skip_intro: bool,
    #[serde(default = "default_upscaler")]
    pub upscaler: String,
    #[serde(default = "default_scale")]
    pub upscaler_scale: String,
    #[serde(default = "default_off")]
    pub frame_generation: String,
    #[serde(default = "default_auto")]
    pub frame_generator: String,
    #[serde(default = "default_auto")]
    pub reflex: String,
    #[serde(default)]
    pub hdr: bool,
    #[serde(default = "default_exposure")]
    pub exposure: String,
    #[serde(default)]
    pub resolution: String,
    #[serde(default = "default_auto")]
    pub controls: String,
    #[serde(default = "default_auto")]
    pub prompts: String,
    #[serde(default = "default_sens")]
    pub mouse_sens: String,
    #[serde(default)]
    pub invert_y: bool,
    #[serde(default)]
    pub keyboard_driving: bool,
    #[serde(default = "yes")]
    pub vehicle_auto_center: bool,
    #[serde(default = "yes")]
    pub ds_triggers: bool,
    #[serde(default)]
    pub ds_rumble: bool,
    #[serde(default)]
    pub ds_lightbar: String,
    #[serde(default = "default_auto")]
    pub preload_threads: String,
    #[serde(default = "default_auto")]
    pub dstorage_workers: String,
    #[serde(default = "default_auto")]
    pub dstorage_staging_mb: String,
    #[serde(default = "default_auto")]
    pub game_language: String,
    #[serde(default = "yes")]
    pub trainer: bool,
    #[serde(default)]
    pub mfg_unlocker: bool,
    #[serde(default)]
    pub cvv: bool,
    #[serde(default)]
    pub first_person: bool,
    #[serde(default)]
    pub no_mods: bool,
    /// `1024`, `2048` o vacío.
    #[serde(default)]
    pub nv_heap: String,
    #[serde(default)]
    pub seen_version: String,
    /// Menú de mods (Z-ROX) activado al jugar.
    #[serde(default)]
    pub mod_menu: bool,
    /// Tecla que abre el menú de mods (`F1`…`F12` o `none`).
    #[serde(default = "default_mod_menu_key")]
    pub mod_menu_key: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dir: String::new(),
            profile: "official".into(),
            dir_official: String::new(),
            dir_fork: String::new(),
            include_fork_tests: false,
            heap_first_lane: "default".into(),
            wave_lanes: "default".into(),
            fsr_fg_version: "default".into(),
            darner_mouse: false,
            gpu_debug: false,
            channel: "auto".into(),
            console: String::new(),
            install_version: String::new(),
            clear_cache_on_switch: true,
            notify_updates: true,
            auto_update: false,
            close_on_play: true,
            lang: "es".into(),
            screen: String::new(),
            zoom: 1.0,
            win_w: 0.0,
            win_h: 0.0,
            win_x: 0.0,
            win_y: 0.0,
            game_exe: String::new(),
            display_mode: "borderless".into(),
            frame_rate: "60".into(),
            stream_budget: "default".into(),
            skip_intro: true,
            upscaler: "auto".into(),
            upscaler_scale: "balanced".into(),
            frame_generation: "off".into(),
            frame_generator: "auto".into(),
            reflex: "auto".into(),
            hdr: false,
            exposure: "0.0".into(),
            resolution: String::new(),
            controls: "auto".into(),
            prompts: "auto".into(),
            mouse_sens: "1.0".into(),
            invert_y: false,
            keyboard_driving: false,
            vehicle_auto_center: true,
            ds_triggers: true,
            ds_rumble: false,
            ds_lightbar: String::new(),
            preload_threads: "auto".into(),
            dstorage_workers: "auto".into(),
            dstorage_staging_mb: "auto".into(),
            game_language: "auto".into(),
            trainer: true,
            mfg_unlocker: false,
            cvv: false,
            first_person: false,
            no_mods: false,
            nv_heap: String::new(),
            seen_version: String::new(),
            mod_menu: false,
            mod_menu_key: default_mod_menu_key(),
        }
    }
}

fn appdata() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("AppData/Roaming"))
        })
        .unwrap_or_else(|| PathBuf::from("."))
}

fn localappdata() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("AppData/Local")))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_path() -> PathBuf {
    appdata().join("larp-launcher/config.toml")
}

pub fn cache_dir() -> PathBuf {
    localappdata().join("larp-launcher")
}

pub fn log_path() -> PathBuf {
    cache_dir().join("launcher.log")
}

pub fn default_install_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(|h| PathBuf::from(h).join("Larp"))
        .unwrap_or_else(|| PathBuf::from("Larp"))
}

impl Settings {
    pub fn is_fork(&self) -> bool {
        self.profile == "larp-amd"
    }

    pub fn channel(&self) -> Channel {
        Channel::from_id(&self.channel)
    }

    pub fn console(&self) -> &str {
        if self.console == "series-s" {
            "series-s"
        } else {
            "series-x"
        }
    }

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
        if self.is_fork() {
            options.set("heap_first_lane", &self.heap_first_lane);
            options.set("wave_lanes", &self.wave_lanes);
            options.set("fsr_fg_version", &self.fsr_fg_version);
            options.set("darner_mouse", if self.darner_mouse { "on" } else { "off" });
            options.set("gpu_debug", if self.gpu_debug { "on" } else { "off" });
        } else {
            for key in [
                "heap_first_lane",
                "wave_lanes",
                "fsr_fg_version",
                "darner_mouse",
                "gpu_debug",
            ] {
                options.remove(key);
            }
        }
        let _ = options.save(&path);
    }

    pub fn launch_env(&self, install_dir: &Path) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        let mut set = |key: &str, value: &str| out.push((key.to_string(), value.to_string()));
        set(
            "LARP_CACHE_DIR",
            &install_dir.join("cache").to_string_lossy(),
        );
        set("LARP_DATA_DIR", &install_dir.join("data").to_string_lossy());
        set(
            "LARP_DLSS_PATH",
            &install_dir.join("bin").join("dlss").to_string_lossy(),
        );
        set(
            "LARP_FSR_PATH",
            &install_dir.join("bin").join("fsr").to_string_lossy(),
        );
        set("LARP_FRAME_RATE", self.frame_rate.trim());
        set("LARP_DS_TRIGGERS", if self.ds_triggers { "1" } else { "0" });
        set("LARP_TRAINER", if self.trainer { "1" } else { "0" });
        set(
            "LARP_PROMPTS",
            if self.prompts.is_empty() {
                "auto"
            } else {
                &self.prompts
            },
        );
        set(
            "LARP_CONTROLS",
            if self.controls.is_empty() {
                "auto"
            } else {
                &self.controls
            },
        );
        set(
            "LARP_DISPLAY_MODE",
            if self.display_mode.is_empty() {
                "borderless"
            } else {
                &self.display_mode
            },
        );
        if self.upscaler != "auto" {
            set("LARP_UPSCALER", &self.upscaler);
        }
        set("LARP_UPSCALER_SCALE", &self.upscaler_scale);
        if self.frame_generation != "off" && !self.frame_generation.is_empty() {
            set("LARP_FRAME_GENERATION", &self.frame_generation);
            if self.frame_generator != "auto" && !self.frame_generator.is_empty() {
                set("LARP_FRAME_GENERATOR", &self.frame_generator);
            }
        }
        if self.reflex != "auto" {
            set("LARP_REFLEX", &self.reflex);
        }
        if self.hdr {
            set("LARP_HDR", "1");
        }
        if self.exposure.trim() != "0.0" && !self.exposure.trim().is_empty() {
            set("LARP_EXPOSURE", self.exposure.trim());
        }
        if !self.resolution.trim().is_empty() {
            set("LARP_RESOLUTION", self.resolution.trim());
        }
        if self.mouse_sens.trim() != "1.0" && !self.mouse_sens.trim().is_empty() {
            set("LARP_MOUSE_SENS", self.mouse_sens.trim());
        }
        if self.invert_y {
            set("LARP_MOUSE_INVERT_Y", "1");
        }
        if self.keyboard_driving {
            set("LARP_KEYBOARD_DRIVING", "1");
        }
        if !self.vehicle_auto_center {
            set("LARP_VEHICLE_AUTO_CENTER", "0");
        }
        if self.ds_rumble {
            set("LARP_DS_TRIGGER_RUMBLE", "1");
        }
        if !self.ds_lightbar.trim().is_empty() {
            set("LARP_DS_LIGHTBAR", self.ds_lightbar.trim());
        }
        for (key, value) in [
            ("LARP_PRELOAD_THREADS", self.preload_threads.as_str()),
            ("LARP_DSTORAGE_WORKERS", self.dstorage_workers.as_str()),
            (
                "LARP_DSTORAGE_STAGING_MB",
                self.dstorage_staging_mb.as_str(),
            ),
        ] {
            if value != "auto" && !value.trim().is_empty() {
                set(key, value);
            }
        }
        if self.game_language != "auto" {
            set("LARP_LANGUAGE", &self.game_language);
        }
        if self.mfg_unlocker {
            set("LARP_MFG_UNLOCKER", "1");
        }
        if self.cvv {
            set("LARP_CVV", "1");
        }
        if self.first_person {
            set("LARP_FIRST_PERSON", "1");
        }
        if self.no_mods {
            set("LARP_NO_MODS", "1");
        }
        if self.is_fork() {
            // larp-amd lee estas claves de options.ini en su launch.ps1; el
            // lanzador genera su propio script, así que las traduce aquí.
            let options = OptionsIni::load(&install_dir.join("options.ini"));
            let get = |key: &str| options.get(key).unwrap_or_default();
            match get("heap_first_lane").as_str() {
                "on" => set("LARP_HEAP_FIRST_LANE", "1"),
                "off" => set("LARP_HEAP_FIRST_LANE", "0"),
                _ => {}
            }
            match get("wave_lanes").as_str() {
                "32" => set("LARP_HOST_MAX_WAVE", "32"),
                "64" => set("LARP_HOST_MAX_WAVE", "64"),
                _ => {}
            }
            match get("fsr_fg_version").as_str() {
                "3.1" => set("LARP_FSR_FG_VERSION", "3.1"),
                "4.0" => set("LARP_FSR_FG_VERSION", "4.0"),
                _ => {}
            }
            if get("darner_mouse") == "on" {
                set("LARP_MNK", "1");
            }
            if get("gpu_debug") == "on" {
                set("LARP_D3D12_DRED", "1");
            }
            if get("mesh_counts") == "exact" {
                set("LARP_MESH_COUNTS", "exact");
            }
            if get("audio_reverb") == "off" {
                set("LARP_DSP_CONVOLVE", "0");
            }
            if get("byte_views") == "off" {
                set("LARP_BYTE_VIEWS", "0");
            }
            if get("shader_replace") == "off" {
                set("LARP_SHADER_REPLACE", "0");
            }
            let gain = get("audio_gain");
            if gain != "default" && !gain.is_empty() {
                set("LARP_DSP_GAIN", &gain);
            }
        }
        out
    }

    pub fn load() -> Self {
        let text = std::fs::read_to_string(config_path()).unwrap_or_default();
        let mut settings: Self = toml::from_str(&text).unwrap_or_default();
        settings.normalize();
        settings
    }

    fn normalize(&mut self) {
        if !matches!(self.profile.as_str(), "official" | "larp-amd") {
            self.profile = "official".into();
        }
        if !matches!(self.heap_first_lane.as_str(), "default" | "on" | "off") {
            self.heap_first_lane = "default".into();
        }
        if !matches!(self.wave_lanes.as_str(), "default" | "32" | "64") {
            self.wave_lanes = "default".into();
        }
        if !matches!(self.fsr_fg_version.as_str(), "default" | "3.1" | "4.0") {
            self.fsr_fg_version = "default".into();
        }
        let key = self.mod_menu_key.trim();
        let valid = key.eq_ignore_ascii_case("none")
            || crate::modmenu::KEYS
                .iter()
                .any(|k| k.eq_ignore_ascii_case(key));
        self.mod_menu_key = if valid {
            key.to_string()
        } else {
            default_mod_menu_key()
        };
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = toml::to_string_pretty(self)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        std::fs::write(path, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fork_launch_env_reads_options() {
        let base = std::env::temp_dir().join(format!("larp-fork-env-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(
            base.join("options.ini"),
            "heap_first_lane = on\nwave_lanes = 32\nfsr_fg_version = 4.0\ndarner_mouse = on\ngpu_debug = on\nshader_replace = off\n",
        )
        .unwrap();
        let mut settings = Settings::default();
        settings.profile = "larp-amd".into();
        let env = settings.launch_env(&base);
        let get = |key: &str| env.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
        assert_eq!(get("LARP_HEAP_FIRST_LANE"), Some("1"));
        assert_eq!(get("LARP_HOST_MAX_WAVE"), Some("32"));
        assert_eq!(get("LARP_FSR_FG_VERSION"), Some("4.0"));
        assert_eq!(get("LARP_MNK"), Some("1"));
        assert_eq!(get("LARP_D3D12_DRED"), Some("1"));
        assert_eq!(get("LARP_SHADER_REPLACE"), Some("0"));
        let _ = std::fs::remove_dir_all(&base);
    }
}
