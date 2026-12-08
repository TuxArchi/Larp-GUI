//! Ajustes: única fuente de verdad. Todo se guarda solo.

use eframe::egui::{self, RichText};

use larp_launcher_core::i18n;
use larp_launcher_core::modmenu;

use crate::{theme, widgets};

use super::inicio::{display_label, scale_label};
use super::App;

impl App {
    pub(crate) fn screen_ajustes(&mut self, ui: &mut egui::Ui) {
        let just_saved = self
            .saved_at
            .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(2));
        if just_saved {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(500));
        }
        widgets::page_header(
            ui,
            i18n::tr("Ajustes"),
            if self.save_due.is_some() {
                i18n::tr("Guardando…")
            } else if just_saved {
                i18n::tr("Guardado. Se aplica al próximo arranque del título.")
            } else {
                i18n::tr("Se guardan solos y se aplican al próximo arranque del título")
            },
        );

        let mut changed = false;

        widgets::section(ui, i18n::tr("Instalación"), |ui| {
            widgets::setting_row(
                ui,
                i18n::tr("Perfil"),
                &i18n::tr(
                    "oficial, o el fork larp-amd para AMD Radeon; cada perfil usa su carpeta",
                ),
                |ui| {
                    let mut value = self.settings.profile.clone();
                    if combo_values(
                        ui,
                        "profile",
                        &mut value,
                        &[
                            ("official", i18n::tr("Oficial (larp)")),
                            ("larp-amd", i18n::tr("AMD (larp-amd)")),
                        ],
                    ) {
                        self.set_profile(&value);
                        changed = true;
                    }
                },
            );
            if self.is_fork() {
                widgets::notice(
                    ui,
                    widgets::Kind::Info,
                    &i18n::tr(
                        "larp-amd es un fork de la comunidad: usa su paquete con el runner Linux/Proton oficial. Cada perfil vive en su propia carpeta.",
                    ),
                );
            }
            widgets::setting_row(
                ui,
                i18n::tr("Carpeta de instalación"),
                "donde vive el paquete de larp",
                |ui| {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(super::pretty_path(&self.install_dir))
                                    .monospace()
                                    .size(theme::NOTE)
                                    .color(theme::DIM),
                            )
                            .truncate(),
                        );
                        if widgets::secondary(ui, i18n::tr("Cambiar…")).clicked() {
                            self.choose_install_dir();
                        }
                    });
                },
            );
            widgets::setting_row(
                ui,
                i18n::tr("Versión"),
                if self.installed {
                    i18n::tr("instalada")
                } else {
                    i18n::tr("todavía no hay instalación")
                },
                |ui| {
                    ui.label(
                        theme::mid(
                            self.version
                                .as_ref()
                                .map(|v| format!("v{v}"))
                                .unwrap_or_else(|| i18n::tr("sin instalar").into()),
                            theme::BODY,
                        )
                        .color(if self.installed {
                            theme::TEXT
                        } else {
                            theme::FAINT
                        }),
                    );
                    if self.installed
                        && widgets::text_link(ui, i18n::tr("Comprobar estado")).clicked()
                    {
                        self.start_check();
                    }
                },
            );
            widgets::setting_row(
                ui,
                i18n::tr("Versión a instalar"),
                &i18n::tr("se usa al instalar o reparar; vacío = última"),
                |ui| {
                    ui.horizontal(|ui| {
                        let latest_label = self
                            .release
                            .as_ref()
                            .map(|r| format!("{} ({})", i18n::tr("Última"), r.label()))
                            .unwrap_or_else(|| i18n::tr("Última").to_string());
                        let mut items: Vec<(String, String)> = vec![(String::new(), latest_label)];
                        for release in &self.releases {
                            items.push((release.version.clone(), release.label()));
                        }
                        let mut value = self.settings.install_version.clone();
                        if combo_pairs(ui, "install-version", &mut value, &items) {
                            self.settings.install_version = value;
                            changed = true;
                        }
                        if widgets::text_link(ui, i18n::tr("Actualizar lista")).clicked() {
                            self.check_updates();
                        }
                    });
                    if self.releases.is_empty() {
                        if self.update_error.is_some() {
                            widgets::notice(
                                ui,
                                widgets::Kind::Warn,
                                i18n::tr(
                                    "No se pudo cargar la lista de versiones; se usará la elegida o la última.",
                                ),
                            );
                        } else {
                            widgets::notice(
                                ui,
                                widgets::Kind::Info,
                                i18n::tr("Cargando versiones…"),
                            );
                        }
                    }
                    if !self.releases.is_empty() && self.update_error.is_some() {
                        widgets::notice(
                            ui,
                            widgets::Kind::Warn,
                            self.update_error.as_deref().unwrap_or_default(),
                        );
                    }
                    if !self.settings.install_version.trim().is_empty() {
                        widgets::notice(
                            ui,
                            widgets::Kind::Warn,
                            i18n::tr(
                                "cambiar de versión puede requerir limpiar la caché de shaders",
                            ),
                        );
                    }
                },
            );
            widgets::setting_row(
                ui,
                i18n::tr("Limpiar caché al cambiar de versión"),
                &i18n::tr("evita mezclar pipelines de versiones distintas"),
                |ui| {
                    if widgets::switch(ui, &mut self.settings.clear_cache_on_switch, "").changed() {
                        changed = true;
                    }
                },
            );
            widgets::setting_row(
                ui,
                i18n::tr("Instalar desde archivo"),
                &i18n::tr("un ZIP FULL o UPDATE ya descargado; no hace falta red"),
                |ui| {
                    if widgets::secondary(ui, i18n::tr("Elegir ZIP…")).clicked() {
                        self.install_from_zip();
                    }
                },
            );
            widgets::setting_row(
                ui,
                i18n::tr("Avisar de actualizaciones"),
                "consulta GitHub al abrir el lanzador",
                |ui| {
                    if widgets::switch(ui, &mut self.settings.notify_updates, "").changed() {
                        changed = true;
                    }
                },
            );
            widgets::setting_row(
                ui,
                i18n::tr("Actualizar al abrir"),
                "descarga y aplica la versión nueva sin preguntar",
                |ui| {
                    let mut on = self.settings.auto_update;
                    if widgets::switch(ui, &mut on, "").changed() {
                        self.settings.auto_update = on;
                        changed = true;
                    }
                },
            );
            widgets::notice(
                ui,
                widgets::Kind::Info,
                "La lista incluye todas las versiones publicadas, también las de prueba; se marcan como prueba.",
            );
            widgets::setting_row(
                ui,
                i18n::tr("Cerrar el lanzador al jugar"),
                "el título sigue abierto en su propia sesión",
                |ui| {
                    if widgets::switch(ui, &mut self.settings.close_on_play, "").changed() {
                        changed = true;
                    }
                },
            );
            widgets::setting_row(ui, i18n::tr("Idioma de la interfaz"), "", |ui| {
                let mut lang = i18n::code().to_string();
                if combo_values(
                    ui,
                    "lang",
                    &mut lang,
                    &[("es", "Español"), ("en", "English")],
                ) {
                    self.settings.lang = lang.clone();
                    i18n::set(i18n::from_code(&lang));
                    changed = true;
                }
            });
        });

        widgets::section(ui, i18n::tr("Título"), |ui| {
            widgets::setting_row(
                ui,
                i18n::tr("Ejecutable del título"),
                "el ejecutable del título",
                |ui| {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    self.cfg
                                        .game_exe
                                        .trim()
                                        .is_empty()
                                        .then(|| i18n::tr("sin elegir").to_string())
                                        .unwrap_or_else(|| self.cfg.game_exe.clone()),
                                )
                                .monospace()
                                .size(theme::NOTE)
                                .color(theme::DIM),
                            )
                            .truncate(),
                        );
                        if widgets::secondary(ui, i18n::tr("Cambiar…")).clicked() {
                            self.choose_game();
                        }
                    });
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Perfil de rendimiento"),
                "el plan de memoria del título",
                |ui| {
                    let mut console = self.console.clone();
                    if combo_values(
                        ui,
                        "console",
                        &mut console,
                        &[("series-x", "Perfil alto"), ("series-s", "Perfil bajo")],
                    ) {
                        self.console = console;
                        changed = true;
                    }
                },
            );

            if self.console == "series-s" {
                ui.add_space(4.0);
                widgets::notice(
                    ui,
                    widgets::Kind::Info,
                    "Perfil bajo está pensado para 6–12 GB de VRAM; con más memoria Perfil alto rinde mejor.",
                );
            }

            widgets::setting_row(
                ui,
                i18n::tr("Proton"),
                "el runtime con el que se ejecuta larp.exe",
                |ui| {
                    ui.horizontal(|ui| {
                        let auto_label = self
                            .proton_auto
                            .as_ref()
                            .map(|p| format!("{} · {}", i18n::tr("Automático"), p.label))
                            .unwrap_or_else(|| i18n::tr("Automático").into());
                        let mut options: Vec<(String, String)> = vec![(String::new(), auto_label)];
                        for proton in &self.protons {
                            options.push((
                                proton.path.to_string_lossy().to_string(),
                                proton.label.clone(),
                            ));
                        }
                        if !self.cfg.proton.trim().is_empty()
                            && !options.iter().any(|(v, _)| v == &self.cfg.proton)
                        {
                            options.push((
                                self.cfg.proton.clone(),
                                self.cfg.proton.trim_end_matches('/').to_string(),
                            ));
                        }
                        let mut value = self.cfg.proton.clone();
                        if combo_pairs(ui, "proton", &mut value, &options) {
                            self.cfg.proton = value;
                            changed = true;
                        }
                        if widgets::secondary(ui, i18n::tr("Elegir…")).clicked() {
                            self.choose_proton();
                        }
                    });
                    if self.protons.is_empty() {
                        widgets::notice(
                            ui,
                            widgets::Kind::Warn,
                            "no se encontró Proton; instala Proton Experimental desde Steam",
                        );
                    }
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Proveedor de GPU"),
                "normalmente se detecta solo",
                |ui| {
                    let mut value = self.cfg.gpu.clone();
                    if combo_values(
                        ui,
                        "gpu",
                        &mut value,
                        &[
                            ("auto", i18n::tr("Automático")),
                            ("nvidia", "NVIDIA"),
                            ("amd", "AMD"),
                        ],
                    ) {
                        self.cfg.gpu = value;
                        changed = true;
                    }
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Límite de FPS"),
                "el título también lo puede limitar (F10)",
                |ui| {
                    let mut value = self.cfg.frame_rate.clone();
                    if combo_values(
                        ui,
                        "fps",
                        &mut value,
                        &[("30", "30"), ("40", "40"), ("60", "60")],
                    ) {
                        self.cfg.frame_rate = value;
                        changed = true;
                    }
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Presupuesto de texturas"),
                &i18n::tr("stream_budget de options.ini. Bájalo si la VRAM se llena."),
                |ui| {
                    let mut value = self.cfg.stream_budget.clone();
                    if combo_values(
                        ui,
                        "stream",
                        &mut value,
                        &[
                            ("default", i18n::tr("Automático (del título)")),
                            ("3000", "3000 MB"),
                            ("2500", "2500 MB"),
                            ("2000", "2000 MB"),
                            ("1500", "1500 MB"),
                            ("1000", "1000 MB"),
                        ],
                    ) {
                        self.cfg.stream_budget = value;
                        changed = true;
                    }
                },
            );
        });

        if self.is_fork() {
            widgets::section(ui, i18n::tr("Opciones de larp-amd"), |ui| {
                widgets::setting_row(
                    ui,
                    "heap_first_lane",
                    &i18n::tr("corrección de crash en RX 6000 (RDNA 2)"),
                    |ui| {
                        let mut value = self.settings.heap_first_lane.clone();
                        if combo_values(
                            ui,
                            "heap-first-lane",
                            &mut value,
                            &[
                                ("default", i18n::tr("Del fork")),
                                ("on", i18n::tr("Activado")),
                                ("off", i18n::tr("Desactivado")),
                            ],
                        ) {
                            self.settings.heap_first_lane = value;
                            changed = true;
                        }
                    },
                );
                widgets::setting_row(
                    ui,
                    "wave_lanes",
                    &i18n::tr("ancho de onda de los shaders: del fork, 32 o 64"),
                    |ui| {
                        let mut value = self.settings.wave_lanes.clone();
                        if combo_values(
                            ui,
                            "wave-lanes",
                            &mut value,
                            &[
                                ("default", i18n::tr("Del fork")),
                                ("32", "32"),
                                ("64", "64"),
                            ],
                        ) {
                            self.settings.wave_lanes = value;
                            changed = true;
                        }
                    },
                );
                widgets::setting_row(
                    ui,
                    "fsr_fg_version",
                    &i18n::tr("versión de FSR para generación de fotogramas"),
                    |ui| {
                        let mut value = self.settings.fsr_fg_version.clone();
                        if combo_values(
                            ui,
                            "fsr-fg",
                            &mut value,
                            &[
                                ("default", i18n::tr("Del fork")),
                                ("3.1", "3.1"),
                                ("4.0", "4.0"),
                            ],
                        ) {
                            self.settings.fsr_fg_version = value;
                            changed = true;
                        }
                    },
                );
                widgets::setting_row(
                    ui,
                    "darner_mouse",
                    &i18n::tr("ratón 1:1 de Darner (teclas en bindings.ini)"),
                    |ui| {
                        if widgets::switch(ui, &mut self.settings.darner_mouse, "").changed() {
                            changed = true;
                        }
                    },
                );
                widgets::setting_row(
                    ui,
                    "gpu_debug",
                    &i18n::tr("D3D12 DRED: registros de depuración de la GPU"),
                    |ui| {
                        if widgets::switch(ui, &mut self.settings.gpu_debug, "").changed() {
                            changed = true;
                        }
                    },
                );
            });
        }

        widgets::section(ui, i18n::tr("Imagen"), |ui| {
            widgets::setting_row(ui, i18n::tr("Modo de pantalla"), "", |ui| {
                let mut value = self.cfg.display_mode.clone();
                if combo_values(
                    ui,
                    "display",
                    &mut value,
                    &[
                        ("windowed", i18n::tr("Ventana")),
                        ("borderless", i18n::tr("Sin bordes")),
                        ("fullscreen", i18n::tr("Pantalla completa")),
                    ],
                ) {
                    self.cfg.display_mode = value;
                    changed = true;
                }
            });

            widgets::setting_row(ui, i18n::tr("Upscaler"), "DLSS, FSR o DittoSR", |ui| {
                let mut value = self.cfg.upscaler.clone();
                if combo_values(
                    ui,
                    "upscaler",
                    &mut value,
                    &[
                        ("auto", i18n::tr("Automático")),
                        ("off", i18n::tr("Ninguno (deja el upscaler del título)")),
                        ("dlss", "DLSS / DLAA"),
                        ("fsr", "AMD FSR"),
                        ("dittosr", "DittoSR"),
                    ],
                ) {
                    self.cfg.upscaler = value;
                    changed = true;
                }
            });
            if self.gpu.vendor == larp_launcher_core::detect::GpuVendor::Amd
                && self.cfg.upscaler == "fsr"
            {
                widgets::notice(
                    ui,
                    widgets::Kind::Warn,
                    i18n::tr(
                        "En RDNA2/8 GB, FSR4 puede dejar el gameplay en negro. Si pasa, elige Ninguno.",
                    ),
                );
            }

            widgets::setting_row(ui, i18n::tr("Calidad del upscaler"), "", |ui| {
                let mut value = self.cfg.upscaler_scale.clone();
                let mut options: Vec<(String, String)> = vec![
                    ("quality".into(), scale_label("quality")),
                    ("balanced".into(), scale_label("balanced")),
                    ("performance".into(), scale_label("performance")),
                    ("ultra_performance".into(), scale_label("ultra_performance")),
                ];
                if !options.iter().any(|(v, _)| v == &self.cfg.upscaler_scale) {
                    options.push((
                        self.cfg.upscaler_scale.clone(),
                        self.cfg.upscaler_scale.clone(),
                    ));
                }
                if combo_pairs(ui, "scale", &mut value, &options) {
                    self.cfg.upscaler_scale = value;
                    changed = true;
                }
            });

            widgets::setting_row(
                ui,
                i18n::tr("Generación de fotogramas"),
                "DLSS-G, FSR FG o MVFG (F10)",
                |ui| {
                    let mut value = self.cfg.frame_generation.clone();
                    if combo_values(
                        ui,
                        "fg",
                        &mut value,
                        &[
                            ("off", i18n::tr("Desactivada")),
                            ("2x", "2x"),
                            ("3x", "3x"),
                            ("4x", "4x"),
                        ],
                    ) {
                        self.cfg.frame_generation = value;
                        changed = true;
                    }
                },
            );

            if self.cfg.frame_generation != "off" {
                widgets::setting_row(
                    ui,
                    i18n::tr("Generador"),
                    i18n::tr("backend que crea los fotogramas"),
                    |ui| {
                        let mut value = self.cfg.frame_generator.clone();
                        if combo_values(
                            ui,
                            "fg-gen",
                            &mut value,
                            &[
                                ("auto", i18n::tr("Automático")),
                                ("dlss", "DLSS-G"),
                                ("fsr", "FSR FG"),
                                ("ditto", "DittoSR"),
                                ("mvfg", "MVFG"),
                            ],
                        ) {
                            self.cfg.frame_generator = value;
                            changed = true;
                        }
                    },
                );
            }

            widgets::setting_row(ui, i18n::tr("Reflex"), "reduce la latencia", |ui| {
                let mut value = self.cfg.reflex.clone();
                if combo_values(
                    ui,
                    "reflex",
                    &mut value,
                    &[
                        ("auto", i18n::tr("Automático")),
                        ("off", i18n::tr("Desactivado")),
                        ("on", i18n::tr("Activado")),
                        ("boost", "Boost"),
                    ],
                ) {
                    self.cfg.reflex = value;
                    changed = true;
                }
            });

            widgets::setting_row(ui, i18n::tr("HDR"), "salida HDR10 nativa", |ui| {
                if widgets::switch(ui, &mut self.cfg.hdr, i18n::tr("activado")).changed() {
                    changed = true;
                }
            });

            widgets::setting_row(ui, i18n::tr("Brillo (EV)"), "-2.0 a +2.0", |ui| {
                let mut value: f32 = self.cfg.exposure.parse().unwrap_or(0.0);
                let slider = egui::Slider::new(&mut value, -2.0..=2.0)
                    .fixed_decimals(1)
                    .suffix(" EV");
                if ui.add(slider).changed() {
                    self.cfg.exposure = format!("{value:.1}");
                    changed = true;
                }
            });

            widgets::setting_row(ui, i18n::tr("Saltar intro"), "va directo al menú", |ui| {
                if widgets::switch(ui, &mut self.cfg.skip_intro, i18n::tr("activado")).changed() {
                    changed = true;
                }
            });

            widgets::setting_row(
                ui,
                i18n::tr("Resolución"),
                &i18n::tr(
                    "Déjala en automático. Forzarla puede hacer que el título aborte al arrancar.",
                ),
                |ui| {
                    let mut value = self.cfg.resolution.clone();
                    if combo_values(
                        ui,
                        "resolution",
                        &mut value,
                        &[
                            ("", i18n::tr("Automática")),
                            ("1920x1080", "1920×1080"),
                            ("2560x1440", "2560×1440"),
                            ("3440x1440", "3440×1440"),
                            ("3840x2160", "3840×2160"),
                        ],
                    ) {
                        self.cfg.resolution = value;
                        changed = true;
                    }
                },
            );

            if !self.cfg.resolution.trim().is_empty() {
                widgets::notice(
                    ui,
                    widgets::Kind::Warn,
                    "forzar la resolución puede provocar un assert en System Init; si pasa, vuelve a Automática",
                );
            }
        });

        widgets::section(ui, i18n::tr("Entrada"), |ui| {
            widgets::setting_row(ui, i18n::tr("Controles"), "", |ui| {
                let mut value = self.cfg.controls.clone();
                if combo_values(
                    ui,
                    "controls",
                    &mut value,
                    &[
                        ("auto", i18n::tr("Automático")),
                        ("mnk", i18n::tr("Ratón y teclado")),
                        ("pad", i18n::tr("Mando")),
                    ],
                ) {
                    self.cfg.controls = value;
                    changed = true;
                }
            });

            widgets::setting_row(ui, i18n::tr("Estilo de botones"), "", |ui| {
                let mut value = self.cfg.prompts.clone();
                if combo_values(
                    ui,
                    "prompts",
                    &mut value,
                    &[
                        ("auto", i18n::tr("Automático")),
                        ("keys", i18n::tr("Teclas de PC")),
                        ("xbox", i18n::tr("Mando (A/B/X/Y)")),
                        ("playstation", i18n::tr("Mando (símbolos)")),
                    ],
                ) {
                    self.cfg.prompts = value;
                    changed = true;
                }
            });

            widgets::setting_row(ui, i18n::tr("Sensibilidad del ratón"), "", |ui| {
                let mut value: f32 = self.cfg.mouse_sens.parse().unwrap_or(1.0);
                let slider = egui::Slider::new(&mut value, 0.2..=5.0).fixed_decimals(2);
                if ui.add(slider).changed() {
                    self.cfg.mouse_sens = format!("{value:.2}");
                    changed = true;
                }
            });

            widgets::setting_row(ui, i18n::tr("Invertir eje Y"), "", |ui| {
                if widgets::switch(ui, &mut self.cfg.invert_y, i18n::tr("activado")).changed() {
                    changed = true;
                }
            });

            widgets::setting_row(
                ui,
                i18n::tr("Conducción con teclado"),
                i18n::tr("W/S acelerar y frenar, Shift/Ctrl inclinarse"),
                |ui| {
                    if widgets::switch(ui, &mut self.cfg.keyboard_driving, i18n::tr("activado"))
                        .changed()
                    {
                        changed = true;
                    }
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Gatillos DualSense"),
                "gatillos adaptativos",
                |ui| {
                    if widgets::switch(ui, &mut self.cfg.ds_triggers, i18n::tr("activado"))
                        .changed()
                    {
                        changed = true;
                    }
                },
            );
        });

        widgets::section(ui, i18n::tr("Menú de mods (Z-ROX)"), |ui| {
            widgets::setting_row(
                ui,
                i18n::tr("Menú de mods"),
                i18n::tr("Al jugar se lanza Z-ROX.exe con el mismo Proton que el título"),
                |ui| {
                    if widgets::switch(ui, &mut self.settings.mod_menu, i18n::tr("activado"))
                        .changed()
                    {
                        changed = true;
                    }
                },
            );

            let installed = self.mod_menu_installed();
            widgets::setting_row(
                ui,
                i18n::tr("Instalación"),
                &i18n::tr("Se copia dentro de la carpeta de larp, en modmenu/"),
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let status = if installed {
                            i18n::tr("instalado")
                        } else {
                            i18n::tr("no instalado")
                        };
                        ui.label(
                            RichText::new(format!("{} · {}", status, i18n::tr("Z-ROX")))
                                .size(theme::NOTE)
                                .color(if installed {
                                    theme::DIM
                                } else {
                                    theme::FAINT
                                }),
                        );
                        if widgets::secondary(ui, if installed {
                            i18n::tr("Reinstalar")
                        } else {
                            i18n::tr("Instalar")
                        })
                        .clicked()
                        {
                            self.install_mod_menu();
                        }
                        if installed && widgets::secondary(ui, i18n::tr("Abrir carpeta")).clicked()
                        {
                            self.open_mod_menu_dir();
                        }
                        if installed && widgets::secondary(ui, i18n::tr("Quitar")).clicked() {
                            self.uninstall_mod_menu();
                        }
                    });
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Tecla del menú"),
                i18n::tr("Se guarda en zrox.toml, junto al título"),
                |ui| {
                    let mut items: Vec<(&str, &str)> =
                        modmenu::KEYS.iter().map(|k| (*k, *k)).collect();
                    items.push(("none", i18n::tr("Ninguna (solo mando)")));
                    let mut value = self.settings.mod_menu_key.clone();
                    if combo_values(ui, "mod-menu-key", &mut value, &items) {
                        self.settings.mod_menu_key = value;
                        self.write_mod_menu_key();
                        changed = true;
                    }
                },
            );

            if self.settings.mod_menu && !installed {
                ui.add_space(4.0);
                widgets::notice(
                    ui,
                    widgets::Kind::Warn,
                    i18n::tr("Instala el menú de mods para poder usarlo al jugar."),
                );
            } else if self.settings.mod_menu && installed {
                ui.add_space(4.0);
                widgets::notice(
                    ui,
                    widgets::Kind::Info,
                    i18n::tr("Al jugar se abre con la tecla elegida o con RB + D-pad izquierda."),
                );
            }
        });

        widgets::section(ui, i18n::tr("Rendimiento"), |ui| {
            widgets::setting_row(
                ui,
                i18n::tr("Hilos de precarga"),
                "compilación de pipelines en segundo plano",
                |ui| {
                    let mut value = self.cfg.preload_threads.clone();
                    if combo_values(
                        ui,
                        "preload",
                        &mut value,
                        &[
                            ("auto", i18n::tr("Automático (75 %)")),
                            ("low", i18n::tr("Bajo")),
                            ("medium", i18n::tr("Medio")),
                            ("high", i18n::tr("Alto")),
                            ("max", i18n::tr("Máximo")),
                        ],
                    ) {
                        self.cfg.preload_threads = value;
                        changed = true;
                    }
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Hilos de DirectStorage"),
                "descompresión en NVMe",
                |ui| {
                    let mut value = self.cfg.dstorage_workers.clone();
                    if combo_values(
                        ui,
                        "dstorage",
                        &mut value,
                        &[
                            ("auto", i18n::tr("Automático")),
                            ("4", "4"),
                            ("6", "6"),
                            ("8", "8"),
                            ("12", "12"),
                            ("16", "16"),
                        ],
                    ) {
                        self.cfg.dstorage_workers = value;
                        changed = true;
                    }
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Staging de DirectStorage (MB)"),
                "búfer de descompresión",
                |ui| {
                    let mut value = self.cfg.dstorage_staging_mb.clone();
                    if combo_values(
                        ui,
                        "staging",
                        &mut value,
                        &[
                            ("auto", i18n::tr("Automático")),
                            ("32", "32"),
                            ("64", "64"),
                            ("128", "128"),
                            ("256", "256"),
                        ],
                    ) {
                        self.cfg.dstorage_staging_mb = value;
                        changed = true;
                    }
                },
            );
        });

        widgets::section(ui, i18n::tr("Avanzado"), |ui| {
            widgets::setting_row(
                ui,
                i18n::tr("Carpeta de datos"),
                &i18n::tr(
                    "Déjala vacía para usar ~/.local/share/larp. Cambiarla no mueve las partidas.",
                ),
                |ui| {
                    ui.horizontal(|ui| {
                        let response = ui.add(
                            egui::TextEdit::singleline(&mut self.cfg.larp_home)
                                .desired_width(330.0)
                                .hint_text("~/.local/share/larp"),
                        );
                        if response.changed() {
                            changed = true;
                        }
                        if widgets::secondary(ui, i18n::tr("Elegir…")).clicked() {
                            self.choose_larp_home();
                        }
                    });
                    if !self.cfg.larp_home.trim().is_empty()
                        && std::path::Path::new(&self.cfg.larp_home).starts_with(&self.install_dir)
                    {
                        widgets::notice(
                            ui,
                            widgets::Kind::Fail,
                            "la carpeta de datos debe estar fuera de la instalación de larp",
                        );
                    }
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Carpeta de DLSS"),
                &i18n::tr("Carpeta con tu nvngx_dlss.dll. Opcional; el paquete ya trae uno."),
                |ui| {
                    ui.horizontal(|ui| {
                        let response = ui.add(
                            egui::TextEdit::singleline(&mut self.cfg.dlss_source)
                                .desired_width(330.0)
                                .hint_text("/ruta/con/nvngx_dlss.dll"),
                        );
                        if response.changed() {
                            changed = true;
                        }
                        if widgets::secondary(ui, i18n::tr("Elegir…")).clicked() {
                            self.choose_dlss_source();
                        }
                    });
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Idioma del título"),
                i18n::tr("LARP_LANGUAGE; auto sigue al sistema"),
                |ui| {
                    let mut value = self.cfg.language.clone();
                    if combo_values(
                        ui,
                        "game-lang",
                        &mut value,
                        &[
                            ("auto", i18n::tr("Automático")),
                            ("en", "English"),
                            ("es", "Español"),
                            ("de", "Deutsch"),
                            ("fr", "Français"),
                            ("pl", "Polski"),
                            ("pt-BR", "Português (Brasil)"),
                            ("tr", "Türkçe"),
                            ("zh-CN", "简体中文"),
                            ("zh-TW", "繁體中文"),
                        ],
                    ) {
                        self.cfg.language = value;
                        changed = true;
                    }
                },
            );

            widgets::setting_row(
                ui,
                i18n::tr("Archivos de configuración"),
                i18n::tr("linux.env y controls.ini"),
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if widgets::secondary(ui, i18n::tr("Abrir linux.env")).clicked() {
                            self.open_env();
                        }
                        if widgets::secondary(ui, i18n::tr("Editar controles")).clicked() {
                            self.edit_controls();
                        }
                    });
                },
            );

            ui.add_space(8.0);
            ui.label(
                RichText::new(format!(
                    "{} · {}",
                    super::pretty_path(&self.env_path),
                    display_label(&self.cfg.display_mode)
                ))
                .monospace()
                .size(theme::NOTE)
                .color(theme::FAINT),
            );
        });

        if changed {
            self.schedule_save();
        }
    }
}

fn combo_values(ui: &mut egui::Ui, id: &str, value: &mut String, items: &[(&str, &str)]) -> bool {
    let pairs: Vec<(String, String)> = items
        .iter()
        .map(|(v, l)| (v.to_string(), l.to_string()))
        .collect();
    combo_pairs(ui, id, value, &pairs)
}

fn combo_pairs(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    items: &[(String, String)],
) -> bool {
    let mut items = items.to_vec();
    if !items.iter().any(|(v, _)| v == value) {
        items.push((value.clone(), value.clone()));
    }
    let selected = items
        .iter()
        .find(|(v, _)| v == value)
        .map(|(_, l)| l.clone())
        .unwrap_or_else(|| value.clone());
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for (v, label) in &items {
                if ui.selectable_label(v == value, label).clicked() && v != value {
                    *value = v.clone();
                    changed = true;
                }
            }
        });
    changed
}
