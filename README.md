# Larp Launcher

Instalador, actualizador y configurador gráfico para los paquetes de [larp-more-better](https://github.com/larp-more-better/larp-more-better), en Linux y Windows. Es la fuente oficial actual: el repositorio anterior (`gamingwithhomie/larp`) fue retirado por DMCA.

## Alcance

- Este repositorio **solo contiene la interfaz gráfica**.
- **No incluye** el port `larp`, el título, archivos del título, código del título ni assets propietarios.
- La app descarga y ejecuta los paquetes que publican los repositorios soportados. Tú aportas tu propia copia del título.
- No está afiliada ni respaldada por los autores de `larp` ni por los titulares del título.

**Soporte actual:** repositorio oficial [larp-more-better](https://github.com/larp-more-better/larp-more-better), que publica un único paquete para todas las GPU.

**Nota (v0.3.0):** se eliminó el perfil `larp-amd` (su repositorio fue retirado por DMCA). Si tenías una instalación del fork, bórrala e instala de nuevo desde `larp-more-better`; el lanzador no reutiliza esas carpetas.

## Plataformas

| Plataforma | Paquete | Carpeta |
| --- | --- | --- |
| Linux / Proton | `Larp-Launcher-x86_64.AppImage` | `launcher/` |
| Windows 10/11 x64 | `Larp-Launcher-Windows-x86_64.zip` | `windows/` |

## Qué hace

- **Instalar / reparar**: descarga el paquete del perfil elegido, lo extrae y lo copia en la carpeta de instalación. Conserva los datos de usuario que ya existan.
- **Actualizar**: descarga el paquete completo más reciente (los `dropin` del repositorio actual van atados a una versión concreta y no se aplican a ciegas).
- **Elegir versión**: última o cualquier release que tenga paquete para la plataforma.
- **Configurar**: perfil alto/bajo, Proton (Linux), GPU, modo de pantalla, upscaler, calidad, generación de fotogramas, Reflex, HDR, exposición, resolución, primera persona, controles, prompts, sensibilidad, mando, DirectStorage, hilos de precarga, idioma y opciones avanzadas.
- **Linux**: detecta `umu-run`/`winetricks` y Proton; lanza mediante `linux/run.sh` en instalaciones antiguas y, con los paquetes actuales (que no traen scripts de Linux), lanza `bin/larp.exe` directamente con Proton.
- **Windows**: detecta NVIDIA/AMD, permite aplicar el perfil de shaders NVIDIA (con UAC), genera un script de lanzamiento y escribe el log del título. Usa el paquete completo de `larp-more-better` (un único paquete para todas las GPU).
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
2. En **Ajustes**, elige Proton y versión.
3. **Instalar**.
4. **Jugar**.

### Windows

1. Descomprime `Larp-Launcher-Windows-x86_64.zip`.
2. Ejecuta `LarpLauncher.exe`.
3. Elige el **ejecutable del título**.
4. Elige versión, **Instalar** y después **Jugar**.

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
| Instalación | La carpeta elegida (por defecto `~/Larp`) |
| Configuración | `~/.config/larp/linux.env` |
| Preferencias | `~/.config/larp-launcher/config.toml` |
| Datos y partidas | `~/.local/share/larp` |
| Caché | `~/.cache/larp` |
| Log del lanzador | `~/.cache/larp-launcher/launcher.log` |
| Log del título | `~/.local/share/larp/play.log` |

### Windows

| Qué | Dónde |
| --- | --- |
| Instalación | La carpeta elegida (por defecto `%USERPROFILE%\Larp`) |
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
./larp-launcher --install --larp-version 0.8.1
./larp-launcher --update
./larp-launcher --check --json
```

`--dir` cambia la carpeta de instalación. `--larp-version` elige una versión concreta. `LARP_LINUX_CONFIG` permite usar otro `linux.env`.

## Cómo funciona

1. Consulta los releases del repositorio oficial.
2. Descarga el paquete completo elegido.
3. Extrae en una carpeta temporal y copia sobre la instalación, conservando los datos de usuario.
4. Escribe la configuración y prepara el lanzamiento.
5. Lanza el paquete con el entorno configurado.

La app no modifica el código del port ni del título. Solo genera configuración y scripts de lanzamiento.

## Créditos y licencia

- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)**, GPL-3.0-or-later. Fuente oficial actual de los paquetes; el repositorio anterior `gamingwithhomie/larp` fue retirado por DMCA.
- Interfaz basada en **[Victory-xmem-tux](https://github.com/TuxArchi/Victory-xmem-tux)** (TuxArchi), GPL-3.0-or-later. De ahí vienen el lenguaje visual, el tema, los componentes egui y parte de la estructura de trabajos.
- Tipografía [Geist](https://github.com/vercel/geist-font), SIL Open Font License.
- Iconos [Remix Icon](https://remixicon.com), Apache-2.0.

Este proyecto se publica bajo **GPL-3.0-or-later**. Consulta `LICENSE` y `CREDITS.md`.
