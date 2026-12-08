//! Núcleo del lanzador de larp para Windows.

pub mod detect;
pub mod i18n;
pub mod install;
pub mod launch;
pub mod modmenu;
pub mod options;
pub mod release;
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
