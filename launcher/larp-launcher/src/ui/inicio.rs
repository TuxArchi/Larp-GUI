//! Inicio: estado actual, un botón principal y el registro del trabajo.

use eframe::egui::{self, RichText};

use larp_launcher_core::i18n;
use larp_launcher_core::runner;

use crate::{theme, widgets};

use super::{App, Screen};

enum Act {
    ChooseGame,
    Install,
    Play,
    Setup,
    Update,
    Deps,
    Cancel,
    Go(Screen),
    Open(std::path::PathBuf),
    OpenEnv,
    Controls,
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

        if self.is_fork() {
            ui.add_space(6.0);
            widgets::notice(
                ui,
                widgets::Kind::Info,
                "Perfil larp-amd: paquete del fork con el runner Linux/Proton oficial. No se mezcla con la instalación oficial.",
            );
        } else {
            for note in larp_launcher_core::install::gpu_caveats(&self.gpu) {
                ui.add_space(6.0);
                widgets::notice(ui, widgets::Kind::Warn, &note);
            }
        }
        if !self.tools.all_deps() {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                widgets::notice(
                    ui,
                    widgets::Kind::Warn,
                    "faltan umu-run o winetricks para preparar Proton",
                );
                if widgets::text_link(ui, i18n::tr("Instalar dependencias")).clicked() {
                    act = Some(Act::Deps);
                }
            });
        }
        if !self.proton_available() {
            ui.add_space(6.0);
            widgets::notice(
                ui,
                widgets::Kind::Warn,
                i18n::tr("No hay Proton instalado. Instala Proton Experimental desde Steam."),
            );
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
            Some(Act::Setup) => self.start_setup(),
            Some(Act::Update) => self.update_now(),
            Some(Act::Deps) => self.install_deps(),
            Some(Act::Cancel) => {
                if let Some(job) = &self.job {
                    job.cancel();
                }
            }
            Some(Act::Go(screen)) => self.go(screen),
            Some(Act::Open(path)) => {
                if let Err(err) = runner::open_path(&path) {
                    self.say(format!("no pude abrir {}: {err}", path.display()), true);
                }
            }
            Some(Act::OpenEnv) => self.open_env(),
            Some(Act::Controls) => self.edit_controls(),
            None => {}
        }
    }

    // ------------------------------------------------------------- tarjetas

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
                        &format!("{}   {}", theme::ICON_FOLDER, i18n::tr("Elegir ejecutable")),
                    )
                    .clicked()
                    {
                        *act = Some(Act::ChooseGame);
                    }
                } else if !self.installed {
                    if widgets::primary_big(
                        ui,
                        &format!("{}   {}", theme::ICON_DOWNLOAD, i18n::tr("Instalar")),
                    )
                    .clicked()
                    {
                        *act = Some(Act::Install);
                    }
                    if widgets::text_link(ui, i18n::tr("Cambiar ejecutable")).clicked() {
                        *act = Some(Act::ChooseGame);
                    }
                    ui.vertical(|ui| {
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                i18n::tr("Versión a instalar"),
                                self.selected_install_label()
                            ))
                            .size(theme::NOTE)
                            .color(theme::FAINT),
                        );
                        if widgets::text_link(ui, i18n::tr("Cambiar versión")).clicked() {
                            *act = Some(Act::Go(Screen::Ajustes));
                        }
                    });
                } else if !self.prepared {
                    if widgets::primary_big(
                        ui,
                        &format!("{}   {}", theme::ICON_TOOLS, i18n::tr("Preparar")),
                    )
                    .clicked()
                    {
                        *act = Some(Act::Setup);
                    }
                    if widgets::text_link(ui, i18n::tr("Cambiar ejecutable")).clicked() {
                        *act = Some(Act::ChooseGame);
                    }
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
                                *act = Some(Act::Open(self.dirs.home.clone()));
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
            super::JobKind::Install => i18n::tr("Instalando larp"),
            super::JobKind::Update => i18n::tr("Actualizando larp"),
            super::JobKind::Setup => i18n::tr("Preparando el prefijo"),
            super::JobKind::Play => i18n::tr("Jugando"),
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
                let message = match self.job_kind {
                    super::JobKind::Play => i18n::tr(
                        "Puedes cerrar el lanzador: el título seguirá abierto.",
                    ),
                    _ => i18n::tr(
                        "Puedes seguir usando el equipo; deja el lanzador abierto hasta que termine.",
                    ),
                };
                ui.add(
                    egui::Label::new(RichText::new(message).size(theme::NOTE).color(theme::DIM))
                        .wrap(),
                );
            });
            ui.add_space(6.0);
            if let Some(p) = progress {
                widgets::progress_bar(ui, p, theme::ACCENT);
            }
            if matches!(
                self.job_kind,
                super::JobKind::Install | super::JobKind::Update
            ) {
                ui.add_space(8.0);
                self.step_chips(ui, &stage);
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
                            super::JobKind::Setup => Act::Setup,
                            super::JobKind::Play => Act::Play,
                            super::JobKind::Update => Act::Update,
                            super::JobKind::Deps => Act::Deps,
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

    fn step_chips(&self, ui: &mut egui::Ui, stage: &str) {
        let steps = if matches!(self.job_kind, super::JobKind::Update) {
            vec![
                i18n::tr("Descargar"),
                i18n::tr("Instalar"),
                i18n::tr("Configurar"),
            ]
        } else {
            vec![
                i18n::tr("Descargar"),
                i18n::tr("Instalar"),
                i18n::tr("Configurar"),
                i18n::tr("Preparar"),
            ]
        };
        let done = match stage {
            "descargar" => 0,
            "instalar" => 1,
            "configurar" => 2,
            "listo" => steps.len(),
            _ => {
                if self
                    .job
                    .as_ref()
                    .is_some_and(|j| j.finished_ok() == Some(true))
                {
                    steps.len()
                } else {
                    0
                }
            }
        };
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            for (i, label) in steps.iter().enumerate() {
                let state = if i < done {
                    widgets::StepState::Done
                } else if i == done && self.busy() {
                    widgets::StepState::Running
                } else {
                    widgets::StepState::Pending
                };
                widgets::step_chip(ui, state, label);
            }
        });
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

    // ------------------------------------------------------------ contenido

    fn hero_text(&self) -> (String, String) {
        if self.game.is_none() {
            return (
                i18n::tr("Elige el ejecutable del título").into(),
                i18n::tr("Selecciona el ejecutable del título. Solo se lee para lanzarlo.").into(),
            );
        }
        if !self.installed {
            let size = self
                .release
                .as_ref()
                .map(|r| r.size_label())
                .unwrap_or_else(|| "≈ 130 MB".into());
            return (
                i18n::tr("Instalar larp").into(),
                format!(
                    "{} ({size}).\n{} · {}.",
                    if self.is_fork() {
                        i18n::tr(
                            "Descarga el paquete de larp-amd, le añade el runner Linux/Proton oficial y prepara el prefijo.",
                        )
                    } else {
                        i18n::tr(
                            "Descarga el paquete Linux/Proton oficial, lo coloca en su carpeta y prepara el prefijo de Proton.",
                        )
                    },
                    i18n::tr("Versión a instalar"),
                    self.selected_install_label(),
                ),
            );
        }
        if !self.prepared {
            return (
                i18n::tr("Preparar el prefijo").into(),
                i18n::tr(
                    "Ya está instalado. Falta crear el prefijo de Proton e instalar el d3dcompiler nativo.",
                )
                .into(),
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
        let console = if self.console == "series-s" {
            "Perfil bajo"
        } else {
            "Perfil alto"
        };
        let upscaler = match self.cfg.upscaler.as_str() {
            "auto" => i18n::tr("Automático").to_string(),
            "dlss" => "DLSS".into(),
            "fsr" => "FSR".into(),
            "dittosr" => "DittoSR".into(),
            "off" => i18n::tr("Ninguno").into(),
            other => other.to_string(),
        };
        let mut out = format!("{console} · {upscaler}");
        if self.cfg.upscaler != "auto" {
            out.push_str(&format!(" {}", scale_label(&self.cfg.upscaler_scale)));
        }
        if self.cfg.frame_generation != "off" {
            out.push_str(&format!(" · FG {}", self.cfg.frame_generation));
        }
        out.push_str(&format!(" · {}", display_label(&self.cfg.display_mode)));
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
                self.cfg
                    .proton
                    .trim()
                    .trim_end_matches('/')
                    .rsplit('/')
                    .next()
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .or_else(|| self.proton_auto.as_ref().map(|p| p.label.clone()))
                    .unwrap_or_else(|| "—".into()),
                i18n::tr("Proton"),
                if self.cfg.proton.trim().is_empty() {
                    i18n::tr("Automático").into()
                } else {
                    i18n::tr("elegido").to_string()
                },
            ),
            (
                self.game
                    .as_ref()
                    .map(|g| g.version.clone().unwrap_or_else(|| "—".into()))
                    .unwrap_or_else(|| i18n::tr("sin elegir").into()),
                i18n::tr("Título"),
                self.game
                    .as_ref()
                    .and_then(|g| g.exe.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
            ),
            (
                self.version
                    .as_ref()
                    .map(|v| {
                        if self.is_fork() {
                            v.clone()
                        } else {
                            format!("v{v}")
                        }
                    })
                    .unwrap_or_else(|| i18n::tr("sin instalar").into()),
                i18n::tr("Versión"),
                if self.prepared {
                    i18n::tr("preparado").into()
                } else if self.installed {
                    i18n::tr("sin preparar").into()
                } else {
                    String::new()
                },
            ),
        ];
        widgets::stats_row(ui, &items);
    }

    fn status_rows(&self, ui: &mut egui::Ui, act: &mut Option<Act>) {
        if self.installed {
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

        widgets::info_row(ui, i18n::tr("Dependencias"), |ui| {
            if self.tools.all_deps() {
                ui.label(
                    RichText::new(i18n::tr("todas instaladas"))
                        .size(theme::NOTE + 0.5)
                        .color(theme::OK),
                );
            } else {
                if widgets::secondary(ui, i18n::tr("Instalar")).clicked() {
                    *act = Some(Act::Deps);
                }
                ui.label(
                    RichText::new(format!("faltan: {}", self.tools.missing_deps().join(", ")))
                        .size(theme::NOTE + 0.5)
                        .color(theme::WARN),
                );
            }
        });

        if self.installed {
            widgets::info_row(ui, i18n::tr("Prefijo"), |ui| {
                if !self.prepared {
                    if widgets::secondary(ui, i18n::tr("Preparar")).clicked() {
                        *act = Some(Act::Setup);
                    }
                }
                let (text, color) = if !self.prepared {
                    (i18n::tr("sin preparar"), theme::WARN)
                } else if self.d3dcompiler {
                    (i18n::tr("preparado · d3dcompiler nativo"), theme::OK)
                } else {
                    (i18n::tr("preparado · d3dcompiler de Wine"), theme::WARN)
                };
                ui.label(RichText::new(text).size(theme::NOTE + 0.5).color(color));
            });
        }

        widgets::info_row(ui, i18n::tr("Datos y partidas"), |ui| {
            let saves = larp_launcher_core::detect::saves_dir(&self.dirs)
                .unwrap_or_else(|| self.dirs.saves.clone());
            if widgets::secondary(ui, i18n::tr("Abrir")).clicked() {
                *act = Some(Act::Open(saves.clone()));
            }
            ui.add(
                egui::Label::new(
                    RichText::new(super::pretty_path(&saves))
                        .monospace()
                        .size(theme::NOTE)
                        .color(theme::DIM),
                )
                .truncate(),
            );
        });
    }

    fn details(&self, ui: &mut egui::Ui, act: &mut Option<Act>) {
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
                (i18n::tr("Ruta"), self.env_path.clone()),
                (i18n::tr("Datos y partidas"), self.dirs.home.clone()),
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
                if widgets::secondary(ui, i18n::tr("Abrir linux.env")).clicked() {
                    *act = Some(Act::OpenEnv);
                }
                if self.installed && widgets::secondary(ui, i18n::tr("Editar controles")).clicked()
                {
                    *act = Some(Act::Controls);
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
                    "larp {} · lanzador {} · {}{}",
                    self.version
                        .as_deref()
                        .map(|v| format!("v{v}"))
                        .unwrap_or_else(|| "sin instalar".into()),
                    env!("CARGO_PKG_VERSION"),
                    self.distro.name,
                    self.gpu
                        .driver
                        .as_deref()
                        .map(|d| format!(" · driver {d}"))
                        .unwrap_or_default()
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
