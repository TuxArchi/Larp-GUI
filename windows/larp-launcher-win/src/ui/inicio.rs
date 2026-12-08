//! Inicio: estado, botón principal y resumen del equipo.

use eframe::egui::{self, RichText};

use larp_launcher_win_core::i18n;
use larp_launcher_win_core::release::Channel;

use crate::{theme, widgets};

use super::{App, JobKind, Screen};

enum Act {
    ChooseGame,
    Install,
    Play,
    Update,
    Go(Screen),
    Open(std::path::PathBuf),
    Cancel,
}

impl App {
    pub(crate) fn screen_inicio(&mut self, ui: &mut egui::Ui) {
        let mut act = None;
        ui.add_space(18.0);

        if self.busy() {
            self.working_card(ui, &mut act);
        } else if self.last_failed
            && self
                .job
                .as_ref()
                .is_some_and(|j| j.finished_ok() == Some(false))
        {
            self.failure_card(ui, &mut act);
        } else {
            self.hero_card(ui, &mut act);
        }

        if self.gpu.vendor == larp_launcher_win_core::detect::GpuVendor::Unknown {
            ui.add_space(6.0);
            widgets::notice(
                ui,
                widgets::Kind::Warn,
                i18n::tr("No pude detectar la GPU; elige el canal NVIDIA o AMD en Ajustes."),
            );
        }
        if !self.is_fork() {
            for note in larp_launcher_win_core::install::gpu_caveats(&self.gpu, self.channel()) {
                ui.add_space(6.0);
                widgets::notice(ui, widgets::Kind::Warn, &note);
            }
        } else {
            ui.add_space(6.0);
            widgets::notice(
                ui,
                widgets::Kind::Info,
                "Perfil larp-amd: paquete completo del fork de la comunidad, con correcciones para AMD Radeon. No se mezcla con la instalación oficial.",
            );
        }
        if self.channel_mismatch() {
            ui.add_space(6.0);
            widgets::notice(
                ui,
                widgets::Kind::Warn,
                &format!(
                    "La instalación es del canal {}; el canal elegido es {}. Usa Instalar/reparar para cambiarlo.",
                    self.installed_channel.unwrap_or("desconocido"),
                    self.channel().label()
                ),
            );
        }
        if self.gpu.vendor == larp_launcher_win_core::detect::GpuVendor::Nvidia
            && self.installed
            && self.nv_status.is_none()
        {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                widgets::notice(
                    ui,
                    widgets::Kind::Warn,
                    "No se pudo leer el perfil de shaders NVIDIA. Aplícalo en Mantenimiento si el título falla con 0x887A0005.",
                );
                if widgets::text_link(ui, i18n::tr("Perfil de shaders NVIDIA")).clicked() {
                    act = Some(Act::Go(Screen::Mantenimiento));
                }
            });
        }
        if let Some(installed) = &self.version {
            let chosen = self.settings.install_version.trim();
            if !chosen.is_empty() && !chosen.eq_ignore_ascii_case(installed) {
                ui.add_space(6.0);
                widgets::notice(
                    ui,
                    widgets::Kind::Info,
                    &i18n::tr_args(
                        "La versión instalada es v{}; la elegida para instalar es v{}.",
                        &[installed, &chosen.trim_start_matches('v').to_string()],
                    ),
                );
            }
        }

        widgets::section(ui, i18n::tr("Tu equipo"), |ui| {
            self.stats(ui);
            ui.add_space(10.0);
            widgets::hairline(ui);
            self.status_rows(ui, &mut act);
            ui.add_space(6.0);
            self.details(ui, &mut act);
        });

        match act {
            Some(Act::ChooseGame) => self.choose_game(),
            Some(Act::Install) => self.install_full(),
            Some(Act::Play) => self.play(),
            Some(Act::Update) => self.update_now(),
            Some(Act::Go(screen)) => self.go(screen),
            Some(Act::Open(path)) => self.open_path(&path),
            Some(Act::Cancel) => {
                if let Some(job) = &self.job {
                    job.cancel();
                }
            }
            None => {}
        }
    }

    fn hero_card(&mut self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        let mood = self.mood();
        let (title, sub) = self.hero_text();
        widgets::glass_with(ui, theme::GLASS, theme::STROKE, 32, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                widgets::status_badge(ui, 96.0, mood);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    ui.add(
                        egui::Label::new(theme::strong(title, theme::DISPLAY).color(theme::TEXT))
                            .wrap(),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(sub).size(theme::BODY).color(theme::DIM))
                            .wrap(),
                    );
                });
            });
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                if self.game.is_none() {
                    if widgets::primary_big(
                        ui,
                        &format!(
                            "{}   {}",
                            theme::ICON_FOLDER,
                            i18n::tr("Elegir ejecutable del título")
                        ),
                    )
                    .clicked()
                    {
                        *act = Some(Act::ChooseGame);
                    }
                } else if !self.installed || self.channel_mismatch() {
                    if widgets::primary_big(
                        ui,
                        &format!("{}   {}", theme::ICON_DOWNLOAD, i18n::tr("Instalar")),
                    )
                    .clicked()
                    {
                        *act = Some(Act::Install);
                    }
                    ui.vertical(|ui| {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(self.selected_install_label())
                                .size(theme::NOTE)
                                .color(theme::FAINT),
                        );
                        if widgets::text_link(ui, i18n::tr("Cambiar versión")).clicked() {
                            *act = Some(Act::Go(Screen::Ajustes));
                        }
                    });
                } else {
                    if widgets::primary_big(
                        ui,
                        &format!("{}   {}", theme::ICON_PLAY, i18n::tr("Jugar")),
                    )
                    .clicked()
                    {
                        *act = Some(Act::Play);
                    }
                    ui.vertical(|ui| {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(self.image_summary())
                                .size(theme::NOTE)
                                .color(theme::FAINT),
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if widgets::text_link(ui, i18n::tr("Ajustes de imagen")).clicked() {
                                *act = Some(Act::Go(Screen::Ajustes));
                            }
                            ui.label(RichText::new("·").color(theme::FAINT));
                            if widgets::text_link(ui, i18n::tr("Abrir datos")).clicked() {
                                *act = Some(Act::Open(self.install_dir.join("data")));
                            }
                        });
                    });
                }
            });
            ui.add_space(16.0);
            widgets::hairline(ui);
            ui.add_space(10.0);
            self.mod_menu_row(ui, act);
        });
    }

    /// Fila del menú de mods: activar/desactivar y estado de la instalación.
    fn mod_menu_row(&mut self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        let installed = self.mod_menu_installed();
        ui.horizontal(|ui| {
            if widgets::switch(
                ui,
                &mut self.settings.mod_menu,
                i18n::tr("Menú de mods (Z-ROX)"),
            )
            .changed()
            {
                self.schedule_save();
            }
            ui.add_space(8.0);
            let (text, color) = if !installed {
                (
                    i18n::tr("no instalado — instálalo en Ajustes").to_string(),
                    theme::FAINT,
                )
            } else if self.settings.mod_menu {
                let key = self.settings.mod_menu_key.trim().to_string();
                if key.is_empty() || key.eq_ignore_ascii_case("none") {
                    (
                        i18n::tr("activado — se abre con RB + D-pad izquierda").to_string(),
                        theme::DIM,
                    )
                } else {
                    (
                        i18n::tr_args(
                            "activado — se abre con {} o RB + D-pad izquierda",
                            &[&key],
                        ),
                        theme::DIM,
                    )
                }
            } else {
                (i18n::tr("desactivado").to_string(), theme::FAINT)
            };
            ui.label(RichText::new(text).size(theme::NOTE).color(color));
            if !installed {
                ui.add_space(6.0);
                if widgets::text_link(ui, i18n::tr("Instalar…")).clicked() {
                    *act = Some(Act::Go(Screen::Ajustes));
                }
            } else if widgets::text_link(ui, i18n::tr("Ajustes")).clicked() {
                *act = Some(Act::Go(Screen::Ajustes));
            }
        });
    }

    fn working_card(&mut self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        let title = self
            .job
            .as_ref()
            .map(|j| j.title.clone())
            .unwrap_or_default();
        let progress = self.job.as_ref().and_then(|j| j.progress());
        let stage = self.job.as_ref().map(|j| j.stage()).unwrap_or_default();
        let heading = match self.job_kind {
            JobKind::Install => i18n::tr("Instalando larp"),
            JobKind::Update => i18n::tr("Actualizando larp"),
            JobKind::Play => i18n::tr("Jugando"),
            _ => i18n::tr("Trabajando…"),
        };
        widgets::glass_with(ui, theme::GLASS, theme::STROKE, 32, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                widgets::status_badge(ui, 96.0, self.mood());
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    ui.label(theme::strong(heading, 26.0).color(theme::TEXT));
                    let line = if stage.is_empty() {
                        title.clone()
                    } else {
                        stage_label(&stage)
                    };
                    ui.add(
                        egui::Label::new(RichText::new(line).size(theme::BODY).color(theme::DIM))
                            .wrap(),
                    );
                });
            });
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                if let Some(p) = progress {
                    ui.label(
                        theme::strong(format!("{:.0} %", p * 100.0), 34.0).color(theme::TEXT),
                    );
                } else {
                    ui.add(egui::Spinner::new().size(24.0).color(theme::ACCENT_HOVER));
                }
                ui.add(
                    egui::Label::new(
                        RichText::new(i18n::tr(
                            "Puedes seguir usando el equipo; deja el lanzador abierto hasta que termine.",
                        ))
                        .size(theme::NOTE)
                        .color(theme::DIM),
                    )
                    .wrap(),
                );
            });
            ui.add_space(6.0);
            if let Some(p) = progress {
                widgets::progress_bar(ui, p, theme::ACCENT);
            }
            ui.add_space(8.0);
            if widgets::secondary(
                ui,
                &format!("{}  {}", theme::ICON_STOP, i18n::tr("Cancelar")),
            )
            .clicked()
            {
                *act = Some(Act::Cancel);
            }
        });
        ui.add_space(12.0);
        self.tech_details(ui);
    }

    fn failure_card(&mut self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        let title = self
            .job
            .as_ref()
            .map(|j| j.title.clone())
            .unwrap_or_default();
        let cause = self.job.as_ref().and_then(|job| {
            job.tail(250).into_iter().rev().find(|line| {
                let l = line.to_lowercase();
                l.contains("error")
                    || l.contains("fall")
                    || l.contains("failed")
                    || l.contains("no pude")
            })
        });
        widgets::glass_with(
            ui,
            theme::FAIL.gamma_multiply(0.09),
            theme::FAIL.gamma_multiply(0.5),
            30,
            |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 24.0;
                    widgets::status_badge(ui, 96.0, widgets::Mood::Error);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        ui.label(
                            theme::strong(i18n::tr("La instalación se detuvo"), 26.0)
                                .color(theme::TEXT),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(i18n::tr_args(
                                    "«{}» terminó con errores. Suele bastar con reintentar; si vuelve a fallar, el registro dice por qué.",
                                    &[&title],
                                ))
                                .size(theme::BODY)
                                .color(theme::DIM),
                            )
                            .wrap(),
                        );
                    });
                });
                if let Some(cause) = cause {
                    ui.add_space(10.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(cause.trim())
                                .monospace()
                                .size(theme::MONO)
                                .color(theme::FAIL),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    if widgets::primary_big(
                        ui,
                        &format!("{}   {}", theme::ICON_REFRESH, i18n::tr("Reintentar")),
                    )
                    .clicked()
                    {
                        *act = Some(match self.job_kind {
                            JobKind::Update => Act::Update,
                            JobKind::Play => Act::Play,
                            _ => Act::Install,
                        });
                    }
                    if widgets::text_link(ui, i18n::tr("Abrir Mantenimiento")).clicked() {
                        *act = Some(Act::Go(Screen::Mantenimiento));
                    }
                });
            },
        );
        ui.add_space(12.0);
        self.tech_details(ui);
    }

    fn tech_details(&mut self, ui: &mut egui::Ui) {
        let Some(job) = &self.job else {
            return;
        };
        let lines = job.tail(500);
        let mut toggle = false;
        widgets::glass_with(ui, theme::GLASS, theme::STROKE, 10, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                let header = ui.add(
                    egui::Label::new(
                        theme::mid(i18n::tr("Detalles técnicos"), theme::BODY).color(theme::DIM),
                    )
                    .sense(egui::Sense::click()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let arrow = ui.add(
                        egui::Label::new(theme::icon(theme::ICON_DOWN, 18.0).color(theme::DIM))
                            .sense(egui::Sense::click()),
                    );
                    if widgets::text_link(ui, i18n::tr("Copiar registro")).clicked() {
                        ui.ctx().copy_text(lines.join("\n"));
                    }
                    if header.clicked() || arrow.clicked() {
                        toggle = true;
                    }
                });
            });
            if self.details_open {
                ui.add_space(6.0);
                widgets::mono_log(
                    ui,
                    egui::ScrollArea::both()
                        .id_salt("detalles_tecnicos")
                        .max_height(220.0)
                        .stick_to_bottom(true)
                        .auto_shrink([false, true]),
                    &lines,
                    |_| theme::DIM,
                );
            }
        });
        if toggle {
            self.details_open = !self.details_open;
        }
    }

    fn hero_text(&self) -> (String, String) {
        if self.game.is_none() {
            return (
                i18n::tr("Elige la ejecutable del título").into(),
                i18n::tr("Selecciona el ejecutable del título. Solo se lee para lanzarlo.").into(),
            );
        }
        if !self.installed || self.channel_mismatch() {
            let size = self
                .release
                .as_ref()
                .map(|r| r.size_label())
                .unwrap_or_else(|| "≈ 130 MB".into());
            return (
                i18n::tr("Instalar larp").into(),
                format!(
                    "{} ({size}).\n{} · {}",
                    if self.is_fork() {
                        i18n::tr(
                            "Descarga el paquete completo de larp-amd, lo coloca en su carpeta y prepara la configuración.",
                        )
                    } else {
                        i18n::tr(
                            "Descarga el paquete Windows, lo coloca en su carpeta y prepara la configuración.",
                        )
                    },
                    i18n::tr("Perfil"),
                    if self.is_fork() {
                        "larp-amd".to_string()
                    } else {
                        self.channel().label().to_string()
                    }
                ),
            );
        }
        (
            i18n::tr("Todo listo para jugar").into(),
            i18n::tr(
                "El título tarda un poco en abrir su ventana. La primera partida compila shaders y puede tardar más.",
            )
            .into(),
        )
    }

    fn image_summary(&self) -> String {
        let console = if self.settings.console() == "series-s" {
            i18n::tr("Perfil bajo")
        } else {
            i18n::tr("Perfil alto")
        };
        let upscaler = match self.settings.upscaler.as_str() {
            "auto" => i18n::tr("Automático").to_string(),
            "off" => i18n::tr("Ninguno").into(),
            "dlss" => "DLSS".into(),
            "fsr" => "FSR".into(),
            "dittosr" => "DittoSR".into(),
            other => other.to_string(),
        };
        let mut out = format!("{console} · {upscaler}");
        if self.settings.upscaler != "auto" {
            out.push_str(&format!(" {}", scale_label(&self.settings.upscaler_scale)));
        }
        if self.settings.frame_generation != "off" {
            out.push_str(&format!(" · FG {}", self.settings.frame_generation));
        }
        out.push_str(&format!(
            " · {}",
            display_label(&self.settings.display_mode)
        ));
        out
    }

    fn stats(&self, ui: &mut egui::Ui) {
        let items: Vec<(String, &str, String)> = vec![
            (
                self.gpu.short_name(),
                i18n::tr("GPU"),
                format!(
                    "{}{}",
                    self.gpu.vendor.label(),
                    self.gpu
                        .vram_gb()
                        .map(|gb| format!(" · {gb} GB"))
                        .unwrap_or_default()
                ),
            ),
            (
                self.game
                    .as_ref()
                    .map(|g| g.version.clone().unwrap_or_else(|| "—".into()))
                    .unwrap_or_else(|| i18n::tr("sin elegir").into()),
                i18n::tr("Título"),
                self.game
                    .as_ref()
                    .and_then(|g| g.dir.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
            ),
            (
                self.version
                    .as_ref()
                    .map(|v| format!("v{v}"))
                    .unwrap_or_else(|| i18n::tr("sin instalar").into()),
                i18n::tr("Versión"),
                if self.is_fork() {
                    "larp-amd".to_string()
                } else {
                    self.installed_channel
                        .map(|c| if c == "amd" { "AMD" } else { "NVIDIA" })
                        .unwrap_or("")
                        .to_string()
                },
            ),
            (
                if self.is_fork() {
                    "larp-amd".to_string()
                } else {
                    self.channel().label().to_string()
                },
                i18n::tr("Canal"),
                if self.is_fork() {
                    i18n::tr("fork AMD").into()
                } else if self.channel() == Channel::Amd {
                    i18n::tr("AMD test").into()
                } else {
                    String::new()
                },
            ),
        ];
        widgets::stats_row(ui, &items);
    }

    fn status_rows(&self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        if self.installed && self.settings.notify_updates {
            widgets::info_row(ui, i18n::tr("Actualización"), |ui| {
                if self.update_rx.is_some() {
                    ui.label(
                        RichText::new(i18n::tr("buscando…"))
                            .size(theme::NOTE)
                            .color(theme::FAINT),
                    );
                } else if self.update_available() {
                    if widgets::secondary(ui, i18n::tr("Actualizar")).clicked() {
                        *act = Some(Act::Update);
                    }
                    ui.label(
                        theme::mid(
                            format!(
                                "v{} → v{}",
                                self.version.clone().unwrap_or_default(),
                                self.release
                                    .as_ref()
                                    .map(|r| r.version.clone())
                                    .unwrap_or_default()
                            ),
                            theme::NOTE + 0.5,
                        )
                        .color(theme::WARN),
                    );
                } else if self.release.is_some() {
                    ui.label(
                        RichText::new(i18n::tr("al día"))
                            .size(theme::NOTE)
                            .color(theme::OK),
                    );
                } else {
                    ui.label(
                        RichText::new(if self.update_error.is_some() {
                            i18n::tr("no se pudo comprobar")
                        } else {
                            "—"
                        })
                        .size(theme::NOTE)
                        .color(theme::FAINT),
                    );
                }
            });
        }

        widgets::info_row(ui, i18n::tr("Imagen"), |ui| {
            if widgets::secondary(ui, i18n::tr("Cambiar…")).clicked() {
                *act = Some(Act::Go(Screen::Ajustes));
            }
            ui.label(
                RichText::new(self.image_summary())
                    .size(theme::NOTE + 0.5)
                    .color(theme::TEXT),
            );
        });

        if self.gpu.vendor == larp_launcher_win_core::detect::GpuVendor::Nvidia {
            widgets::info_row(ui, i18n::tr("Perfil de shaders NVIDIA"), |ui| {
                if self.installed {
                    if widgets::secondary(ui, i18n::tr("Ver")).clicked() {
                        *act = Some(Act::Go(Screen::Mantenimiento));
                    }
                }
                let text = self
                    .nv_status
                    .as_deref()
                    .map(|s| s.lines().next().unwrap_or(s).to_string())
                    .unwrap_or_else(|| {
                        if self.installed {
                            "no se pudo leer".into()
                        } else {
                            "—".into()
                        }
                    });
                ui.add(
                    egui::Label::new(RichText::new(text).monospace().size(theme::NOTE).color(
                        if self.nv_status.is_some() {
                            theme::TEXT
                        } else {
                            theme::FAINT
                        },
                    ))
                    .truncate(),
                );
            });
        }

        widgets::info_row(ui, i18n::tr("Datos y partidas"), |ui| {
            if widgets::secondary(ui, i18n::tr("Abrir")).clicked() {
                *act = Some(Act::Open(self.install_dir.join("data")));
            }
            ui.add(
                egui::Label::new(
                    RichText::new(super::pretty_path(&self.install_dir.join("data")))
                        .monospace()
                        .size(theme::NOTE)
                        .color(theme::DIM),
                )
                .truncate(),
            );
        });
    }

    fn details(&mut self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        egui::CollapsingHeader::new(
            theme::mid(i18n::tr("Detalles"), theme::BODY).color(theme::DIM),
        )
        .default_open(false)
        .show(ui, |ui| {
            let rows = [
                (i18n::tr("Carpeta de instalación"), self.install_dir.clone()),
                (
                    i18n::tr("Ejecutable del título"),
                    self.game
                        .as_ref()
                        .map(|g| g.dir.clone())
                        .unwrap_or_default(),
                ),
                (i18n::tr("Caché"), self.install_dir.join("cache")),
                (
                    i18n::tr("Partidas"),
                    larp_launcher_win_core::detect::saves_dir(
                        &larp_launcher_win_core::detect::larp_paths(&self.install_dir),
                    )
                    .unwrap_or_else(|| self.install_dir.join("data")),
                ),
                (
                    i18n::tr("Registro del título"),
                    self.install_dir.join("logs/play.log"),
                ),
            ];
            for (label, path) in rows {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).size(theme::NOTE).color(theme::FAINT));
                    ui.add(
                        egui::Label::new(
                            RichText::new(if path.as_os_str().is_empty() {
                                "—".into()
                            } else {
                                super::pretty_path(&path)
                            })
                            .monospace()
                            .size(theme::NOTE)
                            .color(theme::DIM),
                        )
                        .truncate(),
                    );
                });
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if widgets::secondary(ui, i18n::tr("Abrir instalación")).clicked() {
                    *act = Some(Act::Open(self.install_dir.clone()));
                }
                if self.game.is_some() {
                    if widgets::secondary(ui, i18n::tr("Abrir título")).clicked() {
                        *act = Some(Act::Open(
                            self.game
                                .as_ref()
                                .map(|g| g.dir.clone())
                                .unwrap_or_default(),
                        ));
                    }
                }
                if widgets::secondary(ui, i18n::tr("Editar controles")).clicked() {
                    self.edit_controls();
                }
            });
            if let Some(game) = &self.game {
                ui.add_space(8.0);
                for warn in &game.warnings {
                    widgets::notice(ui, widgets::Kind::Warn, warn);
                }
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!(
                    "larp {} · lanzador {} · {} · {}",
                    self.version
                        .as_deref()
                        .map(|v| format!("v{v}"))
                        .unwrap_or_else(|| "sin instalar".into()),
                    env!("CARGO_PKG_VERSION"),
                    self.gpu.name,
                    self.gpu
                        .driver
                        .as_deref()
                        .map(|d| format!("driver {d}"))
                        .unwrap_or_else(|| "driver ?".into())
                ))
                .monospace()
                .size(theme::NOTE)
                .color(theme::FAINT),
            );
        });
    }
}

fn stage_label(stage: &str) -> String {
    match stage {
        "descargar" => i18n::tr("Descargando el paquete…").into(),
        "instalar" => i18n::tr("Extrayendo y copiando…").into(),
        "limpiar caché" => i18n::tr("Limpiando la caché de shaders…").into(),
        "configurar" => i18n::tr("Guardando la configuración…").into(),
        "listo" => i18n::tr("Listo").into(),
        other if other.is_empty() => i18n::tr("Preparando…").into(),
        other => other.to_string(),
    }
}

pub(crate) fn scale_label(value: &str) -> String {
    match value {
        "quality" => i18n::tr("Calidad").into(),
        "balanced" => i18n::tr("Equilibrado").into(),
        "performance" => i18n::tr("Rendimiento").into(),
        "ultra_performance" | "ultra-performance" => i18n::tr("Máximo rendimiento").into(),
        other => other.to_string(),
    }
}

pub(crate) fn display_label(value: &str) -> String {
    match value {
        "windowed" => i18n::tr("Ventana").into(),
        "borderless" => i18n::tr("Sin bordes").into(),
        "fullscreen" => i18n::tr("Pantalla completa").into(),
        other => other.to_string(),
    }
}
