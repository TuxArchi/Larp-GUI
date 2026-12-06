//! Mantenimiento: reparar, preparar Proton, caché, DLSS, partidas y log.

use eframe::egui::{self, RichText};

use larp_launcher_core::detect;
use larp_launcher_core::i18n;
use larp_launcher_core::runner;

use crate::{theme, widgets};

use super::{App, Screen};

impl App {
    pub(crate) fn screen_mantenimiento(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            i18n::tr("Mantenimiento"),
            i18n::tr("Reparar la instalación, preparar Proton o limpiar la caché"),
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
        } else {
            i18n::tr("Instalar / reparar")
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
                "Descarga otra vez el paquete FULL y lo extrae sobre la instalación actual. Conserva partidas y caché.",
            )
            .to_string()
                + &format!(" {}", i18n::tr_args("Se instalará {}", &[&self.selected_install_label()]))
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
                &(i18n::tr(
                    "Descarga otra vez el paquete FULL y lo extrae sobre la instalación actual. Conserva partidas y caché.",
                )
                .to_string()
                    + &format!(
                        " {}",
                        i18n::tr_args("Se instalará {}", &[&self.selected_install_label()])
                    )),
                |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        if widgets::secondary(ui, i18n::tr("Instalar / reparar")).clicked() {
                            self.install_full();
                        }
                    });
                },
            );
        }

        if !self.tools.all_deps() {
            widgets::hairline(ui);
            let missing = self.tools.missing_deps().join(", ");
            widgets::action_row(
                ui,
                i18n::tr("Dependencias"),
                &format!(
                    "Faltan: {missing}. {}",
                    if self.distro.arch {
                        i18n::tr("Se instalarán con pkexec (pedirá tu contraseña).")
                    } else {
                        i18n::tr(
                            "Instala estas dependencias con tu gestor de paquetes y vuelve a intentarlo.",
                        )
                    }
                ),
                |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        if widgets::secondary(ui, i18n::tr("Instalar dependencias")).clicked() {
                            self.install_deps();
                        }
                    });
                },
            );
        }

        widgets::hairline(ui);
        widgets::action_row(
            ui,
            i18n::tr("Preparar Proton"),
            &format!(
                "{}\n{}",
                i18n::tr(
                    "Crea el prefijo, instala el d3dcompiler nativo y enlaza las DLL de DLSS. Tarda unos minutos la primera vez.",
                ),
                if self.prepared {
                    if self.d3dcompiler {
                        i18n::tr("Prefijo preparado · d3dcompiler nativo").to_string()
                    } else {
                        i18n::tr("Prefijo preparado · d3dcompiler de Wine (sin ray tracing)").to_string()
                    }
                } else {
                    i18n::tr("Prefijo sin preparar").to_string()
                }
            ),
            |ui| {
                ui.add_enabled_ui(!busy && installed, |ui| {
                    if widgets::secondary(ui, i18n::tr("Preparar")).clicked() {
                        self.start_setup();
                    }
                });
            },
        );

        widgets::hairline(ui);
        widgets::action_row(
            ui,
            i18n::tr("Comprobar estado"),
            i18n::tr("Ejecuta setup.sh --check y muestra qué falta sin modificar nada."),
            |ui| {
                ui.add_enabled_ui(!busy && installed, |ui| {
                    if widgets::secondary(ui, i18n::tr("Comprobar")).clicked() {
                        self.start_check();
                    }
                });
            },
        );

        if self.gpu.vendor == detect::GpuVendor::Nvidia {
            widgets::hairline(ui);
            let active = self.dirs.dlss.join("nvngx_dlss.dll").exists();
            widgets::action_row(
                ui,
                i18n::tr("Activar DLSS del paquete"),
                if active {
                    i18n::tr("DLSS activo en la carpeta de datos.")
                } else {
                    i18n::tr(
                        "Copia nvngx_dlss.dll del paquete a la carpeta de DLSS para que run.sh lo detecte.",
                    )
                },
                |ui| {
                    if active {
                        widgets::chip(ui, widgets::Kind::Ok, i18n::tr("Activado"));
                    } else {
                        ui.add_enabled_ui(!busy && installed, |ui| {
                            if widgets::secondary(ui, i18n::tr("Activar")).clicked() {
                                self.activate_dlss();
                            }
                        });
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
            i18n::tr(
                "Borra los pipelines y shaders compilados. No toca las partidas. La próxima partida tardará más.",
            ),
            |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    let label = if clear_confirm {
                        i18n::tr("Pulsa otra vez para confirmar")
                    } else {
                        i18n::tr("Limpiar caché")
                    };
                    if widgets::secondary(ui, label).clicked() {
                        self.clear_cache();
                    }
                });
            },
        );

        widgets::hairline(ui);
        widgets::action_row(
            ui,
            i18n::tr("Editar controles"),
            i18n::tr("Crea controls.ini a partir del ejemplo y lo abre en tu editor."),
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
                i18n::tr("Guarda un ZIP con saves y storage. No se sube a ninguna parte.",),
                super::pretty_path(&self.dirs.saves)
            ),
            |ui| {
                ui.horizontal(|ui| {
                    if widgets::secondary(ui, i18n::tr("Abrir carpeta")).clicked() {
                        if let Err(err) = runner::open_path(&self.dirs.saves) {
                            self.say(format!("no pude abrir: {err}"), true);
                        }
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
            i18n::tr("Abrir carpeta"),
            i18n::tr("instalación, datos, configuración y registro"),
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    if widgets::secondary(ui, i18n::tr("Abrir instalación")).clicked() {
                        if let Err(err) = runner::open_path(&self.install_dir) {
                            self.say(format!("no pude abrir: {err}"), true);
                        }
                    }
                    if widgets::secondary(ui, i18n::tr("Abrir datos")).clicked() {
                        if let Err(err) = runner::open_path(&self.dirs.home) {
                            self.say(format!("no pude abrir: {err}"), true);
                        }
                    }
                    if widgets::secondary(ui, i18n::tr("Abrir linux.env")).clicked() {
                        self.open_env();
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
            i18n::tr("Reinstalar desde cero"),
            i18n::tr("Borra la carpeta de instalación y vuelve a descargar el paquete FULL."),
            |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    let label = if reinstall_confirm {
                        i18n::tr("Pulsa otra vez para confirmar")
                    } else {
                        i18n::tr("Reinstalar")
                    };
                    if widgets::danger(ui, label).clicked() {
                        self.reinstall();
                    }
                });
            },
        );

        ui.add_space(12.0);
        if !self.setup.rows.is_empty() {
            ui.label(theme::mid("setup.sh --check", theme::NOTE).color(theme::FAINT));
            for (key, value) in &self.setup.rows {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{key}:"))
                            .monospace()
                            .size(theme::MONO)
                            .color(theme::DIM),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(value)
                                .monospace()
                                .size(theme::MONO)
                                .color(theme::TEXT),
                        )
                        .truncate(),
                    );
                });
            }
        }

        ui.add_space(8.0);
        ui.label(
            RichText::new(format!(
                "{} · {}",
                super::pretty_path(&self.install_dir),
                self.version
                    .as_deref()
                    .map(|v| format!("v{v}"))
                    .unwrap_or_else(|| i18n::tr("sin instalar").into())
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
                    if widgets::text_link(
                        ui,
                        &format!("{}  {}", theme::ICON_COPY, i18n::tr("Copiar registro")),
                    )
                    .clicked()
                    {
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
