//! Estado de la aplicación, cabecera, trabajos y arranque de la ventana.

mod ajustes;
mod inicio;
mod mantenimiento;
mod registro;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, RichText};

use larp_launcher_win_core::detect::{self, GameInfo, Gpu};
use larp_launcher_win_core::i18n;
use larp_launcher_win_core::install;
use larp_launcher_win_core::launch;
use larp_launcher_win_core::modmenu;
use larp_launcher_win_core::release::{self, Channel, Release};
use larp_launcher_win_core::settings::Settings;
use larp_launcher_win_core::Sink;

use crate::job::Job;
use crate::{theme, widgets};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Inicio,
    Ajustes,
    Mantenimiento,
    Registro,
}

impl Screen {
    fn label(self) -> &'static str {
        i18n::tr(match self {
            Screen::Inicio => "Inicio",
            Screen::Ajustes => "Ajustes",
            Screen::Mantenimiento => "Mantenimiento",
            Screen::Registro => "Registro",
        })
    }

    fn icon(self) -> &'static str {
        match self {
            Screen::Inicio => theme::ICON_HOME,
            Screen::Ajustes => theme::ICON_SETTINGS,
            Screen::Mantenimiento => theme::ICON_TOOLS,
            Screen::Registro => theme::ICON_LOGS,
        }
    }

    fn code(self) -> &'static str {
        match self {
            Screen::Inicio => "inicio",
            Screen::Ajustes => "ajustes",
            Screen::Mantenimiento => "mantenimiento",
            Screen::Registro => "registro",
        }
    }

    fn from_code(code: &str) -> Option<Self> {
        match code {
            "inicio" => Some(Screen::Inicio),
            "ajustes" => Some(Screen::Ajustes),
            "mantenimiento" => Some(Screen::Mantenimiento),
            "registro" => Some(Screen::Registro),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JobKind {
    Install,
    Update,
    Play,
    Nv,
    Cache,
    Export,
    Other,
}

pub struct Toast {
    pub text: String,
    pub error: bool,
    pub at: Instant,
}

/// Sink mínimo para operaciones cortas: registra en el log del lanzador.
struct LogSink;

impl Sink for LogSink {
    fn log(&self, line: &str) {
        crate::job::append_log("Menú de mods", line);
    }
}

pub struct App {
    pub screen: Screen,
    pub settings: Settings,
    pub install_dir: PathBuf,
    pub game: Option<GameInfo>,
    pub gpu: Gpu,
    pub installed: bool,
    pub version: Option<String>,
    pub installed_channel: Option<&'static str>,

    pub releases: Vec<Release>,
    pub release: Option<Release>,
    pub update_rx: Option<std::sync::mpsc::Receiver<Result<Vec<Release>, String>>>,
    pub update_error: Option<String>,
    pub update_checked: bool,
    pub update_applied: bool,

    pub job: Option<Job>,
    pub job_kind: JobKind,
    pub job_reported: bool,
    pub last_failed: bool,

    pub nv_status: Option<String>,
    pub nv_error: Option<String>,

    pub toasts: Vec<Toast>,
    pub save_due: Option<Instant>,
    pub saved_at: Option<Instant>,
    pub details_open: bool,
    pub confirm_reinstall: Option<Instant>,
    pub confirm_clear: Option<Instant>,

    pub log_tab: u8,
    pub log_filter: String,
    pub log_errors: bool,
    pub log_text: String,
    pub log_view: Vec<String>,
    pub log_view_key: Option<(String, bool, u8)>,

    pub close_at: Option<Instant>,
    pub last_geometry: Instant,
}

/// Acorta las rutas bajo el perfil de usuario a `~\...`.
pub(crate) fn pretty_path(path: &Path) -> String {
    if let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        if let Ok(rest) = path.strip_prefix(&home) {
            if rest.as_os_str().is_empty() {
                return "~".into();
            }
            return format!("~\\{}", rest.display());
        }
    }
    path.display().to_string()
}

impl App {
    pub fn new(install_dir: PathBuf) -> Self {
        let mut settings = Settings::load();
        let first_run = !larp_launcher_win_core::settings::config_path().is_file();
        let lang = std::env::var("LARP_LAUNCHER_LANG")
            .ok()
            .map(|code| i18n::from_code(&code))
            .unwrap_or_else(|| i18n::from_code(&settings.lang));
        i18n::set(lang);

        let gpu = detect::gpu();
        if settings.console != "series-x" && settings.console != "series-s" {
            settings.console = detect::default_console(&gpu).to_string();
        }
        if settings.dir.is_empty() {
            settings.dir = install_dir.to_string_lossy().to_string();
        }
        if first_run
            && settings.upscaler == "auto"
            && gpu.vendor == detect::GpuVendor::Amd
            && gpu.vram_mb.unwrap_or(0) < 12 * 1024
        {
            // En AMD de 8 GB FSR4 puede dejar el gameplay negro.
            settings.upscaler = "off".into();
        }
        let game = if !settings.game_exe.is_empty() {
            detect::validate_game(Path::new(&settings.game_exe)).ok()
        } else {
            None
        };
        if let Some(game) = &game {
            settings.game_exe = game.exe.to_string_lossy().to_string();
        }

        // Primera ejecución: hereda frame_rate y stream_budget de options.ini.
        if first_run {
            if let Ok(text) = std::fs::read_to_string(install_dir.join("options.ini")) {
                if !text.is_empty() {
                    let options = larp_launcher_win_core::options::OptionsIni::load(
                        &install_dir.join("options.ini"),
                    );
                    if settings.frame_rate == "60" {
                        if let Some(v) = options.get("frame_rate") {
                            settings.frame_rate = v;
                        }
                    }
                    if settings.stream_budget == "default" {
                        if let Some(v) = options.get("stream_budget") {
                            settings.stream_budget = v;
                        }
                    }
                }
            }
        }
        if first_run && settings.stream_budget == "default" {
            if let Some(vram) = gpu.vram_mb {
                settings.stream_budget = if vram < 6 * 1024 {
                    "1500".into()
                } else if vram < 12 * 1024 {
                    "2500".into()
                } else {
                    "default".into()
                };
            }
        }

        let screen = std::env::var("LARP_LAUNCHER_SCREEN")
            .ok()
            .and_then(|code| Screen::from_code(&code))
            .or_else(|| Screen::from_code(&settings.screen))
            .unwrap_or(Screen::Inicio);

        let mut app = Self {
            screen,
            settings,
            install_dir,
            game,
            gpu,
            installed: false,
            version: None,
            installed_channel: None,
            releases: Vec::new(),
            release: None,
            update_rx: None,
            update_error: None,
            update_checked: false,
            update_applied: false,
            job: None,
            job_kind: JobKind::Other,
            job_reported: false,
            last_failed: false,
            nv_status: None,
            nv_error: None,
            toasts: Vec::new(),
            save_due: None,
            saved_at: None,
            details_open: false,
            confirm_reinstall: None,
            confirm_clear: None,
            log_tab: 0,
            log_filter: String::new(),
            log_errors: false,
            log_text: String::new(),
            log_view: Vec::new(),
            log_view_key: None,
            close_at: None,
            last_geometry: Instant::now(),
        };
        app.refresh();
        app.refresh_nv();
        app.check_updates();
        if app.screen == Screen::Registro {
            app.reload_log();
        }
        app
    }

    // ------------------------------------------------------------- estado

    pub(crate) fn is_fork(&self) -> bool {
        self.settings.is_fork()
    }

    pub(crate) fn channel(&self) -> Channel {
        match self.settings.channel() {
            Channel::Auto => {
                if self.gpu.vendor == detect::GpuVendor::Amd {
                    Channel::Amd
                } else {
                    Channel::Nvidia
                }
            }
            other => other,
        }
    }

    pub(crate) fn refresh(&mut self) {
        self.gpu = detect::gpu();
        self.installed = detect::is_install(&self.install_dir);
        if self.is_fork() {
            self.version = detect::launcher_state(&self.install_dir)
                .map(|(_, version)| version)
                .filter(|version| !version.is_empty());
            self.installed_channel = None;
        } else {
            self.version = release::installed_version(&self.install_dir);
            self.installed_channel = release::installed_channel(&self.install_dir);
        }
        self.game = if self.settings.game_exe.trim().is_empty() {
            None
        } else {
            detect::validate_game(Path::new(&self.settings.game_exe)).ok()
        };
    }

    pub(crate) fn refresh_nv(&mut self) {
        self.nv_status = None;
        self.nv_error = None;
        if !self.installed || self.is_fork() || self.gpu.vendor != detect::GpuVendor::Nvidia {
            return;
        }
        let exe = self.install_dir.join("bin/larp.exe");
        if !exe.is_file() {
            return;
        }
        let text = detect::nv_profile_status(&exe);
        if text.contains("no se pudo") {
            self.nv_error = Some(text);
        } else {
            self.nv_status = Some(text);
        }
    }

    pub(crate) fn selected_install(&self) -> Option<Release> {
        let version = self.settings.install_version.trim();
        if version.is_empty() {
            return self.release.clone();
        }
        self.releases
            .iter()
            .find(|r| {
                r.version.eq_ignore_ascii_case(version)
                    || r.tag.trim_start_matches('v').eq_ignore_ascii_case(version)
            })
            .cloned()
    }

    pub(crate) fn selected_install_label(&self) -> String {
        if self.settings.install_version.trim().is_empty() {
            match &self.release {
                Some(latest) => format!("{} ({})", i18n::tr("Última"), latest.label()),
                None => i18n::tr("Última").to_string(),
            }
        } else {
            self.selected_install()
                .map(|release| release.label())
                .unwrap_or_else(|| {
                    format!("v{}", self.settings.install_version.trim_start_matches('v'))
                })
        }
    }

    pub(crate) fn channel_mismatch(&self) -> bool {
        matches!(self.installed_channel, Some(c) if c != self.channel().id())
    }

    pub(crate) fn update_available(&self) -> bool {
        if self.is_fork() {
            return match (&self.release, &self.version) {
                (Some(release), Some(installed)) => {
                    !release.version.eq_ignore_ascii_case(installed)
                }
                (Some(_), None) => false,
                _ => false,
            };
        }
        if self.channel_mismatch() {
            return false;
        }
        match (&self.release, &self.version) {
            (Some(release), Some(installed)) => release::is_newer(installed, &release.version),
            _ => false,
        }
    }

    pub(crate) fn busy(&self) -> bool {
        self.job.as_ref().is_some_and(Job::is_running)
    }

    pub(crate) fn mood(&self) -> widgets::Mood {
        if self.busy() {
            let progress = self.job.as_ref().and_then(Job::progress).unwrap_or(0.4);
            return widgets::Mood::Busy { progress };
        }
        if self.last_failed {
            return widgets::Mood::Error;
        }
        if self.game.is_none() {
            widgets::Mood::Idle
        } else if self.installed {
            widgets::Mood::Ready
        } else {
            widgets::Mood::Pending
        }
    }

    pub(crate) fn say(&mut self, text: impl Into<String>, error: bool) {
        self.toasts.push(Toast {
            text: text.into(),
            error,
            at: Instant::now(),
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub(crate) fn go(&mut self, screen: Screen) {
        if self.screen == screen {
            return;
        }
        self.screen = screen;
        if screen == Screen::Registro {
            self.reload_log();
        }
        self.schedule_save();
    }

    pub(crate) fn start_job(&mut self, job: Job, kind: JobKind) {
        self.job = Some(job);
        self.job_kind = kind;
        self.job_reported = false;
        self.last_failed = false;
    }

    pub(crate) fn schedule_save(&mut self) {
        self.save_due = Some(Instant::now() + Duration::from_millis(450));
    }

    pub(crate) fn save_now(&mut self) {
        self.settings.dir = self.install_dir.to_string_lossy().to_string();
        if self.settings.is_fork() {
            self.settings.dir_fork = self.settings.dir.clone();
        } else {
            self.settings.dir_official = self.settings.dir.clone();
        }
        self.settings.console = self.settings.console().to_string();
        self.settings.screen = self.screen.code().to_string();
        self.settings.lang = i18n::code().to_string();
        if let Some(game) = &self.game {
            self.settings.game_exe = game.exe.to_string_lossy().to_string();
        }
        let _ = self.settings.save();
        self.settings.apply_options(&self.install_dir);
        if let Some(game) = &self.game {
            let _ = install::write_game_dir(&self.install_dir, &game.dir);
        }
        self.saved_at = Some(Instant::now());
    }

    // ------------------------------------------------------------ acciones

    pub(crate) fn choose_game(&mut self) {
        let Some(exe) = rfd::FileDialog::new()
            .set_title("Ejecutable del título")
            .add_filter("Ejecutable", &["exe"])
            .pick_file()
        else {
            return;
        };
        match detect::validate_game(&exe) {
            Ok(game) => {
                self.settings.game_exe = game.exe.to_string_lossy().to_string();
                self.game = Some(game);
                self.save_now();
                self.say(i18n::tr("ejecutable del título guardado"), false);
            }
            Err(errors) => self.say(
                i18n::tr_args("no es un ejecutable válido: {}", &[&errors.join(", ")]),
                true,
            ),
        }
    }

    pub(crate) fn choose_install_dir(&mut self) {
        let Some(dir) = rfd::FileDialog::new()
            .set_title("Carpeta de instalación de larp")
            .pick_folder()
        else {
            return;
        };
        self.install_dir = dir;
        self.settings.dir = self.install_dir.to_string_lossy().to_string();
        if self.settings.is_fork() {
            self.settings.dir_fork = self.settings.dir.clone();
        } else {
            self.settings.dir_official = self.settings.dir.clone();
        }
        let _ = self.settings.save();
        self.refresh();
        self.refresh_nv();
        self.say(
            format!("carpeta de instalación: {}", pretty_path(&self.install_dir)),
            false,
        );
    }

    pub(crate) fn set_profile(&mut self, profile: &str) {
        if self.settings.profile == profile || !matches!(profile, "official" | "larp-amd") {
            return;
        }
        if self.settings.is_fork() {
            self.settings.dir_fork = self.install_dir.to_string_lossy().to_string();
        } else {
            self.settings.dir_official = self.install_dir.to_string_lossy().to_string();
        }
        self.settings.profile = profile.to_string();
        self.settings.install_version.clear();
        self.install_dir = if profile == "larp-amd" {
            if self.settings.dir_fork.is_empty() {
                detect::default_fork_dir()
            } else {
                PathBuf::from(&self.settings.dir_fork)
            }
        } else if self.settings.dir_official.is_empty() {
            larp_launcher_win_core::settings::default_install_dir()
        } else {
            PathBuf::from(&self.settings.dir_official)
        };
        self.settings.dir = self.install_dir.to_string_lossy().to_string();
        self.update_rx = None;
        self.releases.clear();
        self.release = None;
        self.update_error = None;
        self.update_applied = false;
        self.refresh();
        self.refresh_nv();
        self.check_updates();
        self.save_now();
        self.say(
            if profile == "larp-amd" {
                "perfil larp-amd: paquetes del fork AMD, en su propia carpeta"
            } else {
                "perfil oficial: paquetes de larp"
            },
            false,
        );
    }

    pub(crate) fn choose_zip(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Elegir ZIP de larp")
            .add_filter("ZIP", &["zip"])
            .pick_file()
        else {
            return;
        };
        self.install_from_zip(path);
    }

    fn game_is_closed(&mut self) -> bool {
        if detect::game_running() {
            self.say(
                i18n::tr("cierra el título antes de cambiar la instalación"),
                true,
            );
            return false;
        }
        true
    }

    pub(crate) fn install_full(&mut self) {
        if !self.game_is_closed() {
            return;
        }
        if self.game.is_none() {
            self.say("elige primero la ejecutable del título", true);
            return;
        }
        self.save_now();
        let dir = self.install_dir.clone();
        let game = self.game.as_ref().map(|g| g.dir.clone());
        let settings = self.settings.clone();
        let fork = settings.is_fork();
        let channel = self.channel();
        let target = self.settings.install_version.trim().to_string();
        let chosen = self.selected_install();
        let previous = self.version.clone();
        let previous_channel = self.installed_channel;
        let job = Job::spawn_task(i18n::tr("Instalando larp"), move |sink| {
            let release = match chosen {
                Some(release) => release,
                None => {
                    let fetched = if fork {
                        if target.is_empty() {
                            release::latest_larp_amd(settings.include_fork_tests)
                        } else {
                            release::find_larp_amd(&target, settings.include_fork_tests)
                        }
                    } else if target.is_empty() {
                        release::latest(channel, false)
                    } else {
                        release::find(channel, &target, false)
                    };
                    match fetched {
                        Ok(release) => release,
                        Err(err) => {
                            sink.log(&format!("no pude encontrar el paquete: {err:#}"));
                            return false;
                        }
                    }
                }
            };
            sink.log(&format!(
                "instalando {} · {}",
                release.label(),
                release.full.name
            ));
            sink.stage("descargar");
            let download = crate::job::ScopedSink::new(sink.clone(), 0.0, 0.78);
            let zip = match install::download_asset(&release.full, &download) {
                Ok(zip) => zip,
                Err(err) => {
                    sink.log(&format!("{err:#}"));
                    return false;
                }
            };
            if sink.cancelled() {
                sink.log("cancelado");
                return false;
            }
            sink.stage("instalar");
            let install_sink = crate::job::ScopedSink::new(sink.clone(), 0.78, 1.0);
            if let Err(err) = install::install_package(&zip, &dir, true, &install_sink) {
                sink.log(&format!("{err:#}"));
                return false;
            }
            if fork {
                if let Err(err) = install::write_launcher_state(&dir, "larp-amd", &release.version)
                {
                    sink.log(&format!("no pude anotar la versión: {err}"));
                }
            } else {
                let got = release::installed_version(&dir);
                let got_channel = release::installed_channel(&dir);
                if got.as_deref() != Some(release.version.as_str())
                    || got_channel != Some(release.channel)
                {
                    sink.log(&format!(
                        "aviso: se instaló v{} ({:?}) pero se esperaba {} ({})",
                        got.clone().unwrap_or_else(|| "?".into()),
                        got_channel,
                        release.version,
                        release.channel
                    ));
                }
                let _ = install::write_launcher_state(&dir, "official", &release.version);
                if settings.clear_cache_on_switch
                    && (previous.as_deref() != got.as_deref() || previous_channel != got_channel)
                {
                    sink.stage("limpiar caché");
                    sink.log("limpiando la caché porque cambia la versión o el canal");
                    if let Err(err) = install::clear_cache(&dir, &sink) {
                        sink.log(&format!("no pude limpiar la caché: {err:#}"));
                    }
                }
            }
            sink.stage("configurar");
            settings.apply_options(&dir);
            if let Some(game) = &game {
                if let Err(err) = install::write_game_dir(&dir, game) {
                    sink.log(&format!("no pude escribir game-dir.txt: {err}"));
                }
            }
            sink.stage("listo");
            sink.progress(Some(1.0));
            sink.log(&format!("instalación completada: {}", release.label()));
            true
        });
        self.start_job(job, JobKind::Install);
        if self.screen == Screen::Ajustes {
            self.go(Screen::Inicio);
        }
    }

    pub(crate) fn update_now(&mut self) {
        if !self.game_is_closed() {
            return;
        }
        if !self.installed || self.version.is_none() {
            self.install_full();
            return;
        }
        self.save_now();
        let dir = self.install_dir.clone();
        let game = self.game.as_ref().map(|g| g.dir.clone());
        let settings = self.settings.clone();
        let fork = settings.is_fork();
        let channel = self.channel();
        let previous = self.version.clone();
        let previous_channel = self.installed_channel;
        let job = Job::spawn_task(i18n::tr("Actualizando larp"), move |sink| {
            let release = if fork {
                release::latest_larp_amd(settings.include_fork_tests)
            } else {
                release::latest(channel, false)
            };
            let release = match release {
                Ok(release) => release,
                Err(err) => {
                    sink.log(&format!("no pude consultar GitHub: {err:#}"));
                    return false;
                }
            };
            let update = if fork { None } else { release.update.clone() };
            let asset = update.clone().unwrap_or_else(|| release.full.clone());
            sink.log(&format!(
                "actualizando a {} · {}",
                release.label(),
                asset.name
            ));
            sink.stage("descargar");
            let download = crate::job::ScopedSink::new(sink.clone(), 0.0, 0.78);
            let zip = match install::download_asset(&asset, &download) {
                Ok(zip) => zip,
                Err(err) => {
                    sink.log(&format!("{err:#}"));
                    return false;
                }
            };
            if sink.cancelled() {
                sink.log("cancelado");
                return false;
            }
            sink.stage("instalar");
            let install_sink = crate::job::ScopedSink::new(sink.clone(), 0.78, 1.0);
            if let Err(err) = install::install_package(&zip, &dir, true, &install_sink) {
                sink.log(&format!("{err:#}"));
                return false;
            }
            if fork {
                let _ = install::write_launcher_state(&dir, "larp-amd", &release.version);
            } else {
                let got = release::installed_version(&dir);
                let got_channel = release::installed_channel(&dir);
                let _ = install::write_launcher_state(&dir, "official", &release.version);
                if settings.clear_cache_on_switch
                    && (previous.as_deref() != got.as_deref() || previous_channel != got_channel)
                {
                    sink.stage("limpiar caché");
                    sink.log("limpiando la caché porque cambia la versión o el canal");
                    if let Err(err) = install::clear_cache(&dir, &sink) {
                        sink.log(&format!("no pude limpiar la caché: {err:#}"));
                    }
                }
            }
            sink.stage("configurar");
            settings.apply_options(&dir);
            if let Some(game) = &game {
                let _ = install::write_game_dir(&dir, game);
            }
            sink.stage("listo");
            sink.progress(Some(1.0));
            sink.log(&format!("actualización completada: {}", release.label()));
            true
        });
        self.start_job(job, JobKind::Update);
        if self.screen == Screen::Ajustes {
            self.go(Screen::Inicio);
        }
    }

    pub(crate) fn install_from_zip(&mut self, path: PathBuf) {
        if !self.game_is_closed() {
            return;
        }
        self.save_now();
        let dir = self.install_dir.clone();
        let game = self.game.as_ref().map(|g| g.dir.clone());
        let settings = self.settings.clone();
        let previous = self.version.clone();
        let previous_channel = self.installed_channel;
        let job = Job::spawn_task(i18n::tr("Instalando desde ZIP"), move |sink| {
            let full = install::is_full_zip(&path);
            sink.log(if full {
                "ZIP completo (FULL)"
            } else {
                "ZIP de actualización (UPDATE)"
            });
            sink.stage("instalar");
            let install_sink = crate::job::ScopedSink::new(sink.clone(), 0.0, 0.95);
            if let Err(err) = install::install_package(&path, &dir, full, &install_sink) {
                sink.log(&format!("{err:#}"));
                return false;
            }
            let got = release::installed_version(&dir);
            let got_channel = release::installed_channel(&dir);
            if settings.clear_cache_on_switch
                && (previous.as_deref() != got.as_deref() || previous_channel != got_channel)
            {
                sink.stage("limpiar caché");
                sink.log("limpiando la caché porque cambia la versión o el canal");
                if let Err(err) = install::clear_cache(&dir, &sink) {
                    sink.log(&format!("no pude limpiar la caché: {err:#}"));
                }
            }
            let got = release::installed_version(&dir).unwrap_or_default();
            let profile = if settings.is_fork() {
                "larp-amd"
            } else {
                "official"
            };
            let _ = install::write_launcher_state(&dir, profile, &got);
            sink.stage("configurar");
            settings.apply_options(&dir);
            if let Some(game) = &game {
                let _ = install::write_game_dir(&dir, game);
            }
            sink.stage("listo");
            sink.progress(Some(1.0));
            true
        });
        self.start_job(job, JobKind::Install);
        if self.screen == Screen::Ajustes {
            self.go(Screen::Inicio);
        }
    }

    // ------------------------------------------------------ menú de mods

    /// `true` si el menú de mods (Z-ROX) está instalado.
    pub(crate) fn mod_menu_installed(&self) -> bool {
        modmenu::is_installed(&self.install_dir)
    }

    /// Carpeta donde vive el menú de mods.
    pub(crate) fn mod_menu_dir(&self) -> PathBuf {
        modmenu::dir(&self.install_dir)
    }

    /// Instala o actualiza el menú de mods y guarda la tecla junto al título.
    pub(crate) fn install_mod_menu(&mut self) {
        match modmenu::install(&self.install_dir, &LogSink) {
            Ok(()) => {
                self.say(i18n::tr("menú de mods instalado"), false);
                self.write_mod_menu_key();
            }
            Err(err) => self.say(
                i18n::tr_args("no pude instalar el menú de mods: {}", &[&format!("{err}")]),
                true,
            ),
        }
    }

    /// Borra el menú de mods de la instalación.
    pub(crate) fn uninstall_mod_menu(&mut self) {
        match modmenu::uninstall(&self.install_dir) {
            Ok(()) => self.say(i18n::tr("menú de mods eliminado"), false),
            Err(err) => self.say(
                i18n::tr_args("no pude eliminar el menú de mods: {}", &[&format!("{err}")]),
                true,
            ),
        }
    }

    /// Abre la carpeta del menú de mods.
    pub(crate) fn open_mod_menu_dir(&mut self) {
        let dir = self.mod_menu_dir();
        if let Err(err) = detect::open_path(&dir) {
            self.say(format!("no pude abrir {}: {err}", dir.display()), true);
        }
    }

    /// Guarda la tecla del menú en `zrox.toml`, junto al ejecutable del título.
    pub(crate) fn write_mod_menu_key(&mut self) {
        let Some(game) = &self.game else {
            return;
        };
        let key = if self.settings.mod_menu_key.trim().is_empty() {
            modmenu::DEFAULT_KEY
        } else {
            self.settings.mod_menu_key.trim()
        };
        if let Err(err) = modmenu::write_menu_config(&game.dir, key) {
            self.say(
                i18n::tr_args(
                    "no pude escribir {} junto al título: {}",
                    &[&modmenu::CONFIG_FILE.to_string(), &format!("{err}")],
                ),
                true,
            );
        }
    }

    /// Lanza el puente del mando y `Z-ROX.exe` cuando el título ya está en
    /// marcha. El puente publica la página que Z-ROX espera del host para que
    /// el menú siga leyendo el mando al abrirse; Z-ROX espera al juego y lo
    /// inyecta solo.
    pub(crate) fn launch_mod_menu(&mut self) {
        if !self.settings.mod_menu || !self.mod_menu_installed() {
            return;
        }
        let Some(game) = self.game.clone() else {
            return;
        };
        let install_dir = self.install_dir.clone();
        let game_dir = game.dir.clone();
        std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(180);
            while Instant::now() < deadline && !detect::game_running() {
                std::thread::sleep(Duration::from_millis(500));
            }
            if !detect::game_running() {
                // El título no llegó a arrancar; no dejes procesos sueltos.
                return;
            }
            std::thread::sleep(Duration::from_secs(2));
            if let Err(err) = modmenu::ensure_pad(&install_dir) {
                crate::job::append_log(
                    "Menú de mods",
                    &format!("no pude instalar el puente del mando: {err}"),
                );
            }
            if let Err(err) = modmenu::spawn_pad(&install_dir) {
                crate::job::append_log(
                    "Menú de mods",
                    &format!("no pude lanzar el puente del mando: {err}"),
                );
            }
            std::thread::sleep(Duration::from_millis(300));
            if let Err(err) = modmenu::spawn(&install_dir, &game_dir) {
                crate::job::append_log(
                    "Menú de mods",
                    &format!("no pude lanzar Z-ROX: {err}"),
                );
            }
        });
    }

    pub(crate) fn play(&mut self) {
        let Some(game) = self.game.clone() else {
            self.say("elige primero la ejecutable del título", true);
            self.go(Screen::Inicio);
            return;
        };
        if !self.installed {
            self.say("todavía no está instalado: usa Instalar", true);
            return;
        }
        if detect::game_running() {
            self.say("el título ya está en marcha", true);
            return;
        }
        self.save_now();
        let mod_menu_on = self.settings.mod_menu && self.mod_menu_installed();
        let script = match launch::write_launch_script(&self.install_dir, &game.exe, &self.settings)
        {
            Ok(script) => script,
            Err(err) => {
                self.say(format!("no pude preparar el lanzamiento: {err:#}"), true);
                return;
            }
        };
        let _ = launch::write_shortcut(&self.install_dir);
        if self.settings.close_on_play {
            match launch::spawn_detached(&script, &self.install_dir) {
                Ok(_) => {
                    self.launch_mod_menu();
                    if mod_menu_on {
                        // El hilo que espera a `larp.exe` para arrancar el
                        // puente y Z-ROX moriría si el lanzador se cierra.
                        self.say(
                            "título lanzado; el lanzador sigue abierto hasta que arranque el menú de mods",
                            false,
                        );
                    } else {
                        self.say(
                            "título lanzado; el lanzador se cerrará y la partida seguirá",
                            false,
                        );
                        self.close_at = Some(Instant::now() + Duration::from_millis(1500));
                    }
                }
                Err(err) => self.say(format!("no pude lanzar el título: {err}"), true),
            }
        } else {
            let args = launch::launch_args(&script);
            match Job::spawn(
                &self.install_dir,
                "powershell.exe",
                &args,
                &[],
                i18n::tr("Jugando"),
            ) {
                Ok(job) => {
                    self.start_job(job, JobKind::Play);
                    self.launch_mod_menu();
                    self.say(
                        "título lanzado; la ventana tarda un poco. F10 abre los ajustes.",
                        false,
                    );
                }
                Err(err) => self.say(format!("no pude lanzar el título: {err}"), true),
            }
        }
    }

    // NVIDIA

    pub(crate) fn nv_apply(&mut self, mb: u16) {
        if !self.game_is_closed() {
            return;
        }
        let exe = self.install_dir.join("bin/larp.exe");
        if !exe.is_file() {
            self.say("instala larp primero", true);
            return;
        }
        let _ = self.settings.save();
        let job = Job::spawn_task(i18n::tr("Perfil de shaders NVIDIA"), move |sink| {
            sink.stage("elevar");
            sink.log(&format!("aplicando shader heap de {mb} MB (UAC)…"));
            match detect::apply_nv_profile(&exe, mb) {
                Ok(()) => {
                    sink.log("perfil aplicado");
                    true
                }
                Err(err) => {
                    sink.log(&err);
                    false
                }
            }
        });
        self.start_job(job, JobKind::Nv);
    }

    pub(crate) fn nv_remove(&mut self) {
        if !self.game_is_closed() {
            return;
        }
        let exe = self.install_dir.join("bin/larp.exe");
        if !exe.is_file() {
            self.say("instala larp primero", true);
            return;
        }
        let job = Job::spawn_task(i18n::tr("Quitar perfil NVIDIA"), move |sink| {
            sink.log("quitando el perfil de shaders (UAC)…");
            match detect::remove_nv_profile(&exe) {
                Ok(()) => true,
                Err(err) => {
                    sink.log(&err);
                    false
                }
            }
        });
        self.start_job(job, JobKind::Nv);
    }

    pub(crate) fn nv_check(&mut self) {
        let exe = self.install_dir.join("bin/larp.exe");
        if !exe.is_file() {
            self.say("instala larp primero", true);
            return;
        }
        let job = Job::spawn_task(i18n::tr("Comprobar perfil NVIDIA"), move |sink| {
            let text = detect::nv_profile_status(&exe);
            sink.log(&text);
            true
        });
        self.start_job(job, JobKind::Nv);
    }

    // Mantenimiento

    pub(crate) fn clear_cache(&mut self) {
        if !self.game_is_closed() {
            return;
        }
        let dir = self.install_dir.clone();
        let job = Job::spawn_task(i18n::tr("Limpiar caché de shaders"), move |sink| {
            match install::clear_cache(&dir, &sink) {
                Ok(n) => {
                    sink.log(&format!("{n} carpetas borradas"));
                    true
                }
                Err(err) => {
                    sink.log(&format!("{err:#}"));
                    false
                }
            }
        });
        self.start_job(job, JobKind::Cache);
    }

    pub(crate) fn export_saves(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Exportar partidas")
            .set_file_name("larp-saves.zip")
            .add_filter("ZIP", &["zip"])
            .save_file()
        else {
            return;
        };
        let mut path = path;
        if path.extension().is_none() {
            path.set_extension("zip");
        }
        let dir = self.install_dir.clone();
        let job =
            Job::spawn_task(
                i18n::tr("Exportar partidas"),
                move |sink| match install::export_saves(&dir, &path, &sink) {
                    Ok(n) => {
                        sink.log(&format!("{n} archivos exportados"));
                        true
                    }
                    Err(err) => {
                        sink.log(&format!("{err:#}"));
                        false
                    }
                },
            );
        self.start_job(job, JobKind::Export);
    }

    pub(crate) fn edit_controls(&mut self) {
        match install::ensure_controls(&self.install_dir) {
            Ok(path) => {
                if let Err(err) = detect::open_editor(&path) {
                    self.say(format!("no pude abrir {}: {err}", path.display()), true);
                }
            }
            Err(err) => self.say(format!("no pude crear controls.ini: {err:#}"), true),
        }
    }

    pub(crate) fn open_path(&mut self, path: &Path) {
        if let Err(err) = detect::open_path(path) {
            self.say(format!("no pude abrir {}: {err}", path.display()), true);
        }
    }

    // Actualizaciones

    pub(crate) fn check_updates(&mut self) {
        if self.update_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let channel = self.channel();
        let fork = self.is_fork();
        let include_tests = self.settings.include_fork_tests;
        std::thread::spawn(move || {
            let list = if fork {
                release::list_larp_amd(include_tests)
            } else {
                release::list(channel, false)
            };
            let _ = tx.send(list.map_err(|e| format!("{e:#}")));
        });
        self.update_rx = Some(rx);
        self.update_checked = true;
    }

    fn poll_updates(&mut self) {
        let Some(rx) = &self.update_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(releases)) => {
                self.release = releases.first().cloned();
                self.releases = releases;
                if !self.settings.install_version.trim().is_empty()
                    && self.selected_install().is_none()
                {
                    self.settings.install_version.clear();
                    let _ = self.settings.save();
                }
                self.update_rx = None;
                self.update_error = if release::used_cached_releases() {
                    Some(
                        "GitHub no respondió; se muestra la lista guardada. Pulsa Actualizar lista para reintentar."
                            .into(),
                    )
                } else {
                    None
                };
            }
            Ok(Err(err)) => {
                self.update_rx = None;
                self.update_error = Some(err);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.update_rx = None,
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
        if self.settings.auto_update
            && !self.update_applied
            && !self.busy()
            && self.settings.install_version.trim().is_empty()
            && self.update_available()
            && !detect::game_running()
        {
            self.update_applied = true;
            self.update_now();
        }
    }

    fn poll_job(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else {
            return;
        };
        if job.is_running() {
            ctx.request_repaint_after(Duration::from_millis(250));
            return;
        }
        if self.job_reported {
            return;
        }
        self.job_reported = true;
        let ok = job.finished_ok().unwrap_or(false);
        let title = job.title.clone();
        let kind = self.job_kind;
        if ok {
            self.say(format!("{title}: terminado"), false);
        } else {
            self.last_failed = true;
            self.say(format!("{title}: terminó con errores"), true);
        }
        self.refresh();
        self.refresh_nv();
        if !ok {
            return;
        }
        match kind {
            JobKind::Install | JobKind::Update => {
                self.check_updates();
            }
            JobKind::Nv | JobKind::Cache => {
                self.refresh_nv();
            }
            _ => {}
        }
    }

    // Pintado

    fn header(&mut self, ctx: &egui::Context) {
        let compact = ctx.screen_rect().width() < 860.0;
        egui::TopBottomPanel::top("cabecera")
            .show_separator_line(false)
            .frame(widgets::panel_frame(
                egui::Color32::TRANSPARENT,
                egui::Margin {
                    left: 28,
                    right: 20,
                    top: 16,
                    bottom: 6,
                },
            ))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    widgets::wordmark(ui);
                    if self.busy() {
                        ui.add_space(8.0);
                        ui.add(egui::Spinner::new().size(12.0).color(theme::ACCENT_HOVER));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let mut go = None;
                        for screen in [
                            Screen::Ajustes,
                            Screen::Registro,
                            Screen::Mantenimiento,
                            Screen::Inicio,
                        ] {
                            let selected = self.screen == screen;
                            let mut response =
                                widgets::tab(ui, selected, screen.icon(), screen.label(), compact);
                            if compact {
                                response = response.on_hover_text(screen.label());
                            }
                            if response.clicked() {
                                go = Some(screen);
                            }
                        }
                        if let Some(screen) = go {
                            self.go(screen);
                        }
                    });
                });
            });
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else {
            return;
        };
        if matches!(self.screen, Screen::Inicio | Screen::Mantenimiento) || !job.is_running() {
            return;
        }
        let title = job.title.clone();
        let progress = job.progress();
        let mut open = false;
        egui::TopBottomPanel::bottom("estado")
            .show_separator_line(false)
            .frame(widgets::panel_frame(
                egui::Color32::TRANSPARENT,
                egui::Margin::symmetric(28, 12),
            ))
            .show(ctx, |ui| {
                widgets::glass_with(ui, theme::GLASS, theme::STROKE, 12, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(14.0).color(theme::ACCENT_HOVER));
                        ui.label(theme::mid(&title, theme::NOTE + 0.5).color(theme::TEXT));
                        if let Some(p) = progress {
                            ui.label(
                                egui::RichText::new(format!("{:.0} %", p * 100.0))
                                    .size(theme::NOTE)
                                    .color(theme::FAINT),
                            );
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::text_link(ui, "Ver el progreso").clicked() {
                                open = true;
                            }
                        });
                    });
                });
            });
        if open {
            self.go(Screen::Inicio);
        }
    }

    fn toasts(&self, ctx: &egui::Context) {
        if self.toasts.is_empty() {
            return;
        }
        egui::Area::new(egui::Id::new("avisos"))
            .anchor(Align2::RIGHT_BOTTOM, egui::vec2(-24.0, -24.0))
            .interactable(false)
            .show(ctx, |ui| {
                for toast in &self.toasts {
                    let color = if toast.error { theme::FAIL } else { theme::OK };
                    egui::Frame::new()
                        .fill(theme::POPUP)
                        .stroke(egui::Stroke::new(1.0_f32, theme::STROKE))
                        .corner_radius(egui::CornerRadius::same(16))
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .shadow(theme::shadow(8, 22, 160))
                        .show(ui, |ui| {
                            ui.set_max_width(380.0);
                            ui.horizontal_top(|ui| {
                                ui.label(
                                    theme::icon(
                                        if toast.error {
                                            theme::ICON_ERROR
                                        } else {
                                            theme::ICON_CHECK
                                        },
                                        16.0,
                                    )
                                    .color(color),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&toast.text)
                                            .size(theme::NOTE + 0.5)
                                            .color(theme::TEXT),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                    ui.add_space(8.0);
                }
            });
    }
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.save_due.take().is_some() {
            self.save_now();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_updates();
        if self.update_rx.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        let mood = self.mood();
        if matches!(mood, widgets::Mood::Busy { .. }) {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        widgets::backdrop(
            &ctx.layer_painter(egui::LayerId::background()),
            ctx.screen_rect(),
            mood,
            ctx.input(|i| i.time),
        );

        self.poll_job(ctx);

        if self.last_geometry.elapsed() > Duration::from_secs(2) {
            self.last_geometry = Instant::now();
            let size = ctx
                .input(|i| i.viewport().inner_rect)
                .map(|r| r.size())
                .unwrap_or_else(|| ctx.screen_rect().size());
            let (w, h) = (size.x, size.y);
            if (w - self.settings.win_w).abs() > 1.0 || (h - self.settings.win_h).abs() > 1.0 {
                self.settings.win_w = w;
                self.settings.win_h = h;
                if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
                    self.settings.win_x = outer.min.x;
                    self.settings.win_y = outer.min.y;
                }
                let _ = self.settings.save();
            }
        }

        if !self.toasts.is_empty() {
            let life = |t: &Toast| {
                if t.error {
                    Duration::from_secs(10)
                } else {
                    Duration::from_secs(5)
                }
            };
            let now = Instant::now();
            self.toasts.retain(|t| now.duration_since(t.at) < life(t));
            if let Some(next) = self.toasts.iter().map(|t| t.at + life(t)).min() {
                ctx.request_repaint_after(next.saturating_duration_since(now));
            }
        }

        if let Some(due) = self.save_due {
            if Instant::now() >= due {
                self.save_due = None;
                self.save_now();
            } else {
                ctx.request_repaint_after(due - Instant::now());
            }
        }

        self.header(ctx);
        self.status_bar(ctx);

        if let Some(at) = self.close_at {
            if Instant::now() >= at {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                ctx.request_repaint_after(Duration::from_millis(150));
            }
        }

        egui::CentralPanel::default()
            .frame(widgets::panel_frame(
                egui::Color32::TRANSPARENT,
                egui::Margin {
                    left: 0,
                    right: 0,
                    top: 8,
                    bottom: 16,
                },
            ))
            .show(ctx, |ui| match self.screen {
                Screen::Inicio | Screen::Ajustes => {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            widgets::centered(ui, 780.0, |ui| match self.screen {
                                Screen::Inicio => self.screen_inicio(ui),
                                _ => self.screen_ajustes(ui),
                            });
                            ui.add_space(24.0);
                        });
                }
                Screen::Mantenimiento => {
                    widgets::centered(ui, 1040.0, |ui| self.screen_mantenimiento(ui));
                }
                Screen::Registro => {
                    widgets::centered(ui, 1040.0, |ui| self.screen_registro(ui));
                }
            });

        self.toasts(ctx);
    }
}

/// Arranca la ventana con el tema aplicado.
pub fn run(install_dir: PathBuf) -> eframe::Result {
    let settings = Settings::load();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(if settings.win_w >= 900.0 && settings.win_h >= 560.0 {
            [settings.win_w, settings.win_h]
        } else {
            [1080.0, 740.0]
        })
        .with_min_inner_size([900.0, 560.0])
        .with_title("Larp Launcher");
    if let Some(icon) = icon_data() {
        viewport = viewport.with_icon(icon);
    }
    if settings.win_x != 0.0 || settings.win_y != 0.0 {
        viewport = viewport.with_position([settings.win_x, settings.win_y]);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let zoom = settings.zoom.clamp(0.85, 1.4);
    eframe::run_native(
        "Larp Launcher",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            let app = App::new(install_dir);
            cc.egui_ctx.set_zoom_factor(zoom);
            Ok(Box::new(app))
        }),
    )
}

fn icon_data() -> Option<egui::IconData> {
    // 64x64 RGBA generado desde el icono del proyecto.
    const W: u32 = 64;
    const H: u32 = 64;
    let bytes = include_bytes!("../../assets/icon64.rgba");
    (bytes.len() == (W * H * 4) as usize).then(|| egui::IconData {
        rgba: bytes.to_vec(),
        width: W,
        height: H,
    })
}
