//! Estado de la aplicación, cabecera, trabajos y arranque de la ventana.

mod ajustes;
mod inicio;
mod mantenimiento;
mod registro;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, RichText};

use larp_launcher_core::config::Config;
use larp_launcher_core::detect::{self, GameInfo, Gpu, Proton, Tools};
use larp_launcher_core::envfile::EnvFile;
use larp_launcher_core::i18n;
use larp_launcher_core::install::{self, SetupStatus};
use larp_launcher_core::{modmenu, options::OptionsIni};
use larp_launcher_core::release::{self, Release};
use larp_launcher_core::settings::Settings;
use larp_launcher_core::{detect::LarpDirs, runner, Sink};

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
    Setup,
    Play,
    Deps,
    Check,
    Export,
    ClearCache,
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
    pub env_path: PathBuf,
    pub env: EnvFile,
    pub cfg: Config,
    pub console: String,
    pub game: Option<GameInfo>,
    pub gpu: Gpu,
    pub memory: detect::Memory,
    pub distro: detect::Distro,
    pub tools: Tools,
    pub protons: Vec<Proton>,
    pub proton_auto: Option<Proton>,
    pub dirs: LarpDirs,
    pub options: OptionsIni,
    pub installed: bool,
    pub version: Option<String>,
    pub prepared: bool,
    pub d3dcompiler: bool,
    pub setup: SetupStatus,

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

/// Acorta las rutas bajo `$HOME` a `~/...`.
pub(crate) fn pretty_path(path: &Path) -> String {
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        if let Ok(rest) = path.strip_prefix(&home) {
            if rest.as_os_str().is_empty() {
                return "~".into();
            }
            return format!("~/{}", rest.display());
        }
    }
    path.display().to_string()
}

impl App {
    pub fn new(install_dir: PathBuf) -> Self {
        let settings = Settings::load();
        let lang = std::env::var("LARP_LAUNCHER_LANG")
            .ok()
            .map(|code| i18n::from_code(&code))
            .unwrap_or_else(|| i18n::from_code(&settings.lang));
        i18n::set(lang);

        let env_path = std::env::var_os("LARP_LINUX_CONFIG")
            .map(PathBuf::from)
            .unwrap_or_else(larp_launcher_core::envfile::default_path);
        let env = EnvFile::load(&env_path);
        let options = OptionsIni::load(&install_dir.join("options.ini"));
        let gpu = detect::gpu();
        let memory = detect::memory();
        let distro = detect::distro();
        let tools = detect::tools();
        let protons = detect::protons();
        let proton_auto = protons.first().cloned();

        let game_from_env = env
            .get("LARP_GAME_EXE")
            .filter(|v| !v.trim().is_empty())
            .and_then(|value| detect::validate_game(Path::new(&value)).ok());
        let found_game = game_from_env;

        let mut cfg = Config::load(&env, &options, found_game.as_ref().map(|g| g.exe.as_path()));
        if let Some(game) = &found_game {
            cfg.game_exe = game.exe.to_string_lossy().to_string();
            cfg.game_dir = game.dir.to_string_lossy().to_string();
        }

        let console = if settings.console == "series-s" || settings.console == "series-x" {
            settings.console.clone()
        } else {
            larp_launcher_core::config::default_console(&gpu).to_string()
        };
        let screen = std::env::var("LARP_LAUNCHER_SCREEN")
            .ok()
            .and_then(|code| Screen::from_code(&code))
            .or_else(|| Screen::from_code(&settings.screen))
            .unwrap_or(Screen::Inicio);

        let mut app = Self {
            screen,
            settings,
            install_dir,
            env_path,
            env,
            cfg,
            console,
            game: found_game,
            gpu,
            memory,
            distro,
            tools,
            protons,
            proton_auto,
            dirs: detect::larp_dirs(&EnvFile::default()),
            options,
            installed: false,
            version: None,
            prepared: false,
            d3dcompiler: false,
            setup: SetupStatus::default(),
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
        if app.settings.dir.is_empty() {
            app.settings.dir = app.install_dir.to_string_lossy().to_string();
        }
        app.refresh();
        if app.installed {
            app.setup = install::setup_check(&app.install_dir);
        }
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

    pub(crate) fn refresh(&mut self) {
        self.gpu = detect::gpu();
        self.memory = detect::memory();
        self.distro = detect::distro();
        self.tools = detect::tools();
        self.protons = detect::protons();
        self.proton_auto = self.protons.first().cloned();
        self.dirs = detect::larp_dirs(&self.env);
        self.options = OptionsIni::load(&self.install_dir.join("options.ini"));
        self.installed = detect::is_install(&self.install_dir);
        self.version = if self.is_fork() {
            detect::launcher_state(&self.install_dir)
                .map(|(_, version)| version)
                .filter(|version| !version.is_empty())
        } else {
            release::installed_version(&self.install_dir)
        };
        self.prepared = detect::prefix_ready(&self.dirs);
        self.d3dcompiler = detect::native_d3dcompiler(&self.dirs);
        self.game = if self.cfg.game_exe.trim().is_empty() {
            None
        } else {
            detect::validate_game(Path::new(&self.cfg.game_exe)).ok()
        };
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
        } else if self.installed && self.prepared {
            widgets::Mood::Ready
        } else {
            widgets::Mood::Pending
        }
    }

    pub(crate) fn proton_available(&self) -> bool {
        let chosen = self.cfg.proton.trim();
        (!chosen.is_empty() && Path::new(chosen).join("proton").is_file())
            || self.proton_auto.is_some()
    }

    /// Versión que se usará al instalar o reparar.
    pub(crate) fn selected_install(&self) -> Option<Release> {
        let version = self.settings.install_version.trim();
        if version.is_empty() {
            return self.release.clone();
        }
        self.releases
            .iter()
            .find(|release| {
                release.version.eq_ignore_ascii_case(version)
                    || release
                        .tag
                        .trim_start_matches('v')
                        .eq_ignore_ascii_case(version)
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
                .unwrap_or_else(|| format!("v{}", self.settings.install_version))
        }
    }

    pub(crate) fn update_available(&self) -> bool {
        if self.is_fork() {
            return match (&self.release, &self.version) {
                (Some(release), Some(installed)) => {
                    !release.version.eq_ignore_ascii_case(installed)
                }
                _ => false,
            };
        }
        match (&self.release, &self.version) {
            (Some(release), Some(installed)) => release::is_newer(installed, &release.version),
            _ => false,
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
        self.settings.console = self.console.clone();
        self.settings.lang = i18n::code().to_string();
        self.settings.screen = self.screen.code().to_string();
        let _ = self.settings.save();

        self.cfg
            .apply_to(&mut self.env, &self.install_dir, &self.gpu);
        larp_launcher_core::config::apply_fork(&mut self.env, &self.settings);
        self.cfg.apply_options(&self.install_dir);
        if let Err(err) = self.env.save(&self.env_path) {
            self.say(
                i18n::tr_args("no pude escribir linux.env: {}", &[&format!("{err}")]),
                true,
            );
            return;
        }
        self.dirs = detect::larp_dirs(&self.env);
        self.prepared = detect::prefix_ready(&self.dirs);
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
                self.cfg.game_exe = game.exe.to_string_lossy().to_string();
                self.cfg.game_dir = game.dir.to_string_lossy().to_string();
                self.game = Some(game);
                self.save_now();
                self.say(i18n::tr("ejecutable del título guardado"), false);
            }
            Err(errors) => {
                self.say(
                    i18n::tr_args("no es un ejecutable válido: {}", &[&errors.join(", ")]),
                    true,
                );
            }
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
        self.options = OptionsIni::load(&self.install_dir.join("options.ini"));
        self.say(
            format!("carpeta de instalación: {}", self.install_dir.display()),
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
            std::env::var_os("HOME")
                .map(|h| PathBuf::from(h).join("Larp"))
                .unwrap_or_else(|| PathBuf::from("Larp"))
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
        self.setup = install::setup_check(&self.install_dir);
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

    pub(crate) fn choose_proton(&mut self) {
        let Some(dir) = rfd::FileDialog::new()
            .set_title("Carpeta de Proton (contiene el ejecutable proton)")
            .pick_folder()
        else {
            return;
        };
        match detect::proton_at(&dir) {
            Some(proton) => {
                self.cfg.proton = proton.path.to_string_lossy().to_string();
                self.schedule_save();
            }
            None => self.say("esa carpeta no contiene un Proton válido", true),
        }
    }

    pub(crate) fn choose_dlss_source(&mut self) {
        let Some(dir) = rfd::FileDialog::new()
            .set_title("Carpeta con nvngx_dlss.dll")
            .pick_folder()
        else {
            return;
        };
        self.cfg.dlss_source = dir.to_string_lossy().to_string();
        self.schedule_save();
    }

    pub(crate) fn choose_larp_home(&mut self) {
        let Some(dir) = rfd::FileDialog::new()
            .set_title("Carpeta de datos y partidas")
            .pick_folder()
        else {
            return;
        };
        if dir.starts_with(&self.install_dir) {
            self.say(
                "la carpeta de datos debe estar fuera de la instalación de larp",
                true,
            );
            return;
        }
        self.cfg.larp_home = dir.to_string_lossy().to_string();
        self.schedule_save();
    }

    fn safe_remove_install(&self) -> Result<(), String> {
        let dir = &self.install_dir;
        if !dir.is_absolute() {
            return Err("la carpeta de instalación no es absoluta".into());
        }
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let refuse = dir == Path::new("/")
            || home
                .as_deref()
                .is_some_and(|h| dir == h || h.starts_with(dir));
        if refuse {
            return Err(format!("no voy a borrar {}", dir.display()));
        }
        match std::fs::remove_dir_all(dir) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(format!("no pude borrar {}: {err}", dir.display())),
        }
    }

    pub(crate) fn install_full(&mut self) {
        if !self.game_is_closed() {
            return;
        }
        self.save_now();
        let dir = self.install_dir.clone();
        let env_path = self.env_path.clone();
        let mut env = self.env.clone();
        let cfg = self.cfg.clone();
        let gpu = self.gpu.clone();
        let settings = self.settings.clone();
        let fork = settings.is_fork();
        let target = self.settings.install_version.trim().to_string();
        let chosen = self.selected_install();
        let include_pre = if fork {
            settings.include_fork_tests
        } else {
            settings.include_prerelease
        };
        let previous = self.version.clone();
        let dirs = self.dirs.clone();
        let clear_cache = self.settings.clear_cache_on_switch;
        let job = Job::spawn_task(i18n::tr("Instalando larp"), move |sink| {
            let release = match chosen {
                Some(release) => release,
                None => {
                    let fetched = if fork {
                        if target.is_empty() {
                            release::latest_larp_amd(include_pre)
                        } else {
                            release::find_larp_amd(&target, include_pre)
                        }
                    } else if target.is_empty() {
                        release::latest(include_pre)
                    } else {
                        release::find(&target, include_pre)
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
                "instalando v{} · {}",
                release.version, release.full.name
            ));
            sink.stage("descargar");
            let download_sink = crate::job::ScopedSink::new(sink.clone(), 0.0, 0.70);
            let zip = match install::download_asset(&release.full, &download_sink) {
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
            let install_sink = crate::job::ScopedSink::new(sink.clone(), 0.70, 0.86);
            if let Err(err) = install::install_package(&zip, &dir, &install_sink) {
                sink.log(&format!("{err:#}"));
                return false;
            }
            if fork {
                sink.stage("runner Linux/Proton");
                match release::linux_runner(include_pre)
                    .and_then(|asset| install::download_asset(&asset, &sink))
                    .and_then(|runner| install::overlay_linux_runner(&runner, &dir, &sink))
                {
                    Ok(_) => {}
                    Err(err) => {
                        sink.log(&format!("no pude añadir el runner oficial: {err:#}"));
                        return false;
                    }
                }
                let _ = install::write_launcher_state(&dir, "larp-amd", &release.version);
            } else {
                let got = release::installed_version(&dir);
                if got.as_deref() != Some(release.version.as_str()) {
                    sink.log(&i18n::tr_args(
                        "aviso: se instaló v{} pero se esperaba v{}",
                        &[&got.clone().unwrap_or_else(|| "?".into()), &release.version],
                    ));
                }
                let _ = install::write_launcher_state(&dir, "official", &release.version);
                if clear_cache && previous.as_deref() != got.as_deref() {
                    sink.stage("limpiar caché");
                    sink.log(i18n::tr(
                        "limpiando la caché de shaders porque cambia la versión",
                    ));
                    if let Err(err) = install::clear_cache(&dirs, &sink) {
                        sink.log(&format!("no pude limpiar la caché: {err:#}"));
                    }
                }
            }
            sink.stage("configurar");
            cfg.apply_to(&mut env, &dir, &gpu);
            larp_launcher_core::config::apply_fork(&mut env, &settings);
            cfg.apply_options(&dir);
            if let Err(err) = env.save(&env_path) {
                sink.log(&format!("no pude escribir {}: {err}", env_path.display()));
            }
            sink.stage("listo");
            sink.progress(Some(1.0));
            sink.log(&format!("instalación completada: v{}", release.version));
            true
        });
        self.start_job(job, JobKind::Install);
        if self.screen == Screen::Ajustes {
            self.go(Screen::Inicio);
        }
    }

    fn game_is_closed(&mut self) -> bool {
        if runner::game_running() {
            self.say(
                i18n::tr("cierra el título antes de cambiar la instalación"),
                true,
            );
            return false;
        }
        true
    }

    pub(crate) fn install_from_zip(&mut self) {
        if !self.game_is_closed() {
            return;
        }
        let Some(path) = rfd::FileDialog::new()
            .set_title("Elegir ZIP de larp")
            .add_filter("ZIP", &["zip"])
            .pick_file()
        else {
            return;
        };
        self.save_now();
        let dir = self.install_dir.clone();
        let env_path = self.env_path.clone();
        let mut env = self.env.clone();
        let cfg = self.cfg.clone();
        let gpu = self.gpu.clone();
        let settings = self.settings.clone();
        let fork = settings.is_fork();
        let include_pre = if fork {
            settings.include_fork_tests
        } else {
            settings.include_prerelease
        };
        let previous = self.version.clone();
        let dirs = self.dirs.clone();
        let clear_cache = self.settings.clear_cache_on_switch;
        let job = Job::spawn_task(i18n::tr("Instalando desde ZIP"), move |sink| {
            sink.stage("instalar");
            let install_sink = crate::job::ScopedSink::new(sink.clone(), 0.0, 0.85);
            if let Err(err) = install::install_package(&path, &dir, &install_sink) {
                sink.log(&format!("{err:#}"));
                return false;
            }
            if fork {
                sink.stage("runner Linux/Proton");
                match release::linux_runner(include_pre)
                    .and_then(|asset| install::download_asset(&asset, &sink))
                    .and_then(|runner| install::overlay_linux_runner(&runner, &dir, &sink))
                {
                    Ok(_) => {}
                    Err(err) => {
                        sink.log(&format!("no pude añadir el runner oficial: {err:#}"));
                        return false;
                    }
                }
                let got = release::installed_version(&dir).unwrap_or_default();
                let _ = install::write_launcher_state(&dir, "larp-amd", &got);
            } else {
                let got = release::installed_version(&dir);
                let _ = install::write_launcher_state(
                    &dir,
                    "official",
                    &got.clone().unwrap_or_default(),
                );
                if clear_cache && previous.as_deref() != got.as_deref() {
                    sink.stage("limpiar caché");
                    sink.log(i18n::tr(
                        "limpiando la caché de shaders porque cambia la versión",
                    ));
                    if let Err(err) = install::clear_cache(&dirs, &sink) {
                        sink.log(&format!("no pude limpiar la caché: {err:#}"));
                    }
                }
            }
            sink.stage("configurar");
            cfg.apply_to(&mut env, &dir, &gpu);
            larp_launcher_core::config::apply_fork(&mut env, &settings);
            cfg.apply_options(&dir);
            if let Err(err) = env.save(&env_path) {
                sink.log(&format!("no pude escribir {}: {err}", env_path.display()));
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
        let env_path = self.env_path.clone();
        let mut env = self.env.clone();
        let cfg = self.cfg.clone();
        let gpu = self.gpu.clone();
        let settings = self.settings.clone();
        let fork = settings.is_fork();
        let include_pre = if fork {
            settings.include_fork_tests
        } else {
            settings.include_prerelease
        };
        let previous = self.version.clone();
        let dirs = self.dirs.clone();
        let clear_cache = self.settings.clear_cache_on_switch;
        let job = Job::spawn_task(i18n::tr("Actualizando larp"), move |sink| {
            let release = if fork {
                release::latest_larp_amd(include_pre)
            } else {
                release::latest(include_pre)
            };
            let release = match release {
                Ok(release) => release,
                Err(err) => {
                    sink.log(&format!("no pude consultar GitHub: {err:#}"));
                    return false;
                }
            };
            let asset = if fork {
                release.full.clone()
            } else {
                release
                    .update
                    .clone()
                    .unwrap_or_else(|| release.full.clone())
            };
            sink.log(&format!(
                "actualizando a {} · {}",
                release.version, asset.name
            ));
            sink.stage("descargar");
            let download_sink = crate::job::ScopedSink::new(sink.clone(), 0.0, 0.70);
            let zip = match install::download_asset(&asset, &download_sink) {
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
            let install_sink = crate::job::ScopedSink::new(sink.clone(), 0.70, 0.86);
            if let Err(err) = install::install_package(&zip, &dir, &install_sink) {
                sink.log(&format!("{err:#}"));
                return false;
            }
            if fork {
                sink.stage("runner Linux/Proton");
                match release::linux_runner(include_pre)
                    .and_then(|asset| install::download_asset(&asset, &sink))
                    .and_then(|runner| install::overlay_linux_runner(&runner, &dir, &sink))
                {
                    Ok(_) => {}
                    Err(err) => {
                        sink.log(&format!("no pude añadir el runner oficial: {err:#}"));
                        return false;
                    }
                }
                let _ = install::write_launcher_state(&dir, "larp-amd", &release.version);
            } else {
                let got = release::installed_version(&dir);
                if got.as_deref() != Some(release.version.as_str()) {
                    sink.log(&i18n::tr_args(
                        "aviso: se instaló v{} pero se esperaba v{}",
                        &[&got.clone().unwrap_or_else(|| "?".into()), &release.version],
                    ));
                }
                let _ = install::write_launcher_state(&dir, "official", &release.version);
                if clear_cache && previous.as_deref() != got.as_deref() {
                    sink.stage("limpiar caché");
                    sink.log(i18n::tr(
                        "limpiando la caché de shaders porque cambia la versión",
                    ));
                    if let Err(err) = install::clear_cache(&dirs, &sink) {
                        sink.log(&format!("no pude limpiar la caché: {err:#}"));
                    }
                }
            }
            sink.stage("configurar");
            cfg.apply_to(&mut env, &dir, &gpu);
            larp_launcher_core::config::apply_fork(&mut env, &settings);
            cfg.apply_options(&dir);
            if let Err(err) = env.save(&env_path) {
                sink.log(&format!("no pude escribir {}: {err}", env_path.display()));
            }
            sink.stage("listo");
            sink.progress(Some(1.0));
            sink.log(&format!("actualización completada: v{}", release.version));
            true
        });
        self.start_job(job, JobKind::Update);
        if self.screen == Screen::Ajustes {
            self.go(Screen::Inicio);
        }
    }

    pub(crate) fn reinstall(&mut self) {
        if !self.game_is_closed() {
            return;
        }
        let confirmed = self
            .confirm_reinstall
            .is_some_and(|at| at.elapsed() < Duration::from_secs(5));
        if !confirmed {
            self.confirm_reinstall = Some(Instant::now());
            return;
        }
        self.confirm_reinstall = None;
        if let Err(err) = self.safe_remove_install() {
            self.say(err, true);
            return;
        }
        self.refresh();
        self.say("instalación eliminada", false);
        self.install_full();
    }

    pub(crate) fn start_setup(&mut self) {
        if !self.game_is_closed() {
            return;
        }
        if !self.installed {
            self.say("todavía no está instalado", true);
            return;
        }
        if !self.proton_available() {
            self.say(
                i18n::tr(
                    "no encuentro Proton; instala Proton Experimental desde Steam o elige otro en Ajustes",
                ),
                true,
            );
            self.go(Screen::Ajustes);
            return;
        }
        if !self.tools.all_deps() {
            let missing = self.tools.missing_deps().join(", ");
            self.say(
                i18n::tr_args(
                    "falta umu-run o winetricks; instálalos en Mantenimiento",
                    &[],
                )
                .to_string()
                    + &format!(" ({missing})"),
                true,
            );
            self.go(Screen::Mantenimiento);
            return;
        }
        self.save_now();
        let args = vec!["linux/setup.sh".to_string()];
        match Job::spawn(
            &self.install_dir,
            "bash",
            &args,
            &[],
            i18n::tr("Preparando el prefijo"),
        ) {
            Ok(job) => {
                self.start_job(job, JobKind::Setup);
                if self.screen == Screen::Ajustes {
                    self.go(Screen::Inicio);
                }
            }
            Err(err) => self.say(
                i18n::tr_args("no pude preparar el prefijo: {}", &[&format!("{err}")]),
                true,
            ),
        }
    }

    pub(crate) fn start_check(&mut self) {
        if !self.installed {
            self.say("todavía no está instalado", true);
            return;
        }
        let args = vec!["linux/setup.sh".to_string(), "--check".to_string()];
        match Job::spawn(
            &self.install_dir,
            "bash",
            &args,
            &[],
            i18n::tr("Comprobar estado"),
        ) {
            Ok(job) => {
                self.start_job(job, JobKind::Check);
                self.go(Screen::Mantenimiento);
            }
            Err(err) => self.say(format!("no pude ejecutar setup.sh: {err}"), true),
        }
    }

    pub(crate) fn install_deps(&mut self) {
        let Some(command) = detect::install_deps_command(&self.tools) else {
            self.say(self.deps_hint(), true);
            return;
        };
        match Job::spawn(
            Path::new("/"),
            &command.program,
            &command.args,
            &[],
            i18n::tr("Instalando dependencias"),
        ) {
            Ok(job) => {
                self.start_job(job, JobKind::Deps);
                self.go(Screen::Mantenimiento);
            }
            Err(err) => self.say(format!("no pude ejecutar pkexec: {err}"), true),
        }
    }

    pub(crate) fn deps_hint(&self) -> String {
        let missing = self.tools.missing_deps();
        let names = if missing.is_empty() {
            "umu-run, winetricks".to_string()
        } else {
            missing.join(", ")
        };
        if self.distro.arch {
            format!(
                "Faltan {names}. Ejecuta en una terminal:\nsudo pacman -S --needed umu-launcher winetricks cabextract"
            )
        } else {
            format!(
                "Faltan {names}. Instálalos con el gestor de paquetes de tu distribución.\n\
                 umu-launcher: https://github.com/Open-Wine-Components/umu-launcher/releases"
            )
        }
    }

    pub(crate) fn clear_cache(&mut self) {
        if !self.game_is_closed() {
            return;
        }
        let confirmed = self
            .confirm_clear
            .is_some_and(|at| at.elapsed() < Duration::from_secs(5));
        if !confirmed {
            self.confirm_clear = Some(Instant::now());
            return;
        }
        self.confirm_clear = None;
        let dirs = self.dirs.clone();
        let job = Job::spawn_task(i18n::tr("Limpiar caché de shaders"), move |sink| {
            match install::clear_cache(&dirs, &sink) {
                Ok(n) => {
                    sink.log(&format!("{n} carpetas de caché borradas"));
                    true
                }
                Err(err) => {
                    sink.log(&format!("{err:#}"));
                    false
                }
            }
        });
        self.start_job(job, JobKind::ClearCache);
    }

    pub(crate) fn activate_dlss(&mut self) {
        if !self.game_is_closed() {
            return;
        }
        match install::activate_dlss(&self.install_dir, &self.dirs, &NullSink) {
            Ok(n) => self.say(
                i18n::tr_args("DLSS activado", &[]).to_string() + &format!(" ({n} DLL)"),
                false,
            ),
            Err(err) => self.say(
                i18n::tr_args("no pude activar DLSS: {}", &[&format!("{err:#}")]),
                true,
            ),
        }
    }

    pub(crate) fn edit_controls(&mut self) {
        match install::ensure_controls(&self.install_dir) {
            Ok(path) => {
                if let Err(err) = runner::open_editor(&path) {
                    self.say(format!("no pude abrir {}: {err}", path.display()), true);
                }
            }
            Err(err) => self.say(format!("no pude crear controls.ini: {err:#}"), true),
        }
    }

    pub(crate) fn export_saves(&mut self) {
        let Some(mut path) = rfd::FileDialog::new()
            .set_title("Exportar partidas")
            .set_file_name("larp-saves.zip")
            .add_filter("ZIP", &["zip"])
            .save_file()
        else {
            return;
        };
        if path.extension().is_none() {
            path.set_extension("zip");
        }
        let dirs = self.dirs.clone();
        let job =
            Job::spawn_task(
                i18n::tr("Exportar partidas"),
                move |sink| match install::export_saves(&dirs, &path, &sink) {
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

    pub(crate) fn open_env(&mut self) {
        self.save_now();
        if let Err(err) = runner::open_editor(&self.env_path) {
            self.say(
                format!("no pude abrir {}: {err}", self.env_path.display()),
                true,
            );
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
        if let Err(err) = runner::open_path(&dir) {
            self.say(
                format!("no pude abrir {}: {err}", dir.display()),
                true,
            );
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

    /// Lanza `Z-ROX.exe` cuando el título ya está en marcha.
    ///
    /// No se puede lanzar antes: el wineserver lee la memoria de los procesos
    /// con `process_vm_readv`, así que sólo puede leer procesos de su propio
    /// *user namespace*. Si Z-ROX arranca primero, su contenedor de
    /// pressure-vessel crea el wineserver y éste no puede leer el juego
    /// (EPERM); la inyección nunca encuentra la imagen. Lanzando el título
    /// delante, el wineserver nace en el contenedor del juego y Z-ROX lo
    /// reutiliza desde su propio contenedor.
    pub(crate) fn launch_mod_menu(&mut self) {
        if !self.settings.mod_menu || !self.mod_menu_installed() {
            return;
        }
        let Some(game) = self.game.clone() else {
            return;
        };
        let proton = if !self.cfg.proton.trim().is_empty() {
            Some(PathBuf::from(self.cfg.proton.trim()))
        } else {
            self.proton_auto.as_ref().map(|p| p.path.clone())
        };
        let install_dir = self.install_dir.clone();
        let prefix = self.dirs.prefix.clone();
        let game_dir = game.dir.clone();
        std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(180);
            while Instant::now() < deadline && !runner::title_started() {
                std::thread::sleep(Duration::from_millis(500));
            }
            if !runner::title_started() {
                // El título no llegó a arrancar; no crees un wineserver suelto.
                return;
            }
            if let Err(err) = modmenu::ensure_pad(&install_dir) {
                crate::job::append_log(
                    "Menú de mods",
                    &format!("no pude instalar el puente del mando: {err}"),
                );
            }
            // El puente tiene que existir antes de que Z-ROX busque la página;
            // queda vivo toda la partida y termina con el proceso del juego.
            if let Err(err) = modmenu::spawn_pad(&install_dir, &prefix, proton.as_deref()) {
                crate::job::append_log(
                    "Menú de mods",
                    &format!("no pude lanzar el puente del mando: {err}"),
                );
            }
            // Deja que Wine termine de arrancar (y que el puente publique la
            // página) antes de inyectar.
            std::thread::sleep(Duration::from_secs(2));
            if let Err(err) =
                modmenu::spawn_wine(&install_dir, &game_dir, &prefix, proton.as_deref())
            {
                crate::job::append_log(
                    "Menú de mods",
                    &format!("no pude lanzar Z-ROX: {err}"),
                );
            }
        });
    }

    pub(crate) fn play(&mut self) {
        let Some(game) = self.game.clone() else {
            self.say("elige primero el ejecutable del título", true);
            self.go(Screen::Inicio);
            return;
        };
        if !self.installed {
            self.say("todavía no está instalado: usa Instalar", true);
            return;
        }
        if !self.prepared {
            self.say("falta preparar el prefijo de Proton", true);
            self.start_setup();
            return;
        }
        if !self.tools.all_deps() {
            self.say(
                i18n::tr("falta umu-run o winetricks; instálalos en Mantenimiento"),
                true,
            );
            self.go(Screen::Mantenimiento);
            return;
        }
        if runner::game_running() {
            self.say(i18n::tr("el título ya está en marcha"), true);
            return;
        }
        self.save_now();

        // Una sesión anterior puede haber dejado Z-ROX y su wineserver vivos.
        // Ese wineserver pertenece a otro contenedor (otro user namespace) y
        // no podría leer el juego nuevo, así que la inyección fallaría.
        let mod_menu_on = self.settings.mod_menu && self.mod_menu_installed();
        if mod_menu_on {
            runner::stop_stale_wine(&self.dirs.prefix);
        }

        let args = vec![
            "linux/run.sh".to_string(),
            game.exe.to_string_lossy().to_string(),
            "--console".to_string(),
            self.console.clone(),
        ];
        // Proton's `waitforexitandrun` (umu's default) runs `wineserver -w`
        // before starting the title. In this prefix an older server can make
        // the launch wait; `run` starts the title directly. The mod menu is
        // started afterwards, once the title's wineserver is up.
        let envs: &[(&str, &str)] = if mod_menu_on {
            &[("PROTON_VERB", "run")]
        } else {
            &[]
        };
        let title = i18n::tr("Jugando");
        if self.settings.close_on_play {
            match crate::job::spawn_detached(&self.install_dir, "bash", &args, envs) {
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
                Err(err) => self.say(
                    i18n::tr_args("no pude lanzar el título: {}", &[&format!("{err}")]),
                    true,
                ),
            }
        } else {
            match Job::spawn(&self.install_dir, "bash", &args, envs, title) {
                Ok(job) => {
                    self.start_job(job, JobKind::Play);
                    self.launch_mod_menu();
                    self.say(
                        "título lanzado; la ventana tarda un poco en abrirse. F10 abre los ajustes.",
                        false,
                    );
                }
                Err(err) => self.say(
                    i18n::tr_args("no pude lanzar el título: {}", &[&format!("{err}")]),
                    true,
                ),
            }
        }
    }

    pub(crate) fn start_job(&mut self, job: Job, kind: JobKind) {
        self.job = Some(job);
        self.job_kind = kind;
        self.job_reported = false;
        self.last_failed = false;
    }

    // --------------------------------------------------------- actualizar

    pub(crate) fn check_updates(&mut self) {
        if self.update_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let fork = self.is_fork();
        let include_pre = if fork {
            self.settings.include_fork_tests
        } else {
            self.settings.include_prerelease
        };
        std::thread::spawn(move || {
            let list = if fork {
                release::list_larp_amd(include_pre)
            } else {
                release::list(include_pre)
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
            && !runner::game_running()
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
        if !ok {
            return;
        }
        match kind {
            JobKind::Install => {
                if !self.tools.all_deps() {
                    self.say(
                        i18n::tr("falta umu-run o winetricks; instálalos en Mantenimiento"),
                        true,
                    );
                } else if !self.proton_available() {
                    self.say(
                        i18n::tr(
                            "no encuentro Proton; instala Proton Experimental desde Steam o elige otro en Ajustes",
                        ),
                        true,
                    );
                } else if !self.prepared {
                    self.start_setup();
                }
            }
            JobKind::Update => {
                self.check_updates();
            }
            JobKind::Setup => {
                self.d3dcompiler = detect::native_d3dcompiler(&self.dirs);
                self.setup = install::setup_check(&self.install_dir);
                if self.gpu.vendor == detect::GpuVendor::Nvidia
                    && detect::dlss_bundled(&self.install_dir).is_file()
                    && !self.dirs.dlss.join("nvngx_dlss.dll").exists()
                {
                    if install::activate_dlss(&self.install_dir, &self.dirs, &NullSink).is_ok() {
                        self.say("DLSS del paquete activado", false);
                    }
                }
            }
            JobKind::Check => {
                self.setup = install::setup_check(&self.install_dir);
            }
            JobKind::Deps => {
                self.refresh();
                if self.installed
                    && !self.prepared
                    && self.tools.all_deps()
                    && self.proton_available()
                {
                    self.start_setup();
                }
            }
            JobKind::Export => {
                self.say("partidas exportadas", false);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------- pintado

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

struct NullSink;

impl larp_launcher_core::Sink for NullSink {
    fn log(&self, _line: &str) {}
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
