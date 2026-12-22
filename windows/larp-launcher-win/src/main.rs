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
    /// `auto`, `nvidia` o `amd`.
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
    if !settings.dir.is_empty() {
        let path = PathBuf::from(&settings.dir);
        // Una carpeta de la antigua instalación del fork `larp-amd`
        // (repositorio retirado) no vale como instalación oficial.
        if path.exists() && !detect::is_fork_install(&path) {
            return path;
        }
    }
    detect::find_install()
        .filter(|path| !detect::is_fork_install(path))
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
        let target = cli
            .larp_version
            .clone()
            .or_else(|| {
                (!settings.install_version.trim().is_empty())
                    .then(|| settings.install_version.clone())
            })
            .unwrap_or_default();
        let previous_version = release::installed_version(&install_dir);
        let previous_channel = release::installed_channel(&install_dir);
        let mut zip = cli.package.clone();
        let mut clean_bin = true;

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
        // Una instalación nueva no trae marca de canal; la comparación
        // sólo aplica a instalaciones antiguas.
        let up_to_date_channel = previous_channel
            .map(|c| c == channel.id())
            .unwrap_or(true);
        if cli.update
            && up_to_date_channel
            && target.trim().is_empty()
            && !release::is_newer(
                previous_version.as_deref().unwrap_or("0.0.0"),
                &newest.version,
            )
        {
            // Con el cambio de fuente oficial (1.1.x antiguo → 0.8.x
            // nuevo), una instalación vieja puede parecer "al día".
            if previous_version
                .as_deref()
                .is_some_and(|v| release::is_newer(&newest.version, v))
            {
                println!(
                    "la instalación v{} es más nueva que el último paquete v{} (cambio de fuente oficial); usa --install para migrar",
                    previous_version.as_deref().unwrap_or("?"),
                    newest.version
                );
            } else {
                println!("ya está al día");
            }
            return Ok(ExitCode::SUCCESS);
        }
        if zip.is_none() {
            // Los drop-in del repositorio actual van atados a una versión
            // concreta: siempre se usa el paquete completo.
            let asset = newest.full.clone();
            println!(
                "descargando {} ({:.0} MB)",
                asset.name,
                asset.size as f64 / 1024.0 / 1024.0
            );
            zip = Some(install::download_asset(&asset, &ConsoleSink::default())?);
        }

        if let Some(path) = &zip {
            if target.trim().is_empty()
                && previous_version.as_deref() != Some(newest.version.as_str())
            {
                clean_bin = true;
            }
            if cli.update {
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

        if settings.clear_cache_on_switch
            && (previous_version.as_deref() != got.as_deref() || previous_channel != got_channel)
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
            "instalado en {} · versión {} · canal {}",
            install_dir.display(),
            got.unwrap_or_else(|| "?".into()),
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
    let version = release::installed_version(install_dir);
    let installed_channel = release::installed_channel(install_dir);
    let channel = settings.channel().resolve();
    let releases = release::list(channel, false).ok();
    let latest = releases.as_ref().and_then(|list| list.first()).cloned();
    let nv = install_dir.join("bin/larp.exe");
    let nv_status = if installed && nv.is_file() {
        Some(detect::nv_profile_status(&nv))
    } else {
        None
    };

    if json {
        let value = serde_json::json!({
            "gpu": gpu,
            "channel": channel.id(),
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
    println!("  Canal:         {}", channel.label());
    println!(
        "  Instalación:   {} · {}",
        install_dir.display(),
        version
            .as_deref()
            .map(|v| format!("v{v}"))
            .unwrap_or_else(|| "sin instalar".into())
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
