//! `options.ini` del paquete: se conservan los comentarios y sólo se
//! reemplazan `frame_rate` y `stream_budget`.

use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct OptionsIni {
    lines: Vec<String>,
}

impl OptionsIni {
    pub fn load(path: &Path) -> Self {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        Self {
            lines: text.lines().map(|l| l.to_string()).collect(),
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        for line in &self.lines {
            if let Some((k, v)) = split(line) {
                if k == key {
                    return Some(v.to_string());
                }
            }
        }
        None
    }

    pub fn set(&mut self, key: &str, value: &str) {
        let rendered = format!("{key} = {value}");
        for line in &mut self.lines {
            if let Some((k, _)) = split(line) {
                if k == key {
                    *line = rendered;
                    return;
                }
            }
        }
        if !self.lines.iter().any(|l| l.trim().is_empty()) {
            self.lines.push(String::new());
        }
        self.lines.push(rendered);
    }

    pub fn remove(&mut self, key: &str) {
        self.lines.retain(|line| match split(line) {
            Some((k, _)) => k != key,
            None => true,
        });
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let mut text = String::new();
        for line in &self.lines {
            text.push_str(line);
            text.push('\n');
        }
        std::fs::write(path, text)
    }
}

fn split(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start();
    if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
        return None;
    }
    let (key, value) = trimmed.split_once('=')?;
    Some((key.trim(), value.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_value_and_keeps_comments() {
        let mut ini = OptionsIni {
            lines: vec![
                "; comentario".into(),
                "frame_rate = 60".into(),
                "stream_budget = default".into(),
            ],
        };
        ini.set("stream_budget", "2500");
        let text = ini.lines.iter().cloned().collect::<Vec<_>>().join("\n");
        assert!(text.contains("; comentario"));
        assert!(text.contains("frame_rate = 60"));
        assert!(text.contains("stream_budget = 2500"));
    }
}
