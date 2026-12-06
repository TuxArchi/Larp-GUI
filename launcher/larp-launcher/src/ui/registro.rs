//! Registro: lo que ha hecho el lanzador y el log del título.

use std::path::PathBuf;

use eframe::egui::{self, RichText};

use larp_launcher_core::i18n;
use larp_launcher_core::settings::log_path;

use crate::{theme, widgets};

use super::App;

impl App {
    pub(crate) fn reload_log(&mut self) {
        let path = self.current_log_path();
        let text = std::fs::read(&path)
            .ok()
            .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
            .unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        let start = lines.len().saturating_sub(5000);
        self.log_text = lines[start..].join("\n");
        self.log_view_key = None;
    }

    fn current_log_path(&self) -> PathBuf {
        if self.log_tab == 0 {
            log_path()
        } else {
            self.dirs.play_log.clone()
        }
    }

    pub(crate) fn screen_registro(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            i18n::tr("Registro"),
            if self.log_tab == 0 {
                i18n::tr("Lo que ha hecho el lanzador. Útil para informar de un fallo.")
            } else {
                i18n::tr("Salida de larp.exe (play.log).")
            },
        );

        let mut reload = false;
        let mut copy = false;
        ui.horizontal_wrapped(|ui| {
            if widgets::tab(
                ui,
                self.log_tab == 0,
                theme::ICON_LOGS,
                i18n::tr("Lanzador"),
                false,
            )
            .clicked()
            {
                self.log_tab = 0;
                reload = true;
            }
            if widgets::tab(
                ui,
                self.log_tab == 1,
                theme::ICON_PLAY,
                i18n::tr("Título"),
                false,
            )
            .clicked()
            {
                self.log_tab = 1;
                reload = true;
            }
            ui.add_space(8.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.log_filter)
                    .hint_text(i18n::tr("Buscar…"))
                    .desired_width(190.0),
            );
            if widgets::switch(ui, &mut self.log_errors, i18n::tr("Solo errores")).changed() {
                self.log_view_key = None;
            }
        });
        ui.horizontal(|ui| {
            if widgets::secondary(
                ui,
                &format!("{}  {}", theme::ICON_COPY, i18n::tr("Copiar registro")),
            )
            .clicked()
            {
                copy = true;
            }
            if widgets::secondary(ui, i18n::tr("Abrir carpeta")).clicked() {
                let path = self.current_log_path();
                let parent = path.parent().map(|p| p.to_path_buf()).unwrap_or(path);
                if let Err(err) = larp_launcher_core::runner::open_path(&parent) {
                    self.say(format!("no pude abrir: {err}"), true);
                }
            }
            if widgets::secondary(ui, i18n::tr("Actualizar")).clicked() {
                reload = true;
            }
        });
        if reload {
            self.reload_log();
        }

        let path = self.current_log_path();
        if !path.is_file() {
            ui.add_space(12.0);
            widgets::notice(
                ui,
                widgets::Kind::Info,
                &format!(
                    "todavía no hay {} ({})",
                    super::pretty_path(&path),
                    i18n::tr("(vacío)")
                ),
            );
            return;
        }

        let filter = self.log_filter.to_lowercase();
        let only_errors = self.log_errors;
        let key = (filter.clone(), only_errors, self.log_tab);
        if self.log_view_key.as_ref() != Some(&key) {
            let mut out = Vec::new();
            for line in self.log_text.lines() {
                let lower = line.to_lowercase();
                if only_errors
                    && !(lower.contains("error")
                        || lower.contains("failed")
                        || lower.contains("fail")
                        || lower.contains("crash")
                        || lower.contains("panic")
                        || lower.contains("no pude"))
                {
                    continue;
                }
                if !filter.is_empty() && !lower.contains(&filter) {
                    continue;
                }
                out.push(line.to_string());
            }
            self.log_view = out;
            self.log_view_key = Some(key);
        }

        if copy {
            ui.ctx().copy_text(self.log_view.join("\n"));
        }

        let height = ui.available_height();
        widgets::sheet_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.set_min_height(height);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(super::pretty_path(&path))
                        .monospace()
                        .size(theme::NOTE)
                        .color(theme::FAINT),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} {}", self.log_view.len(), i18n::tr("líneas")))
                            .size(theme::NOTE)
                            .color(theme::FAINT),
                    );
                });
            });
            widgets::hairline(ui);
            if self.log_view.is_empty() {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(i18n::tr("(vacío)"))
                        .size(theme::NOTE + 0.5)
                        .color(theme::FAINT),
                );
            } else {
                widgets::mono_log(
                    ui,
                    egui::ScrollArea::both()
                        .id_salt(("registro", self.log_tab))
                        .stick_to_bottom(true)
                        .auto_shrink([false, false]),
                    &self.log_view,
                    |line| {
                        let l = line.to_lowercase();
                        if l.contains("error") || l.contains("failed") || l.contains("no pude") {
                            theme::FAIL
                        } else if l.contains("warning") || l.contains("aviso") {
                            theme::WARN
                        } else {
                            theme::DIM
                        }
                    },
                );
            }
        });
    }
}
