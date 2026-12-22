//! Lectura y escritura conservadora de `~/.config/larp/linux.env`.
//!
//! Se conservan los comentarios y las claves que no gestiona el lanzador.
//! Sólo se reemplazan las claves que aparecen en [`MANAGED`].

use std::path::{Path, PathBuf};

/// Claves que escribe el lanzador.
pub const MANAGED: &[&str] = &[
    "LARP_GAME_EXE",
    "PROTONPATH",
    "LARP_HOME",
    "LARP_LINUX_GPU",
    "LARP_DLSS_SOURCE_DIR",
    "LARP_DISPLAY_MODE",
    "LARP_FRAME_RATE",
    "LARP_UPSCALER",
    "LARP_UPSCALER_SCALE",
    "LARP_FRAME_GENERATION",
    "LARP_FRAME_GENERATOR",
    "LARP_REFLEX",
    "LARP_PROMPTS",
    "LARP_CONTROLS",
    "LARP_MOUSE_SENS",
    "LARP_MOUSE_INVERT_Y",
    "LARP_KEYBOARD_DRIVING",
    "LARP_DS_TRIGGERS",
    "LARP_RESOLUTION",
    "LARP_HDR",
    "LARP_EXPOSURE",
    "LARP_SKIP_INTRO",
    "LARP_PRELOAD_THREADS",
    "LARP_DSTORAGE_WORKERS",
    "LARP_DSTORAGE_STAGING_MB",
    "LARP_LANGUAGE",
    "LARP_FSR_PATH",
];

const HEADER: &[&str] = &[
    "# Configuración local de larp en Linux.",
    "# La escribe Larp Launcher. Puedes editar las claves a mano:",
    "# las que no gestiona el lanzador se conservan.",
    "",
];

#[derive(Debug, Clone, Default)]
pub struct EnvFile {
    lines: Vec<String>,
}

impl EnvFile {
    pub fn load(path: &Path) -> Self {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        Self {
            lines: text.lines().map(|l| l.to_string()).collect(),
        }
    }

    /// Valor actual de una clave (admite comillas simples o dobles).
    pub fn get(&self, key: &str) -> Option<String> {
        for line in &self.lines {
            if let Some((k, v)) = split(line) {
                if k == key {
                    return Some(unquote(v));
                }
            }
        }
        None
    }

    /// Fija una clave: reemplaza la línea existente o la añade al final.
    pub fn set(&mut self, key: &str, value: &str) {
        let rendered = render(key, value);
        for line in &mut self.lines {
            if let Some((k, _)) = split(line) {
                if k == key {
                    *line = rendered;
                    return;
                }
            }
        }
        self.lines.push(rendered);
    }

    pub fn remove(&mut self, key: &str) {
        self.lines.retain(|line| match split(line) {
            Some((k, _)) => k != key,
            None => true,
        });
    }

    /// `true` si la clave está en el fichero, aunque esté vacía.
    pub fn contains(&self, key: &str) -> bool {
        self.lines
            .iter()
            .any(|line| split(line).is_some_and(|(k, _)| k == key))
    }

    /// Todas las claves `VALOR` del fichero (los comentarios se ignoran).
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.lines.iter().filter_map(|line| split(line))
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        if self.lines.iter().all(|line| line.trim().is_empty()) {
            for line in HEADER {
                out.push_str(line);
                out.push('\n');
            }
        }
        for line in &self.lines {
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.render())
    }
}

/// Ruta estándar que leen los scripts de larp.
pub fn default_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("larp/linux.env")
}

/// Convierte una ruta de Linux a la ruta `Z:\...` que entiende Wine.
pub fn wine_path(path: &Path) -> String {
    let text = path.to_string_lossy().replace('/', "\\");
    format!("Z:{text}")
}

fn split(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let (key, value) = trimmed.split_once('=')?;
    let key = key.trim();
    if key.is_empty() {
        return None;
    }
    Some((key, value.trim()))
}

fn unquote(value: &str) -> String {
    if value.len() >= 2 {
        let bytes = value.as_bytes();
        let first = bytes[0] as char;
        let last = bytes[value.len() - 1] as char;
        if (first == '"' && last == '"') || (first == '\'' && last == '\'') {
            let inner = &value[1..value.len() - 1];
            if first == '\'' {
                return inner.to_string();
            }
            let mut out = String::with_capacity(inner.len());
            let mut chars = inner.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    if let Some(next) = chars.next() {
                        out.push(match next {
                            'n' => '\n',
                            't' => '\t',
                            _ => next,
                        });
                    } else {
                        out.push('\\');
                    }
                } else {
                    out.push(c);
                }
            }
            return out;
        }
    }
    value.to_string()
}

fn render(key: &str, value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 8);
    for c in value.chars() {
        match c {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '$' => escaped.push_str("\\$"),
            '`' => escaped.push_str("\\`"),
            '\n' => escaped.push_str("\\n"),
            '\r' => {}
            _ => escaped.push(c),
        }
    }
    format!("{key}=\"{escaped}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_comments_and_unknown_keys() {
        let mut env = EnvFile {
            lines: vec![
                "# hola".into(),
                "OTRA=1".into(),
                "LARP_CONTROLS=\"auto\"".into(),
            ],
        };
        env.set("LARP_CONTROLS", "mnk");
        env.set("LARP_HDR", "1");
        let text = env.render();
        assert!(text.contains("# hola"));
        assert!(text.contains("OTRA=1"));
        assert!(text.contains("LARP_CONTROLS=\"mnk\""));
        assert!(text.contains("LARP_HDR=\"1\""));
    }

    #[test]
    fn roundtrips_quotes_and_dollars() {
        let mut env = EnvFile::default();
        env.set("LARP_GAME_EXE", "/tmp/a $b \"c\"");
        assert_eq!(env.get("LARP_GAME_EXE").as_deref(), Some("/tmp/a $b \"c\""));
    }
}
