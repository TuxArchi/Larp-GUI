# Larp Launcher

Instalador, actualizador y configurador gráfico para los paquetes de [larp](https://github.com/gamingwithhomie/larp), en Linux y Windows. Incluye un perfil opcional para el fork AMD [larp-amd](https://github.com/iceboerg00/larp-amd).

## Alcance

- Este repositorio **solo contiene la interfaz gráfica**.
- **No incluye** el port `larp`, el título, archivos del título, código del título ni assets propietarios.
- La app descarga y ejecuta los paquetes que publican los repositorios soportados. Tú aportas tu propia copia del título.
- No está afiliada ni respaldada por los autores de `larp`, por los autores de `larp-amd` ni por los titulares del título.

**Soporte actual:** repositorio oficial de `larp` y perfil opcional `larp-amd`.

**Roadmap (sin fecha):** otros forks podrían añadirse como perfiles. Cada uno necesita su propio perfil y validación; no se mezclan paquetes entre perfiles.

## Plataformas

| Plataforma | Paquete | Carpeta |
| --- | --- | --- |
| Linux / Proton | `Larp-Launcher-x86_64.AppImage` | `launcher/` |
| Windows 10/11 x64 | `Larp-Launcher-Windows-x86_64.zip` | `windows/` |

## Qué hace

- **Perfiles**: `official` (por defecto) y `larp-amd` (opt-in). Cada perfil usa su propia carpeta y su propio estado de versión.
- **Instalar / reparar**: descarga el paquete del perfil y canal elegidos, lo extrae y lo copia en la carpeta de instalación. Conserva los datos de usuario que ya existan.
- **Actualizar**: usa el paquete de actualización del canal cuando existe; si no, el completo.
- **Elegir versión**: última o cualquier release del perfil que tenga paquete para la plataforma.
- **Configurar**: perfil alto/bajo, Proton (Linux), GPU, modo de pantalla, upscaler, calidad, generación de fotogramas, Reflex, HDR, exposición, resolución, primera persona, controles, prompts, sensibilidad, mando, DirectStorage, hilos de precarga, idioma y opciones avanzadas.
- **Linux**: prepara el entorno de Proton con los scripts oficiales, detecta `umu-run`/`winetricks` y Proton, y lanza mediante `linux/run.sh`.
- **Windows**: detecta NVIDIA/AMD, permite aplicar el perfil de shaders NVIDIA (con UAC), genera un script de lanzamiento y escribe el log del título. En el perfil oficial usa los canales `windows-nvidia` (estable) y `windows-amd` (test); en `larp-amd` usa los paquetes completos del fork.
- **Perfil `larp-amd`**: descarga los paquetes del fork `iceboerg00/larp-amd`, con sus opciones propias (`heap_first_lane`, `wave_lanes`, `fsr_fg_version`, `darner_mouse`, `gpu_debug`). En Linux se le añade el runner Linux/Proton oficial. Es un fork de la comunidad: revísalo antes de usarlo.
- **Mantenimiento**: limpiar la caché, editar controles, exportar partidas a ZIP, abrir carpetas y consultar registros.
- **Seguridad**: no permite instalar, actualizar ni limpiar la caché mientras el título está en ejecución.

## Requisitos

### Linux

- Linux x86_64 con X11 o Wayland.
- **Proton** instalado desde Steam (Proton Experimental o GE-Proton).
- `umu-run` y `winetricks` para preparar el prefijo.
  - Arch: `sudo pacman -S --needed umu-launcher winetricks cabextract`
  - Otras distribuciones: usa su gestor de paquetes.
- Tu copia del título.

### Windows

- Windows 10/11 de 64 bits.
- PowerShell (incluido en Windows).
- Drivers de NVIDIA o AMD.
- Tu copia del título.
- El `.exe` no está firmado: SmartScreen puede pedir **Más información → Ejecutar de todas formas**.

## Uso

### Linux

```sh
chmod +x Larp-Launcher-x86_64.AppImage
./Larp-Launcher-x86_64.AppImage
```

1. Elige el **ejecutable del título**.
2. En **Ajustes**, elige perfil (`official` o `larp-amd`), Proton y versión.
3. **Instalar**.
4. **Jugar**.

### Windows

1. Descomprime `Larp-Launcher-Windows-x86_64.zip`.
2. Ejecuta `LarpLauncher.exe`.
3. Elige el **ejecutable del título**.
4. Elige perfil: `official` (con canal Automático, NVIDIA estable o AMD test) o `larp-amd`.
5. Elige versión, **Instalar** y después **Jugar**.

## Ajustes importantes

| Ajuste | Para qué |
| --- | --- |
| **Perfil alto / bajo** | El perfil bajo está pensado para menos VRAM; el alto para equipos con más memoria. |
| **Presupuesto de texturas** | `stream_budget` del paquete. Bájalo si la VRAM se llena. |
| **Upscaler** | Automático, Ninguno, DLSS, FSR o DittoSR. En GPUs AMD antiguas de 8 GB, FSR4 puede dejar la escena en negro; usa **Ninguno**. |
| **Modo de pantalla** | Ventana, sin bordes o pantalla completa. |
| **Cerrar el lanzador al jugar** | Libera el lanzador y deja el título en su propia sesión. |
| **Limpiar caché al cambiar de versión** | Evita mezclar pipelines de versiones distintas. |

Las claves de Linux se escriben en `~/.config/larp/linux.env`; las de Windows se generan en el script de lanzamiento. Las claves que no gestiona el lanzador se conservan.

## Rutas

### Linux

| Qué | Dónde |
| --- | --- |
| Instalación | La carpeta elegida (por defecto `~/Larp`; `larp-amd` usa `~/Larp-AMD`) |
| Configuración | `~/.config/larp/linux.env` |
| Preferencias | `~/.config/larp-launcher/config.toml` |
| Datos y partidas | `~/.local/share/larp` |
| Caché | `~/.cache/larp` |
| Log del lanzador | `~/.cache/larp-launcher/launcher.log` |
| Log del título | `~/.local/share/larp/play.log` |

### Windows

| Qué | Dónde |
| --- | --- |
| Instalación | La carpeta elegida (por defecto `%USERPROFILE%\Larp`; `larp-amd` usa `%USERPROFILE%\Larp-AMD`) |
| Caché | `<instalación>\cache` |
| Datos y partidas | `<instalación>\data` |
| Log del título | `<instalación>\logs\play.log` |
| Preferencias | `%APPDATA%\larp-launcher\config.toml` |
| Log del lanzador | `%LOCALAPPDATA%\larp-launcher\launcher.log` |

## Compilar

### Linux

```sh
cargo build --release --manifest-path launcher/Cargo.toml
./build-appimage.sh
```

### Windows

Desde Windows:

```powershell
cargo build --release --manifest-path windows/Cargo.toml
.\windows\target\release\LarpLauncher.exe
```

Desde Linux con MinGW:

```sh
./windows/build-windows.sh
```

Genera `windows/Larp-Launcher-Windows-x86_64.zip`.

## CLI (Linux)

```sh
./larp-launcher --check
./larp-launcher --install
./larp-launcher --install --larp-version 1.1.4
./larp-launcher --install --profile larp-amd
./larp-launcher --update
./larp-launcher --check --json
```

`--dir` cambia la carpeta de instalación. `--profile official|larp-amd` elige el perfil. `--larp-version` elige una versión concreta. `LARP_LINUX_CONFIG` permite usar otro `linux.env`.

## Cómo funciona

1. Consulta los releases del perfil elegido.
2. Descarga el paquete del canal y la plataforma elegidos.
3. Extrae en una carpeta temporal y copia sobre la instalación, conservando los datos de usuario.
4. En `larp-amd` sobre Linux, añade el runner Linux/Proton oficial.
5. Escribe la configuración y prepara el lanzamiento.
6. Lanza el paquete con el entorno configurado.

La app no modifica el código del port ni del título. Solo genera configuración y scripts de lanzamiento.

## Créditos y licencia

- **[larp](https://github.com/gamingwithhomie/larp)**, GPL-3.0-or-later.
- **[larp-amd](https://github.com/iceboerg00/larp-amd)**, fork de la comunidad, GPL-3.0-or-later.
- Interfaz basada en **[Victory-xmem-tux](https://github.com/TuxArchi/Victory-xmem-tux)** (TuxArchi), GPL-3.0-or-later. De ahí vienen el lenguaje visual, el tema, los componentes egui y parte de la estructura de trabajos.
- Tipografía [Geist](https://github.com/vercel/geist-font), SIL Open Font License.
- Iconos [Remix Icon](https://remixicon.com), Apache-2.0.

Este proyecto se publica bajo **GPL-3.0-or-later**. Consulta `LICENSE` y `CREDITS.md`.
