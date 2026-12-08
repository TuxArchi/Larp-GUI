//! Núcleo de Larp Launcher: detección, releases, instalación y configuración.

pub mod config;
pub mod detect;
pub mod envfile;
pub mod i18n;
pub mod install;
pub mod modmenu;
pub mod options;
pub mod release;
pub mod runner;
pub mod settings;

/// Receptor de progreso de los trabajos largos.
pub trait Sink: Send + Sync {
    fn log(&self, line: &str);
    fn stage(&self, _stage: &str) {}
    fn progress(&self, _fraction: Option<f32>) {}
    fn cancelled(&self) -> bool {
        false
    }
}
