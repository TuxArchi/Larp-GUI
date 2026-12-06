//! Larp Launcher: instalador y lanzador gráfico de larp para Linux.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{anyhow, bail, Result};
use clap::Parser;
use larp_launcher_core::config::{self, Config};
use larp_launcher_core::detect;
use larp_launcher_core::envfile::EnvFile;
use larp_launcher_core::options::OptionsIni;
use larp_launcher_core::release;
use larp_launcher_core::settings::Settings;
use larp_launcher_core::{install, runner, Sink};

mod job;
mod theme;
mod ui;
mod widgets;

#[derive(Parser, Debug)]
#[command(
    name = "larp-launcher",
    version,
    about = "Instalador y lanzador gráfico de larp para Linux"
)]
struct Cli {
    /// Diagnóstico sin abrir la interfaz.
    #[arg(long)]
    check: bool,
    /// Instala el paquete Linux/Proton más reciente.
    #[arg(long)]
    install: bool,
    /// Actualiza una instalación existente.
    #[arg(long)]
    update: bool,
    /// Ejecuta linux/setup.sh después de instalar.
    #[arg(long)]
    setup: bool,
    /// Carpeta de instalación (por defecto se detecta o ~/Larp).
    #[arg(long, value_name = "RUTA")]
    dir: Option<PathBuf>,
    /// Ejecutable del título.
    #[arg(long, value_name = "RUTA")]
    game: Option<PathBuf>,
    /// Perfil: `official` o `larp-amd`.
    #[arg(long, value_name = "PERFIL")]
    profile: Option<String>,
    /// Versión de larp a instalar (por ejemplo 1.1.4). Vacío = la última.
    #[arg(long = "larp-version", value_name = "VERSIÓN")]
    larp_version: Option<String>,
    /// ZIP local en lugar de descargarlo de GitHub (para pruebas).
    #[arg(long, value_name = "ZIP", hide = true)]
    package: Option<PathBuf>,
    /// Diagnóstico en JSON.
    #[arg(long)]
    json: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.check || cli.install || cli.update || cli.setup {
        return match headless(cli) {
            Ok(code) => code,
            Err(err) => {
                eprintln!("error: {err:#}");
                ExitCode::FAILURE
            }
        };
    }

    job::start_session();
    let install_dir = resolve_install_dir(&cli);
    match ui::run(install_dir) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn resolve_install_dir(cli: &Cli) -> PathBuf {
    if let Some(dir) = &cli.dir {
        return dir.clone();
    }
    let settings = Settings::load();
    let profile = cli
        .profile
        .clone()
        .unwrap_or_else(|| settings.profile.clone());
    if profile == "larp-amd" {
        let dir = if settings.dir_fork.is_empty() {
            detect::default_fork_dir()
        } else {
            PathBuf::from(&settings.dir_fork)
        };
        return dir;
    }
    if !settings.dir_official.is_empty() {
        let path = PathBuf::from(&settings.dir_official);
        if path.exists() {
            return path;
        }
    }
    if !settings.dir.is_empty() {
        let path = PathBuf::from(&settings.dir);
        if path.exists() {
            return path;
        }
    }
    detect::find_install().unwrap_or_else(|| {
        std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Larp"))
            .unwrap_or_else(|| PathBuf::from("Larp"))
    })
}

fn resolve_game(cli: &Cli, env: &EnvFile) -> Option<PathBuf> {
    if let Some(game) = &cli.game {
        return detect::validate_game(game).ok().map(|g| g.exe);
    }
    if let Some(value) = env.get("LARP_GAME_EXE").filter(|v| !v.trim().is_empty()) {
        if let Ok(game) = detect::validate_game(Path::new(&value)) {
            return Some(game.exe);
        }
    }
    None
}

fn headless(cli: Cli) -> Result<ExitCode> {
    let install_dir = resolve_install_dir(&cli);
    let env_path = std::env::var_os("LARP_LINUX_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(larp_launcher_core::envfile::default_path);
    let mut env = EnvFile::load(&env_path);
    let options = OptionsIni::load(&install_dir.join("options.ini"));
    let gpu = detect::gpu();
    let game = resolve_game(&cli, &env);
    let mut cfg = Config::load(&env, &options, game.as_deref());
    if let Some(game) = &game {
        cfg.game_exe = game.to_string_lossy().to_string();
        cfg.game_dir = game
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
    }

    if cli.check {
        let mut settings = Settings::load();
        if let Some(profile) = &cli.profile {
            if profile == "larp-amd" || profile == "official" {
                settings.profile = profile.clone();
            }
        }
        return check(
            &install_dir,
            &settings,
            &env,
            &gpu,
            game.as_deref(),
            cli.json,
        );
    }

    if cli.install || cli.update {
        if runner::game_running() {
            bail!("cierra el título antes de cambiar la instalación");
        }
        let mut settings = Settings::load();
        if let Some(profile) = &cli.profile {
            if profile == "larp-amd" || profile == "official" {
                settings.profile = profile.clone();
            }
        }
        let fork = settings.is_fork();
        let previous = if fork {
            detect::launcher_state(&install_dir).map(|(_, version)| version)
        } else {
            release::installed_version(&install_dir)
        };
        let mut zip = cli.package.clone();
        let mut chosen_fork = None;
        if zip.is_none() {
            let installed = previous.clone();
            let target = cli
                .larp_version
                .clone()
                .or_else(|| {
                    (!settings.install_version.trim().is_empty())
                        .then(|| settings.install_version.clone())
                })
                .unwrap_or_default();
            let releases = if fork {
                release::list_larp_amd(settings.include_fork_tests)?
            } else {
                release::list(false)?
            };
            let latest = releases
                .first()
                .cloned()
                .ok_or_else(|| anyhow!("no hay releases para el perfil elegido"))?;
            let chosen = if target.trim().is_empty() {
                latest.clone()
            } else {
                let wanted = target.trim().trim_start_matches('v').to_ascii_lowercase();
                releases
                    .iter()
                    .find(|release| {
                        release.version.to_ascii_lowercase() == wanted
                            || release.tag.trim_start_matches('v').to_ascii_lowercase() == wanted
                    })
                    .cloned()
                    .ok_or_else(|| anyhow!("no encontré la versión {target}"))?
            };
            println!(
                "perfil {} · instalado: {} · seleccionada: v{} · última: v{}",
                if fork { "larp-amd" } else { "official" },
                installed.as_deref().unwrap_or("ninguna"),
                chosen.version,
                latest.version
            );
            let updating = cli.update && installed.is_some();
            if updating
                && target.trim().is_empty()
                && if fork {
                    installed.as_deref() == Some(latest.version.as_str())
                } else {
                    !release::is_newer(installed.as_deref().unwrap_or("0.0.0"), &latest.version)
                }
            {
                println!("ya está al día");
                return Ok(ExitCode::SUCCESS);
            }
            let asset = if fork {
                chosen.full.clone()
            } else if updating {
                chosen.update.clone().unwrap_or_else(|| chosen.full.clone())
            } else {
                chosen.full.clone()
            };
            if fork {
                chosen_fork = Some(chosen.version.clone());
            }
            println!(
                "descargando {} ({:.0} MB)",
                asset.name,
                asset.size as f64 / 1024.0 / 1024.0
            );
            zip = Some(install::download_asset(&asset, &ConsoleSink::default())?);
        }
        install::install_package(
            zip.as_deref().unwrap_or(Path::new("")),
            &install_dir,
            &ConsoleSink::default(),
        )?;
        if fork {
            let runner = release::linux_runner(settings.include_fork_tests)?;
            println!(
                "descargando el runner Linux/Proton oficial ({:.0} MB)",
                runner.size as f64 / 1024.0 / 1024.0
            );
            let runner_zip = install::download_asset(&runner, &ConsoleSink::default())?;
            install::overlay_linux_runner(&runner_zip, &install_dir, &ConsoleSink::default())?;
            let version = chosen_fork
                .or_else(|| cli.larp_version.clone())
                .or_else(|| {
                    (!settings.install_version.trim().is_empty())
                        .then(|| settings.install_version.clone())
                })
                .or_else(|| release::installed_version(&install_dir))
                .unwrap_or_default();
            install::write_launcher_state(&install_dir, "larp-amd", &version)?;
        } else {
            let got = release::installed_version(&install_dir).unwrap_or_default();
            install::write_launcher_state(&install_dir, "official", &got)?;
        }
        let got = if fork {
            detect::launcher_state(&install_dir).map(|(_, version)| version)
        } else {
            release::installed_version(&install_dir)
        };
        if !fork && settings.clear_cache_on_switch && previous.as_deref() != got.as_deref() {
            println!("limpiando la caché de shaders porque cambia la versión…");
            let dirs = detect::larp_dirs(&env);
            match install::clear_cache(&dirs, &ConsoleSink::default()) {
                Ok(n) => println!("{n} carpetas de caché borradas"),
                Err(err) => println!("aviso: no pude limpiar la caché: {err:#}"),
            }
        }
        config::apply_fork(&mut env, &settings);
        settings.dir = install_dir.to_string_lossy().to_string();
        if fork {
            settings.dir_fork = settings.dir.clone();
        } else {
            settings.dir_official = settings.dir.clone();
        }
        let _ = settings.save();
        println!(
            "instalado en {} · perfil {} · versión {}",
            install_dir.display(),
            if fork { "larp-amd" } else { "official" },
            got.unwrap_or_else(|| "?".into())
        );
    }

    // Escribir configuración siempre que se instala o configura.
    cfg.apply_to(&mut env, &install_dir, &gpu);
    cfg.apply_options(&install_dir);
    env.save(&env_path)
        .map_err(|e| anyhow!("no pude escribir {}: {e}", env_path.display()))?;
    println!("configuración guardada en {}", env_path.display());

    if cli.setup {
        if !install_dir.join("linux/setup.sh").is_file() {
            bail!("no está instalado en {}", install_dir.display());
        }
        println!("preparando el prefijo de Proton…");
        let status = runner::run_inherit(&install_dir, "bash", &["linux/setup.sh"])?;
        if !status.success() {
            bail!("linux/setup.sh terminó con error");
        }
    }

    Ok(ExitCode::SUCCESS)
}

fn check(
    install_dir: &Path,
    settings: &Settings,
    env: &EnvFile,
    gpu: &detect::Gpu,
    game: Option<&Path>,
    json: bool,
) -> Result<ExitCode> {
    let dirs = detect::larp_dirs(env);
    let tools = detect::tools();
    let distro = detect::distro();
    let protons = detect::protons();
    let setup = install::setup_check(install_dir);
    let installed = detect::is_install(install_dir);
    let fork = settings.is_fork();
    let version = if fork {
        detect::launcher_state(install_dir).map(|(_, version)| version)
    } else {
        release::installed_version(install_dir)
    };
    let releases = if fork {
        release::list_larp_amd(settings.include_fork_tests).ok()
    } else {
        release::list(false).ok()
    };
    let latest = releases.as_ref().and_then(|list| list.first()).cloned();

    if json {
        let value = serde_json::json!({
            "distro": distro,
            "gpu": gpu,
            "tools": {
                "umu_run": tools.umu_run,
                "winetricks": tools.winetricks,
                "cabextract": tools.cabextract,
                "pkexec": tools.pkexec,
            },
            "proton": protons,
            "profile": settings.profile,
            "install_dir": install_dir,
            "installed": installed,
            "version": version,
            "latest": latest.as_ref().map(|r| r.version.clone()),
            "versions": releases.as_ref().map(|list| list.iter().map(|r| r.version.clone()).collect::<Vec<_>>()),
            "game": game,
            "larp_home": dirs.home,
            "prefix_ready": detect::prefix_ready(&dirs),
            "native_d3dcompiler": detect::native_d3dcompiler(&dirs),
            "setup": setup.raw,
        });
        println!("{}", serde_json::to_string_pretty(&value)?);
        return Ok(ExitCode::SUCCESS);
    }

    println!("Larp Launcher — diagnóstico\n");
    println!("  Sistema:       {} ({})", distro.name, distro.id);
    println!(
        "  GPU:           {} · {}{}",
        gpu.name,
        gpu.vendor.label(),
        gpu.vram_mb
            .map(|m| format!(" · {} GB", (m as f64 / 1024.0).round()))
            .unwrap_or_default()
    );
    println!(
        "  Herramientas:  umu-run {}, winetricks {}, cabextract {}, pkexec {}",
        yes(tools.umu_run),
        yes(tools.winetricks),
        yes(tools.cabextract),
        yes(tools.pkexec)
    );
    println!(
        "  Proton:        {}",
        protons
            .first()
            .map(|p| p.path.display().to_string())
            .unwrap_or_else(|| "no encontrado".into())
    );
    println!(
        "  Perfil:        {}",
        if fork {
            "larp-amd (fork AMD)"
        } else {
            "official"
        }
    );
    println!(
        "  Instalación:   {} · {}",
        install_dir.display(),
        version
            .as_deref()
            .map(|v| format!("v{v}"))
            .unwrap_or_else(|| "sin instalar".into())
    );
    println!(
        "  Última:        {}",
        latest
            .as_ref()
            .map(|r| format!("v{} · {}", r.version, r.full.name))
            .unwrap_or_else(|| "no se pudo consultar".into())
    );
    if let Some(list) = &releases {
        let versions: Vec<String> = list.iter().map(|r| format!("v{}", r.version)).collect();
        println!("  Versiones:     {}", versions.join(", "));
    }
    println!(
        "  Título:         {}",
        game.map(|g| g.display().to_string())
            .unwrap_or_else(|| "sin elegir".into())
    );
    println!("  Datos:         {}", dirs.home.display());
    println!(
        "  Prefijo:       {} · d3dcompiler {}",
        yes(detect::prefix_ready(&dirs)),
        yes(detect::native_d3dcompiler(&dirs))
    );
    if !setup.rows.is_empty() {
        println!("\n  setup.sh --check:");
        for (key, value) in &setup.rows {
            println!("    {key:<14} {value}");
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn yes(value: bool) -> &'static str {
    if value {
        "sí"
    } else {
        "no"
    }
}

#[derive(Default)]
struct ConsoleSink {
    last: AtomicU64,
}

impl Sink for ConsoleSink {
    fn log(&self, line: &str) {
        println!("{line}");
    }
    fn stage(&self, stage: &str) {
        println!("==> {stage}");
    }
    fn progress(&self, fraction: Option<f32>) {
        if let Some(f) = fraction {
            let pct = (f * 100.0) as u64;
            let last = self.last.load(Ordering::Relaxed);
            if pct >= last + 5 || pct == 100 {
                self.last.store(pct, Ordering::Relaxed);
                println!("    {pct}%");
            }
        }
    }
}
