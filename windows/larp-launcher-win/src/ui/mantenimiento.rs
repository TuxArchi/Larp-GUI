//! Mantenimiento: reparar, actualizar, perfil NVIDIA, caché, partidas y log.

use eframe::egui::{self, RichText};

use larp_launcher_win_core::detect;
use larp_launcher_win_core::i18n;

use crate::{theme, widgets};

use super::{App, Screen};

impl App {
    pub(crate) fn screen_mantenimiento(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            i18n::tr("Mantenimiento"),
            "Reparar la instalación, actualizar o limpiar la caché",
        );

        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            let left = (ui.available_width() * 0.5).clamp(360.0, 540.0);
            ui.allocate_ui_with_layout(
                egui::vec2(left, height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    widgets::sheet_frame().show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(ui.available_height());
                        egui::ScrollArea::vertical()
                            .id_salt("mantenimiento_acciones")
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.actions(ui));
                    });
                },
            );
            ui.add_space(14.0);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| self.log_panel(ui),
            );
        });
    }

    fn actions(&mut self, ui: &mut egui::Ui) {
        let busy = self.busy();
        let installed = self.installed;
        let update = self.update_available();

        let main_title = if update {
            i18n::tr("Actualizar larp")
        } else if !installed || self.channel_mismatch() {
            i18n::tr("Instalar / reparar")
        } else {
            i18n::tr("Reparar instalación")
        };
        let main_note = if update {
            format!(
                "v{} → v{}",
                self.version.clone().unwrap_or_default(),
                self.release
                    .as_ref()
                    .map(|r| r.version.clone())
                    .unwrap_or_default()
            )
        } else {
            i18n::tr(
                "Descarga el paquete FULL del canal elegido y lo copia encima. Conserva data, cache, mods y controls.ini.",
            )
            .to_string()
        };
        widgets::action_row(ui, main_title, &main_note, |ui| {
            ui.add_enabled_ui(!busy, |ui| {
                if update {
                    if widgets::primary(ui, i18n::tr("Actualizar")).clicked() {
                        self.update_now();
                    }
                } else if widgets::primary(ui, i18n::tr("Instalar / reparar")).clicked() {
                    self.install_full();
                }
            });
        });

        if update {
            widgets::hairline(ui);
            widgets::action_row(
                ui,
                i18n::tr("Instalar / reparar"),
                "vuelve a bajar el paquete FULL del canal y versión elegidos",
                |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        if widgets::secondary(ui, i18n::tr("Instalar / reparar")).clicked() {
                            self.install_full();
                        }
                    });
                },
            );
        }

        if !self.is_fork() && self.gpu.vendor == detect::GpuVendor::Nvidia {
            widgets::hairline(ui);
            let status = self
                .nv_status
                .as_deref()
                .map(|s| s.lines().next().unwrap_or(s).to_string())
                .unwrap_or_else(|| {
                    if self.installed {
                        "no se pudo leer".into()
                    } else {
                        "instala larp primero".into()
                    }
                });
            widgets::action_row(
                ui,
                i18n::tr("Perfil de shaders NVIDIA"),
                &format!("{status}\nEvita el fallo 0x887A0005 en NVIDIA. Requiere UAC."),
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.add_enabled_ui(!busy && installed, |ui| {
                            if widgets::secondary(ui, "1024 MB").clicked() {
                                self.settings.nv_heap = "1024".into();
                                self.nv_apply(1024);
                            }
                            if widgets::secondary(ui, "2048 MB").clicked() {
                                self.settings.nv_heap = "2048".into();
                                self.nv_apply(2048);
                            }
                            if widgets::secondary(ui, i18n::tr("Comprobar")).clicked() {
                                self.nv_check();
                            }
                            if widgets::secondary(ui, "Quitar").clicked() {
                                self.settings.nv_heap.clear();
                                self.nv_remove();
                            }
                        });
                    });
                },
            );
            widgets::action_row(
                ui,
                i18n::tr("Abrir configuración de gráficos"),
                "si el título usa la iGPU, elige Alto rendimiento para larp.exe",
                |ui| {
                    if widgets::secondary(ui, "Abrir").clicked() {
                        if let Err(err) = detect::open_graphics_settings() {
                            self.say(format!("no pude abrir la configuración: {err}"), true);
                        }
                    }
                },
            );
        }

        widgets::hairline(ui);
        let clear_confirm = self
            .confirm_clear
            .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(5));
        widgets::action_row(
            ui,
            i18n::tr("Limpiar caché de shaders"),
            "borra cache\\; no toca data\\ (partidas). La próxima partida tarda más.",
            |ui| {
                ui.add_enabled_ui(!busy && installed, |ui| {
                    let label = if clear_confirm {
                        i18n::tr("Pulsa otra vez para confirmar")
                    } else {
                        i18n::tr("Limpiar caché")
                    };
                    if widgets::secondary(ui, label).clicked() {
                        if clear_confirm {
                            self.confirm_clear = None;
                            self.clear_cache();
                        } else {
                            self.confirm_clear = Some(std::time::Instant::now());
                        }
                    }
                });
            },
        );

        widgets::hairline(ui);
        widgets::action_row(
            ui,
            i18n::tr("Editar controles"),
            "crea controls.ini desde controls.example.ini y lo abre con Notepad",
            |ui| {
                ui.add_enabled_ui(installed, |ui| {
                    if widgets::secondary(ui, i18n::tr("Editar")).clicked() {
                        self.edit_controls();
                    }
                });
            },
        );

        widgets::hairline(ui);
        widgets::action_row(
            ui,
            &format!("{}  {}", theme::ICON_SAVES, i18n::tr("Partidas")),
            &format!(
                "{}\n{}",
                i18n::tr("Guarda un ZIP con saves y storage. No se sube a ninguna parte."),
                super::pretty_path(
                    &detect::saves_dir(&detect::larp_paths(&self.install_dir))
                        .unwrap_or_else(|| self.install_dir.join("data")),
                )
            ),
            |ui| {
                ui.horizontal(|ui| {
                    if widgets::secondary(ui, i18n::tr("Abrir carpeta")).clicked() {
                        let saves = detect::saves_dir(&detect::larp_paths(&self.install_dir))
                            .unwrap_or_else(|| self.install_dir.join("data"));
                        self.open_path(&saves);
                    }
                    if widgets::secondary(ui, i18n::tr("Exportar")).clicked() {
                        self.export_saves();
                    }
                });
            },
        );

        widgets::hairline(ui);
        widgets::action_row(
            ui,
            "Carpetas",
            "instalación, datos, logs y script de lanzamiento",
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    if widgets::secondary(ui, i18n::tr("Abrir instalación")).clicked() {
                        self.open_path(&self.install_dir.clone());
                    }
                    if widgets::secondary(ui, i18n::tr("Abrir datos")).clicked() {
                        self.open_path(&self.install_dir.join("data"));
                    }
                    if widgets::secondary(ui, "Abrir logs").clicked() {
                        self.open_path(&self.install_dir.join("logs"));
                    }
                    if widgets::secondary(ui, i18n::tr("Abrir registro")).clicked() {
                        self.go(Screen::Registro);
                    }
                });
            },
        );

        widgets::hairline(ui);
        let reinstall_confirm = self
            .confirm_reinstall
            .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(5));
        widgets::action_row(
            ui,
            "Reinstalar paquete",
            "borra bin\\ y vuelve a extraer el FULL; conserva data\\, cache\\, mods y controls.ini",
            |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    let label = if reinstall_confirm {
                        i18n::tr("Pulsa otra vez para confirmar")
                    } else {
                        "Reinstalar"
                    };
                    if widgets::danger(ui, label).clicked() {
                        if reinstall_confirm {
                            self.confirm_reinstall = None;
                            self.install_full();
                        } else {
                            self.confirm_reinstall = Some(std::time::Instant::now());
                        }
                    }
                });
            },
        );

        ui.add_space(10.0);
        ui.label(
            RichText::new(format!(
                "{} · {} · {} {}",
                super::pretty_path(&self.install_dir),
                self.version
                    .as_deref()
                    .map(|v| format!("v{v}"))
                    .unwrap_or_else(|| i18n::tr("sin instalar").into()),
                i18n::tr("perfil"),
                if self.is_fork() {
                    "larp-amd"
                } else {
                    self.installed_channel.unwrap_or("oficial")
                }
            ))
            .monospace()
            .size(theme::NOTE)
            .color(theme::FAINT),
        );
    }

    fn log_panel(&mut self, ui: &mut egui::Ui) {
        let height = ui.available_height();
        widgets::sheet_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.set_min_height(height);
            ui.horizontal(|ui| {
                ui.label(
                    theme::mid(
                        self.job
                            .as_ref()
                            .map(|j| j.title.clone())
                            .unwrap_or_else(|| i18n::tr("Registro del trabajo").into()),
                        theme::BODY,
                    )
                    .color(theme::TEXT),
                );
                if let Some(job) = &self.job {
                    if job.is_running() {
                        ui.add(egui::Spinner::new().size(13.0).color(theme::ACCENT_HOVER));
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::text_link(ui, i18n::tr("Abrir registro")).clicked() {
                        self.go(Screen::Registro);
                    }
                    if widgets::text_link(ui, i18n::tr("Copiar registro")).clicked() {
                        let text = self
                            .job
                            .as_ref()
                            .map(|j| j.tail(2000).join("\n"))
                            .unwrap_or_default();
                        ui.ctx().copy_text(text);
                    }
                });
            });
            widgets::hairline(ui);
            let lines = self.job.as_ref().map(|j| j.tail(2000)).unwrap_or_default();
            if lines.is_empty() {
                ui.add_space(12.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(i18n::tr("Sin trabajo reciente en esta sesión."))
                            .size(theme::NOTE + 0.5)
                            .color(theme::FAINT),
                    )
                    .wrap(),
                );
            } else {
                widgets::mono_log(
                    ui,
                    egui::ScrollArea::both()
                        .id_salt("mantenimiento_log")
                        .stick_to_bottom(true)
                        .auto_shrink([false, false]),
                    &lines,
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
