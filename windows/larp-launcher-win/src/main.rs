#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Larp Launcher para Windows: instalador y lanzador gráfico.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{bail, Result};
use clap::Parser;
use larp_launcher_win_core::detect;
use larp_launcher_win_core::install;
use larp_launcher_win_core::release::{self, Channel};
use larp_launcher_win_core::settings::Settings;
use larp_launcher_win_core::Sink;

mod job;
mod theme;
mod ui;
mod widgets;

#[derive(Parser, Debug)]
#[command(
    name = "LarpLauncher",
    version,
    about = "Instalador y lanzador gráfico de larp para Windows"
)]
struct Cli {
    #[arg(long)]
    check: bool,
    #[arg(long)]
    install: bool,
    #[arg(long)]
    update: bool,
    #[arg(long, value_name = "RUTA")]
    dir: Option<PathBuf>,
    #[arg(long, value_name = "RUTA")]
    game: Option<PathBuf>,
    /// Perfil: `official` o `larp-amd`.
    #[arg(long, value_name = "PERFIL")]
    profile: Option<String>,
    /// `auto`, `nvidia` o `amd` (solo perfil oficial).
    #[arg(long, default_value = "auto")]
    channel: String,
    /// Versión de larp a instalar (por ejemplo 1.1.4). Vacío = la última.
    #[arg(long = "larp-version", value_name = "VERSIÓN")]
    larp_version: Option<String>,
    #[arg(long, value_name = "ZIP", hide = true)]
    package: Option<PathBuf>,
    #[arg(long)]
    json: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.check || cli.install || cli.update {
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
        if !settings.dir_fork.is_empty() {
            return PathBuf::from(&settings.dir_fork);
        }
        return larp_launcher_win_core::detect::default_fork_dir();
    }
    if !settings.dir_official.is_empty() {
        return PathBuf::from(&settings.dir_official);
    }
    if settings.profile == "official" && !settings.dir.is_empty() {
        let path = PathBuf::from(&settings.dir);
        if path.exists() {
            return path;
        }
    }
    larp_launcher_win_core::detect::find_install()
        .filter(|dir| larp_launcher_win_core::detect::installed_profile(dir) != Some("larp-amd"))
        .unwrap_or_else(larp_launcher_win_core::settings::default_install_dir)
}

fn resolve_game(cli: &Cli, settings: &Settings) -> Option<PathBuf> {
    if let Some(game) = &cli.game {
        return detect::validate_game(game).ok().map(|g| g.exe);
    }
    if !settings.game_exe.is_empty() {
        if let Ok(game) = detect::validate_game(Path::new(&settings.game_exe)) {
            return Some(game.exe);
        }
    }
    None
}

fn headless(cli: Cli) -> Result<ExitCode> {
    let install_dir = resolve_install_dir(&cli);
    let mut settings = Settings::load();
    if let Some(profile) = &cli.profile {
        if profile == "larp-amd" || profile == "official" {
            settings.profile = profile.clone();
        }
    }
    let game = resolve_game(&cli, &settings);
    if let Some(game) = &game {
        settings.game_exe = game.to_string_lossy().to_string();
    }
    settings.dir = install_dir.to_string_lossy().to_string();
    if cli.channel != "auto" {
        settings.channel = cli.channel.clone();
    }
    let channel = Channel::from_id(&settings.channel).resolve();
    let gpu = detect::gpu();

    if cli.check {
        return check(&install_dir, &settings, &gpu, game.as_deref(), cli.json);
    }

    if cli.install || cli.update {
        if detect::game_running() {
            bail!("cierra el título antes de cambiar la instalación");
        }
        let profile = settings.profile.clone();
        let target = cli
            .larp_version
            .clone()
            .or_else(|| {
                (!settings.install_version.trim().is_empty())
                    .then(|| settings.install_version.clone())
            })
            .unwrap_or_default();
        let state = detect::launcher_state(&install_dir);
        let previous_profile = detect::installed_profile(&install_dir);
        let previous_version = if profile == "larp-amd" {
            state.as_ref().map(|(_, v)| v.clone())
        } else {
            release::installed_version(&install_dir)
        };
        let previous_channel = release::installed_channel(&install_dir);
        let mut zip = cli.package.clone();
        let mut clean_bin = true;
        let installed_version: String;

        if profile == "larp-amd" {
            let fork = if target.trim().is_empty() {
                release::latest_larp_amd(settings.include_fork_tests)?
            } else {
                release::find_larp_amd(&target, settings.include_fork_tests)?
            };
            println!(
                "perfil larp-amd · instalado: {} · seleccionada: {}",
                previous_version.as_deref().unwrap_or("ninguna"),
                fork.label()
            );
            if cli.update
                && previous_profile == Some("larp-amd")
                && target.trim().is_empty()
                && previous_version.as_deref() == Some(fork.version.as_str())
            {
                println!("ya está al día");
                return Ok(ExitCode::SUCCESS);
            }
            installed_version = fork.version.clone();
            if zip.is_none() {
                println!(
                    "descargando {} ({:.0} MB)",
                    fork.full.name,
                    fork.full.size as f64 / 1024.0 / 1024.0
                );
                zip = Some(install::download_asset(
                    &fork.full,
                    &ConsoleSink::default(),
                )?);
            }
        } else {
            let newest = if target.trim().is_empty() {
                release::latest(channel, false)?
            } else {
                release::find(channel, &target, false)?
            };
            println!(
                "canal {} · instalado: {} · seleccionada: {}",
                channel.label(),
                previous_version.as_deref().unwrap_or("ninguna"),
                newest.label()
            );
            if cli.update
                && previous_channel == Some(channel.id())
                && target.trim().is_empty()
                && !release::is_newer(
                    previous_version.as_deref().unwrap_or("0.0.0"),
                    &newest.version,
                )
            {
                println!("ya está al día");
                return Ok(ExitCode::SUCCESS);
            }
            installed_version = newest.version.clone();
            if zip.is_none() {
                let asset = if cli.update {
                    newest.update.clone().unwrap_or_else(|| newest.full.clone())
                } else {
                    newest.full.clone()
                };
                clean_bin = !asset.name.to_ascii_lowercase().contains("update");
                println!(
                    "descargando {} ({:.0} MB)",
                    asset.name,
                    asset.size as f64 / 1024.0 / 1024.0
                );
                zip = Some(install::download_asset(&asset, &ConsoleSink::default())?);
            }
        }

        if let Some(path) = &zip {
            if target.trim().is_empty()
                && previous_version.as_deref() != Some(installed_version.as_str())
            {
                clean_bin = true;
            }
            if profile == "larp-amd" {
                clean_bin = true;
            } else if cli.update {
                clean_bin = install::is_full_zip(path);
            } else if !install::is_full_zip(path) {
                clean_bin = false;
            }
        }

        install::install_package(
            zip.as_deref().unwrap_or(Path::new("")),
            &install_dir,
            clean_bin,
            &ConsoleSink::default(),
        )?;

        let got = release::installed_version(&install_dir);
        let got_channel = release::installed_channel(&install_dir);
        let label_profile = if profile == "larp-amd" {
            "larp-amd"
        } else {
            "official"
        };
        let state_version = if profile == "larp-amd" {
            if installed_version.is_empty() {
                target.clone()
            } else {
                installed_version.clone()
            }
        } else {
            got.clone().unwrap_or_default()
        };
        install::write_launcher_state(&install_dir, label_profile, &state_version)?;

        if profile == "official"
            && settings.clear_cache_on_switch
            && (previous_version.as_deref() != Some(state_version.as_str())
                || previous_channel != got_channel)
        {
            println!("limpiando la caché de shaders porque cambia la versión o el canal…");
            let _ = install::clear_cache(&install_dir, &ConsoleSink::default());
        }
        settings.apply_options(&install_dir);
        if let Some(game) = &game {
            let _ = install::write_game_dir(&install_dir, game.parent().unwrap_or(game.as_path()));
        }
        settings.save()?;
        println!(
            "instalado en {} · perfil {} · versión {} · canal {}",
            install_dir.display(),
            label_profile,
            state_version,
            got_channel.unwrap_or("?")
        );
    }

    if !cli.install && !cli.update && !cli.check {
        settings.save()?;
    }
    Ok(ExitCode::SUCCESS)
}

fn check(
    install_dir: &Path,
    settings: &Settings,
    gpu: &detect::Gpu,
    game: Option<&Path>,
    json: bool,
) -> Result<ExitCode> {
    let paths = detect::larp_paths(install_dir);
    let installed = detect::is_install(install_dir);
    let profile = settings.profile.clone();
    let state = detect::launcher_state(install_dir);
    let installed_profile = detect::installed_profile(install_dir);
    let version = if profile == "larp-amd" {
        state.as_ref().map(|(_, v)| v.clone())
    } else {
        release::installed_version(install_dir)
    };
    let installed_channel = release::installed_channel(install_dir);
    let channel = settings.channel().resolve();
    let releases = if profile == "larp-amd" {
        release::list_larp_amd(settings.include_fork_tests).ok()
    } else {
        release::list(channel, false).ok()
    };
    let latest = releases.as_ref().and_then(|list| list.first()).cloned();
    let nv = install_dir.join("bin/larp.exe");
    let nv_status = if profile == "official" && installed && nv.is_file() {
        Some(detect::nv_profile_status(&nv))
    } else {
        None
    };

    if json {
        let value = serde_json::json!({
            "gpu": gpu,
            "profile": profile,
            "channel": channel.id(),
            "installed_profile": installed_profile,
            "install_dir": install_dir,
            "installed": installed,
            "version": version,
            "installed_channel": installed_channel,
            "latest": latest.as_ref().map(|r| r.version.clone()),
            "versions": releases.as_ref().map(|list| list.iter().map(|r| r.version.clone()).collect::<Vec<_>>()),
            "game": game,
            "cache": paths.cache,
            "saves": paths.saves,
            "play_log": paths.play_log,
            "nv_profile": nv_status,
        });
        println!("{}", serde_json::to_string_pretty(&value)?);
        return Ok(ExitCode::SUCCESS);
    }

    println!("Larp Launcher (Windows) — diagnóstico\n");
    println!(
        "  GPU:           {} · {}{}",
        gpu.name,
        gpu.vendor.label(),
        gpu.vram_mb
            .map(|m| format!(" · {} GB", (m as f64 / 1024.0).round()))
            .unwrap_or_default()
    );
    println!(
        "  Perfil:        {}",
        if profile == "larp-amd" {
            "larp-amd (AMD)"
        } else {
            "official"
        }
    );
    println!(
        "  Canal:         {}",
        if profile == "larp-amd" {
            "larp-amd"
        } else {
            channel.label()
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
        "  Perfil inst.:  {}",
        installed_profile.unwrap_or("desconocido")
    );
    println!(
        "  Canal inst.:   {}",
        installed_channel.unwrap_or("desconocido")
    );
    println!(
        "  Última:        {}",
        latest
            .as_ref()
            .map(|r| format!("v{} · {}", r.version, r.full.name))
            .unwrap_or_else(|| "no se pudo consultar".into())
    );
    if let Some(list) = &releases {
        let versions: Vec<String> = list.iter().map(|r| r.label()).collect();
        println!("  Versiones:     {}", versions.join(", "));
    }
    println!(
        "  Título:         {}",
        game.map(|g| g.display().to_string())
            .unwrap_or_else(|| "sin elegir".into())
    );
    println!("  Caché:         {}", paths.cache.display());
    println!("  Partidas:      {}", paths.saves.display());
    println!("  Log del título: {}", paths.play_log.display());
    if let Some(nv) = nv_status {
        println!("  NVIDIA heap:   {}", nv.replace('\n', " · "));
    }
    Ok(ExitCode::SUCCESS)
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
