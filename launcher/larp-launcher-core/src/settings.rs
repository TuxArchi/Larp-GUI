//! Preferencias del lanzador (`~/.config/larp-launcher/config.toml`).
//!
//! Lo que afecta al título (rutas, Proton, variables `LARP_*`) vive en
//! `~/.config/larp/linux.env`; aquí sólo se guarda lo propio de la interfaz.

use std::path::PathBuf;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    /// Carpeta donde está el paquete de larp (la que contiene `bin/`).
    #[serde(default)]
    pub dir: String,
    /// `series-x` o `series-s`.
    #[serde(default = "default_console")]
    pub console: String,
    /// Versión concreta a instalar; vacío = la última.
    #[serde(default)]
    pub install_version: String,
    #[serde(default = "yes")]
    pub notify_updates: bool,
    #[serde(default)]
    pub auto_update: bool,
    /// Incluir releases marcados como pre-release.
    #[serde(default)]
    pub include_prerelease: bool,
    /// Borrar pipelines/shaders al cambiar de versión de larp.
    #[serde(default = "yes")]
    pub clear_cache_on_switch: bool,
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
    /// Guardado para no repetir el aviso de "instalación preparada".
    #[serde(default)]
    pub seen_version: String,
    /// Menú de mods (Z-ROX) activado al jugar.
    #[serde(default)]
    pub mod_menu: bool,
    /// Tecla que abre el menú de mods (`F1`…`F12` o `none`).
    #[serde(default = "default_mod_menu_key")]
    pub mod_menu_key: String,
}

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
fn default_mod_menu_key() -> String {
    crate::modmenu::DEFAULT_KEY.into()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dir: String::new(),
            console: default_console(),
            install_version: String::new(),
            notify_updates: true,
            auto_update: false,
            include_prerelease: false,
            clear_cache_on_switch: true,
            close_on_play: true,
            lang: default_lang(),
            screen: String::new(),
            zoom: 1.0,
            win_w: 0.0,
            win_h: 0.0,
            win_x: 0.0,
            win_y: 0.0,
            seen_version: String::new(),
            mod_menu: false,
            mod_menu_key: default_mod_menu_key(),
        }
    }
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("larp-launcher/config.toml")
}

pub fn cache_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("larp-launcher")
}

pub fn log_path() -> PathBuf {
    cache_dir().join("launcher.log")
}

impl Settings {
    pub fn load() -> Self {
        let text = std::fs::read_to_string(config_path()).unwrap_or_default();
        let mut settings: Self = toml::from_str(&text).unwrap_or_default();
        settings.normalize();
        settings
    }

    fn normalize(&mut self) {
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
