//! Traducción de la interfaz.
//!
//! La cadena en español es la clave. Si falta una traducción al inglés se
//! muestra el español, así que nunca aparece una clave cruda en pantalla.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Es,
    En,
}

static LANG: AtomicU8 = AtomicU8::new(0);

pub fn set(lang: Lang) {
    LANG.store(
        match lang {
            Lang::Es => 0,
            Lang::En => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn lang() -> Lang {
    if LANG.load(Ordering::Relaxed) == 1 {
        Lang::En
    } else {
        Lang::Es
    }
}

pub fn code() -> &'static str {
    match lang() {
        Lang::Es => "es",
        Lang::En => "en",
    }
}

pub fn from_code(code: &str) -> Lang {
    if code.to_ascii_lowercase().starts_with("en") {
        Lang::En
    } else {
        Lang::Es
    }
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| EN.iter().copied().collect())
}

/// Traduce una cadena; sin traducción devuelve la propia clave.
pub fn tr(key: &'static str) -> &'static str {
    if lang() == Lang::En {
        table().get(key).copied().unwrap_or(key)
    } else {
        key
    }
}

/// Traduce una plantilla con `{}` y la rellena con `args`.
pub fn tr_args(key: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    let template = tr(key);
    let mut out = String::with_capacity(template.len() + 32);
    let mut parts = template.split("{}");
    if let Some(first) = parts.next() {
        out.push_str(first);
    }
    for (i, part) in parts.enumerate() {
        if let Some(arg) = args.get(i) {
            out.push_str(&arg.to_string());
        }
        out.push_str(part);
    }
    out
}

const EN: &[(&str, &str)] = &[
    // Navegación
    ("Inicio", "Home"),
    ("Ajustes", "Settings"),
    ("Mantenimiento", "Maintenance"),
    ("Registro", "Logs"),
    // Comunes
    ("Guardando…", "Saving…"),
    (
        "Guardado. Se aplica al próximo arranque del título.",
        "Saved. Applied the next time the title starts.",
    ),
    (
        "Se guardan solos y se aplican al próximo arranque del título",
        "Saved automatically and applied the next time the title starts",
    ),
    ("Cancelar", "Cancel"),
    ("Reintentar", "Retry"),
    ("Copiar registro", "Copy log"),
    ("Abrir", "Open"),
    ("Cambiar…", "Change…"),
    ("Elegir…", "Choose…"),
    ("sin elegir", "not selected"),
    ("automático", "automatic"),
    ("Automático", "Automatic"),
    ("activado", "on"),
    ("desactivado", "off"),
    ("Activado", "On"),
    ("Desactivado", "Off"),
    ("Sí", "Yes"),
    ("No", "No"),
    ("Nunca", "Never"),
    ("Siempre", "Always"),
    ("al día", "up to date"),
    ("buscando…", "checking…"),
    ("no se pudo comprobar", "could not check"),
    ("sin instalar", "not installed"),
    ("sin preparar", "not prepared"),
    ("preparado", "prepared"),
    ("faltan: {}", "missing: {}"),
    ("todas instaladas", "all installed"),
    ("No disponible", "Not available"),
    ("Recomendado", "Recommended"),
    ("Calidad", "Quality"),
    ("Equilibrado", "Balanced"),
    ("Rendimiento", "Performance"),
    ("Máximo rendimiento", "Ultra performance"),
    ("Desactivado", "Off"),
    ("Bajo", "Low"),
    ("Medio", "Medium"),
    ("Alto", "High"),
    ("Máximo", "Max"),
    // Inicio
    ("Elige el ejecutable del título", "Choose the title executable"),
    (
        "Selecciona el ejecutable del título. Solo se lee para lanzarlo.",
        "Select the title executable. It is only read to launch it.",
    ),
    ("Instalar larp", "Install larp"),
    (
        "Descarga el paquete Linux/Proton oficial, lo coloca en su carpeta y prepara el prefijo de Proton.",
        "Downloads the official Linux/Proton package, places it in its folder and prepares the Proton prefix.",
    ),
    ("Preparar el prefijo", "Prepare the prefix"),
    (
        "Ya está instalado. Falta crear el prefijo de Proton e instalar el d3dcompiler nativo.",
        "It is installed. The Proton prefix and the native d3dcompiler still need to be prepared.",
    ),
    ("Todo listo para jugar", "Ready to play"),
    (
        "El título tarda un poco en abrir su ventana. La primera partida compila shaders y puede tardar más.",
        "The title takes a moment to open its window. The first run compiles shaders and may take longer.",
    ),
    ("Jugar", "Play"),
    ("Instalar", "Install"),
    ("Preparar", "Prepare"),
    ("Cambiar ejecutable", "Change executable"),
    ("Elegir ejecutable", "Choose executable"),
    ("Ajustes de imagen", "Image settings"),
    ("Actualizar a {}", "Update to {}"),
    ("Actualizar", "Update"),
    ("Ver actualización", "View update"),
    ("Tu equipo", "Your PC"),
    ("GPU", "GPU"),
    ("Proton", "Proton"),
    ("Título", "Title"),
    ("Instalación", "Installation"),
    ("Versión", "Version"),
    ("Actualización", "Update"),
    ("Dependencias", "Dependencies"),
    ("Prefijo", "Prefix"),
    ("Caché", "Cache"),
    ("Ruta", "Path"),
    ("Detalles", "Details"),
    ("Ejecutable del título", "Title executable"),
    ("Carpeta de instalación", "Install folder"),
    ("Datos y partidas", "Data and saves"),
    ("Registro del título", "Title log"),
    ("Idioma de la interfaz", "Interface language"),
    // Trabajo
    ("Instalando larp", "Installing larp"),
    ("Actualizando larp", "Updating larp"),
    ("Preparando el prefijo", "Preparing the prefix"),
    ("Jugando", "Playing"),
    ("Trabajando…", "Working…"),
    ("Paso {} de {}", "Step {} of {}"),
    ("Tiempo:", "Time:"),
    (
        "Puedes seguir usando el equipo; deja el lanzador abierto hasta que termine.",
        "You can keep using the PC; leave the launcher open until it finishes.",
    ),
    (
        "Puedes cerrar el lanzador: el título seguirá abierto.",
        "You can close the launcher: the title will keep running.",
    ),
    ("Detalles técnicos", "Technical details"),
    ("La instalación se detuvo", "The installation stopped"),
    (
        "«{}» terminó con errores. Suele bastar con reintentar; si vuelve a fallar, el registro dice por qué.",
        "“{}” finished with errors. Retrying usually helps; if it fails again, the log says why.",
    ),
    ("Abrir Mantenimiento", "Open Maintenance"),
    // Ajustes
    ("Aplicación", "Application"),
    ("Imagen", "Image"),
    ("Entrada", "Input"),
    ("Rendimiento", "Performance"),
    ("Avanzado", "Advanced"),
    ("Instalar y actualizar", "Install and update"),
    ("Perfil de consola", "Console profile"),
    ("el plan de memoria del título", "the title's memory plan"),
    ("Perfil alto", "High profile"),
    ("Perfil bajo", "Low profile"),
    ("Modo de pantalla", "Display mode"),
    ("Ventana", "Windowed"),
    ("Sin bordes", "Borderless"),
    ("Pantalla completa", "Fullscreen"),
    ("Límite de FPS", "FPS cap"),
    ("Fotogramas por segundo del título", "the title's frames per second"),
    ("Upscaler", "Upscaler"),
    ("Ninguno", "None"),
    ("Calidad del upscaler", "Upscaler quality"),
    ("Generación de fotogramas", "Frame generation"),
    ("Reflex", "Reflex"),
    ("HDR", "HDR"),
    ("Brillo (EV)", "Brightness (EV)"),
    ("Saltar intro", "Skip intro"),
    ("Resolución", "Resolution"),
    (
        "Déjala en automático. Forzarla puede hacer que el título aborte al arrancar.",
        "Leave it on automatic. Forcing it can make the title abort at startup.",
    ),
    ("Controles", "Controls"),
    ("Ratón y teclado", "Mouse and keyboard"),
    ("Mando", "Titlepad"),
    ("Estilo de botones", "Button prompts"),
    ("Teclas de PC", "PC keys"),
    ("Sensibilidad del ratón", "Mouse sensitivity"),
    ("Invertir eje Y", "Invert Y axis"),
    ("Conducción con teclado", "Keyboard driving"),
    ("Gatillos DualSense", "DualSense triggers"),
    ("Hilos de precarga", "Preload threads"),
    ("Hilos de DirectStorage", "DirectStorage threads"),
    ("Staging de DirectStorage (MB)", "DirectStorage staging (MB)"),
    ("Presupuesto de texturas", "Texture budget"),
    (
        "stream_budget de options.ini. Bájalo si la VRAM se llena.",
        "options.ini stream_budget. Lower it if VRAM fills up.",
    ),
    ("Proveedor de GPU", "GPU vendor"),
    ("Idioma del título", "Title language"),
    ("Carpeta de datos", "Data folder"),
    (
        "Déjala vacía para usar ~/.local/share/larp. Cambiarla no mueve las partidas.",
        "Leave empty to use ~/.local/share/larp. Changing it does not move your saves.",
    ),
    ("Carpeta de DLSS", "DLSS folder"),
    (
        "Carpeta con tu nvngx_dlss.dll. Opcional; el paquete ya trae uno.",
        "Folder with your nvngx_dlss.dll. Optional; the package already ships one.",
    ),
    ("Variables extra", "Extra variables"),
    (
        "Una por línea, con formato CLAVE=valor. Se añaden tal cual a linux.env.",
        "One per line, as KEY=value. They are added verbatim to linux.env.",
    ),
    ("Abrir linux.env", "Open linux.env"),
    ("Cerrar el lanzador al jugar", "Close the launcher when playing"),
    ("Avisar de actualizaciones", "Notify about updates"),
    ("Actualizar al abrir", "Update on launch"),
    ("Canal de actualizaciones", "Update channel"),
    ("Estable", "Stable"),
    ("Incluir betas", "Include betas"),
    // Mantenimiento
    (
        "Reparar la instalación, preparar Proton o limpiar la caché",
        "Repair the installation, prepare Proton or clear the cache",
    ),
    ("Instalar / reparar", "Install / repair"),
    (
        "Descarga otra vez el paquete FULL y lo extrae sobre la instalación actual. Conserva partidas y caché.",
        "Downloads the FULL package again and extracts it over the current install. Keeps saves and cache.",
    ),
    ("Preparar Proton", "Prepare Proton"),
    (
        "Crea el prefijo, instala el d3dcompiler nativo y enlaza las DLL de DLSS. Tarda unos minutos la primera vez.",
        "Creates the prefix, installs the native d3dcompiler and links the DLSS DLLs. Takes a few minutes the first time.",
    ),
    ("Comprobar estado", "Check status"),
    (
        "Ejecuta setup.sh --check y muestra qué falta sin modificar nada.",
        "Runs setup.sh --check and shows what is missing without changing anything.",
    ),
    ("Limpiar caché de shaders", "Clear shader cache"),
    (
        "Borra los pipelines y shaders compilados. No toca las partidas. La próxima partida tardará más.",
        "Deletes compiled pipelines and shaders. Saves are untouched. The next run will take longer.",
    ),
    ("Activar DLSS del paquete", "Enable bundled DLSS"),
    (
        "Copia nvngx_dlss.dll del paquete a la carpeta de DLSS para que run.sh lo detecte.",
        "Copies the package's nvngx_dlss.dll into the DLSS folder so run.sh can detect it.",
    ),
    ("Editar controles", "Edit controls"),
    (
        "Crea controls.ini a partir del ejemplo y lo abre en tu editor.",
        "Creates controls.ini from the example and opens it in your editor.",
    ),
    ("Abrir carpeta", "Open folder"),
    ("Exportar partidas", "Export saves"),
    (
        "Guarda un ZIP con saves y storage. No se sube a ninguna parte.",
        "Saves a ZIP with saves and storage. Nothing is uploaded anywhere.",
    ),
    ("Reinstalar desde cero", "Reinstall from scratch"),
    (
        "Borra la carpeta de instalación y vuelve a descargar el paquete FULL. Se pierden mods y controls.ini.",
        "Deletes the install folder and downloads the FULL package again. Mods and controls.ini are lost.",
    ),
    ("Pulsa otra vez para confirmar", "Click again to confirm"),
    ("Instalación eliminada", "Installation removed"),
    ("Abrir registro", "Open log"),
    ("Abrir datos", "Open data"),
    ("Abrir título", "Open title"),
    ("Abrir instalación", "Open install"),
    ("Abrir linux.env", "Open linux.env"),
    // Registro
    ("Lanzador", "Launcher"),
    (
        "Lo que ha hecho el lanzador. Útil para informar de un fallo.",
        "What the launcher has done. Useful when reporting a bug.",
    ),
    ("Buscar…", "Search…"),
    ("Solo errores", "Errors only"),
    ("Actualizar", "Refresh"),
    ("(vacío)", "(empty)"),
    // Mensajes
    ("no es una carpeta de título válida: {}", "not a valid title folder: {}"),
    ("ejecutable del título guardado", "title executable saved"),
    ("no pude guardar la configuración: {}", "could not save settings: {}"),
    ("instalación completada", "installation completed"),
    ("actualización completada", "update completed"),
    ("prefijo preparado", "prefix prepared"),
    ("no pude preparar el prefijo: {}", "could not prepare the prefix: {}"),
    ("caché borrada", "cache cleared"),
    ("no pude borrar la caché: {}", "could not clear the cache: {}"),
    ("DLSS activado", "DLSS enabled"),
    ("no pude activar DLSS: {}", "could not enable DLSS: {}"),
    ("partidas exportadas a {}", "saves exported to {}"),
    ("no pude exportar las partidas: {}", "could not export saves: {}"),
    ("no hay partidas que exportar", "there are no saves to export"),
    ("título lanzado", "title launched"),
    ("no pude lanzar el título: {}", "could not launch the title: {}"),
    (
        "falta umu-run o winetricks; instálalos en Mantenimiento",
        "umu-run or winetricks is missing; install them in Maintenance",
    ),
    (
        "no encuentro Proton; instala Proton Experimental desde Steam o elige otro en Ajustes",
        "no Proton installation found; install Proton Experimental from Steam or choose one in Settings",
    ),
    (
        "el título ya está en marcha",
        "the title is already running",
    ),
    ("trabajo cancelado", "job cancelled"),
    ("no pude comprobar actualizaciones: {}", "could not check for updates: {}"),
    ("hay una versión nueva: {}", "a new version is available: {}"),
    ("no pude descargar: {}", "could not download: {}"),
    ("no pude extraer: {}", "could not extract: {}"),
    ("no pude escribir linux.env: {}", "could not write linux.env: {}"),
    ("no es un ZIP válido: {}", "not a valid ZIP: {}"),
    ("el paquete no contiene la carpeta Larp", "the package does not contain the Larp folder"),
    ("dependencias del sistema", "system dependencies"),
    (
        "Se instalarán con pkexec (pedirá tu contraseña).",
        "They will be installed with pkexec (it will ask for your password).",
    ),
    (
        "Instala estas dependencias con tu gestor de paquetes y vuelve a intentarlo.",
        "Install these dependencies with your package manager and try again.",
    ),
    ("Instalar dependencias", "Install dependencies"),
    (
        "umu-run y winetricks son necesarios para crear el prefijo de Proton.",
        "umu-run and winetricks are required to create the Proton prefix.",
    ),
    (
        "No hay Proton instalado. Instala Proton Experimental desde Steam.",
        "No Proton is installed. Install Proton Experimental from Steam.",
    ),
    ("Activar", "Enable"),
    ("Actualizar larp", "Update larp"),
    ("Archivos de configuración", "Configuration files"),
    ("Comprobar", "Check"),
    ("Editar", "Edit"),
    ("Exportar", "Export"),
    ("Instalando dependencias", "Installing dependencies"),
    ("Limpiar caché", "Clear cache"),
    ("Partidas", "Saves"),
    ("Registro del trabajo", "Job log"),
    ("Reinstalar", "Reinstall"),
    (
        "Sin trabajo reciente en esta sesión.",
        "No recent work in this session.",
    ),
    ("Automático (del título)", "Automatic (title default)"),
    ("Automático (75 %)", "Automatic (75%)"),
    ("Automática", "Automatic"),
    ("Generador", "Generator"),
    ("backend que crea los fotogramas", "backend that creates the frames"),
    (
        "W/S acelerar y frenar, Shift/Ctrl inclinarse",
        "W/S accelerate and brake, Shift/Ctrl lean",
    ),
    (
        "LARP_LANGUAGE; auto sigue al sistema",
        "LARP_LANGUAGE; auto follows the system",
    ),
    ("linux.env y controls.ini", "linux.env and controls.ini"),
    (
        "instalación, datos, configuración y registro",
        "install, data, settings and log",
    ),
    ("Descargando el paquete…", "Downloading the package…"),
    ("Extrayendo y copiando…", "Extracting and copying…"),
    ("Guardando la configuración…", "Saving configuration…"),
    ("Listo", "Ready"),
    ("Preparando…", "Preparing…"),
    ("Descargar", "Download"),
    ("Configurar", "Configure"),
    ("instalada", "installed"),
    ("elegido", "selected"),
    ("preparado · d3dcompiler nativo", "prepared · native d3dcompiler"),
    (
        "preparado · d3dcompiler de Wine",
        "prepared · Wine d3dcompiler",
    ),
    (
        "Prefijo preparado · d3dcompiler nativo",
        "Prefix prepared · native d3dcompiler",
    ),
    (
        "Prefijo preparado · d3dcompiler de Wine (sin ray tracing)",
        "Prefix prepared · Wine d3dcompiler (no ray tracing)",
    ),
    ("Prefijo sin preparar", "Prefix not prepared"),
    (
        "DLSS activo en la carpeta de datos.",
        "DLSS is active in the data folder.",
    ),
    ("Salida de larp.exe (play.log).", "larp.exe output (play.log)."),
    ("líneas", "lines"),
    ("Instalar desde archivo", "Install from file"),
    ("Instalando desde ZIP", "Installing from ZIP"),
    ("Elegir ZIP…", "Choose ZIP…"),
    (
        "un ZIP FULL o UPDATE ya descargado; no hace falta red",
        "a FULL or UPDATE ZIP already downloaded; no network needed",
    ),
    ("Versión a instalar", "Version to install"),
    (
        "se usa al instalar o reparar; vacío = última",
        "used when installing or repairing; empty = latest",
    ),
    ("Cargando versiones…", "Loading versions…"),
    ("Actualizar lista", "Refresh list"),
    (
        "cambiar de versión puede requerir limpiar la caché de shaders",
        "changing version may require clearing the shader cache",
    ),
    ("Cambiar versión", "Change version"),
    ("Se instalará {}", "Will install {}"),
    (
        "No se pudo cargar la lista de versiones; se usará la elegida o la última.",
        "Could not load the version list; the selected or latest version will be used.",
    ),
    ("Ninguno (deja el upscaler del título)", "None (leave the title's upscaler)"),
    (
        "Limpiar caché al cambiar de versión",
        "Clear cache when changing version",
    ),
    (
        "evita mezclar pipelines de versiones distintas",
        "avoids mixing pipelines from different versions",
    ),
    (
        "La versión instalada es v{}; la elegida para instalar es v{}.",
        "Installed version is v{}; the one selected to install is v{}.",
    ),
    (
        "En RDNA2/8 GB, FSR4 puede dejar el titleplay en negro. Si pasa, elige Ninguno.",
        "On RDNA2/8 GB, FSR4 can leave titleplay black. If it happens, choose None.",
    ),
    (
        "limpiando la caché de shaders porque cambia la versión",
        "clearing the shader cache because the version changes",
    ),
    (
        "aviso: se instaló v{} pero se esperaba v{}",
        "warning: v{} was installed but v{} was expected",
    ),
    (
        "cierra el título antes de cambiar la instalación",
        "close the title before changing the installation",
    ),
    ("AMD test", "AMD test"),
    ("Abrir configuración de gráficos", "Open graphics settings"),
    ("Archivos y carpetas", "Files and folders"),
    ("Canal", "Channel"),
    ("Fuente", "Source"),
    ("Comprobar perfil NVIDIA", "Check NVIDIA profile"),
    ("Desactivada", "Off"),
    (
        "Descarga el paquete FULL del canal elegido y lo copia encima. Conserva data, cache, mods y controls.ini.",
        "Downloads the FULL package from the selected channel and copies it over. Keeps data, cache, mods and controls.ini.",
    ),
    (
        "Descarga el paquete Windows, lo coloca en su carpeta y prepara la configuración.",
        "Downloads the Windows package, places it in its folder and prepares the configuration.",
    ),
    ("Limpiando la caché de shaders…", "Clearing the shader cache…"),
    ("Perfil de shaders NVIDIA", "NVIDIA shader profile"),
    ("Primera persona", "First person"),
    ("Quitar perfil NVIDIA", "Remove NVIDIA profile"),
    ("Reparar instalación", "Repair installation"),
    ("Ver", "View"),
    ("todavía no hay instalación", "no installation yet"),
    ("Última", "Latest"),
    (
        "No pude detectar la GPU; el perfil alto/bajo se elige a mano en Ajustes.",
        "Could not detect the GPU; choose the high/low profile manually in Settings.",
    ),
    ("ejecutable del título guardado", "title executable saved"),
    ("no es un ejecutable válido: {}", "not a valid executable: {}"),
    (
        "El perfil bajo está pensado para 6–12 GB de VRAM; con más memoria el perfil alto rinde mejor.",
        "The low profile is meant for 6–12 GB of VRAM; with more memory the high profile performs better.",
    ),
    ("Perfil de rendimiento", "Performance profile"),
    ("Mando (A/B/X/Y)", "Gamepad (A/B/X/Y)"),
    ("Mando (símbolos)", "Gamepad (symbols)"),
    // Menú de mods (Z-ROX)
    ("Menú de mods (Z-ROX)", "Mod menu (Z-ROX)"),
    ("Menú de mods", "Mod menu"),
    (
        "Al jugar se lanza Z-ROX.exe junto con el título",
        "While playing, Z-ROX.exe is launched together with the title",
    ),
    (
        "Se copia dentro de la carpeta de larp, en modmenu/",
        "Copied inside the larp folder, under modmenu/",
    ),
    ("instalado", "installed"),
    ("no instalado", "not installed"),
    ("Quitar", "Remove"),
    ("Tecla del menú", "Menu key"),
    (
        "Se guarda en zrox.toml, junto al título",
        "Saved in zrox.toml, next to the title",
    ),
    ("Ninguna (solo mando)", "None (gamepad only)"),
    (
        "Instala el menú de mods para poder usarlo al jugar.",
        "Install the mod menu to use it while playing.",
    ),
    (
        "Al jugar se abre con la tecla elegida o con RB + D-pad izquierda.",
        "While playing it opens with the chosen key or RB + D-pad left.",
    ),
    ("menú de mods instalado", "mod menu installed"),
    (
        "no pude instalar el menú de mods: {}",
        "could not install the mod menu: {}",
    ),
    ("menú de mods eliminado", "mod menu removed"),
    (
        "no pude eliminar el menú de mods: {}",
        "could not remove the mod menu: {}",
    ),
    (
        "no pude escribir {} junto al título: {}",
        "could not write {} next to the title: {}",
    ),
    (
        "no pude lanzar el menú de mods: {}",
        "could not launch the mod menu: {}",
    ),
    (
        "no instalado — instálalo en Ajustes",
        "not installed — install it in Settings",
    ),
    (
        "activado — se abre con RB + D-pad izquierda",
        "on — opens with RB + D-pad left",
    ),
    (
        "activado — se abre con {} o RB + D-pad izquierda",
        "on — opens with {} or RB + D-pad left",
    ),
    ("Instalar…", "Install…"),
];
