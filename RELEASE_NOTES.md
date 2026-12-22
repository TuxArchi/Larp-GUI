# Larp Launcher v0.3.0

Novena versión pública de **Larp Launcher**, la interfaz gráfica para instalar, actualizar y configurar paquetes de `larp` en Linux y Windows.

## Novedades de v0.3.0

- **Cambio de fuente oficial**: el lanzador descarga ahora de [larp-more-better](https://github.com/larp-more-better/larp-more-better). El repositorio anterior (`gamingwithhomie/larp`) y el fork `larp-amd` (`iceboerg00/larp-amd`) fueron retirados por DMCA.
  - Paquete único `LarpMoreBetter-<versión>.zip` para todas las GPU (ya no hay canales NVIDIA/AMD).
  - El `BUILD.txt` pasa a `bin/`.
  - En Linux el título se lanza con Proton directamente (`bin/larp.exe` vía `umu-run`), porque el paquete actual no trae `linux/run.sh`.
  - Las actualizaciones usan siempre el paquete completo: los `dropin` del repositorio van atados a una versión concreta y no se aplican a ciegas.
- **Perfil `larp-amd` eliminado**: su repositorio fue retirado por DMCA y el lanzador ya no lo descarga. Se quitaron el selector de perfil, sus opciones propias (`heap_first_lane`, `wave_lanes`, `fsr_fg_version`, `darner_mouse`, `gpu_debug`) y la carpeta aparte `Larp-AMD`.
  - **Migración**: si tenías una instalación del fork, bórrala e instala de nuevo desde `larp-more-better`; el lanzador no reutiliza esas carpetas antiguas.
  - Las instalaciones antiguas (1.1.x) se conservan: al actualizar, el lanzador ofrece migrar al paquete nuevo aunque la versión parezca «más nueva».
- **Menú de mods (Z-ROX)**: se restaura `zrox-pad.exe`, que faltaba en la copia de Windows y rompía la compilación del `.exe`.

## Novedades de v0.2.6

Octava versión pública de **Larp Launcher**, la interfaz gráfica para instalar, actualizar y configurar paquetes de `larp` en Linux y Windows.

- **Menú de mods (Z-ROX)**: nuevo ajuste opcional para jugar con el menú de mods Z-ROX, integrado en el lanzador en Linux y Windows.
  - **Instalación desde Ajustes**: en *Ajustes → Menú de mods (Z-ROX)* puedes instalar (o reinstalar y quitar) el menú; se copia dentro de la carpeta de larp, en `modmenu/`.
  - **Tecla configurable**: eliges con qué tecla se abre el menú (`F1`…`F12` o ninguna, para abrirlo solo con RB + D-pad izquierda). La tecla se guarda en `zrox.toml`, junto al ejecutable del título.
  - **Interruptor en Inicio**: en la pantalla de Inicio puedes activar o desactivar el menú de mods con un interruptor, y ver su estado (instalado/no instalado, tecla actual).
  - **Arranque automático**: al lanzar el título, si el menú está activado y instalado, el lanzador arranca primero el juego, espera a que esté en marcha y luego inicia el puente del mando y `Z-ROX.exe` (en Linux con el mismo Proton y prefijo que el título; en Windows de forma nativa). El menú se inyecta solo.

### Correcciones y estabilidad del menú de mods

- **Linux: orden de arranque correcto.** El lanzador inicia primero el título, espera a `larp.exe` y después arranca Z-ROX. Cada `umu-run` crea un contenedor distinto: si Z-ROX arrancaba antes, su wineserver quedaba en otro *user namespace* y no podía leer la memoria del juego (`ReadProcessMemory` fallaba y Z-ROX se quedaba en «waiting for the game»). También se limpian Z-ROX y wineserver de sesiones anteriores.
- **Mando: puente `zrox-pad.exe`.** Z-ROX espera que el host (VIctory) publique una página con los botones del mando. Larp no la crea, así que al abrir el menú el mod dejaba de ver el mando y el juego recibía los botones. El lanzador ahora instala y arranca `zrox-pad.exe`, que crea esa página y publica el estado real del mando por XInput. El menú se abre con **RB + D-pad izquierda** y se maneja con **D-pad, A, B, LB y RB**, también con `menu = "none"` (sin tecla).
- **Windows: mismas correcciones.** El lanzador espera a `larp.exe`, arranca el puente del mando y Z-ROX, y usa la carpeta del título como directorio de trabajo para que Z-ROX encuentre el ejecutable del juego.
- **Z-ROX encuentra el juego.** Se lanza con la carpeta del título como directorio de trabajo; si no puede leer la línea de comandos del host, busca `game_scarlett_master.exe` allí en vez de abrir un diálogo.
- **Store del trainer.** Se crea `mods\zrox-trainer` junto al ejecutable del juego antes de inyectar; `CreateDirectoryW` no crea la carpeta padre `mods`, y sin ella fallaba `store: file error: can't create the mod's folder`. Ahora se guardan los outfits aprendidos y los ajustes.
- **Cerrar al jugar.** Con el menú de mods activado, el lanzador permanece abierto hasta que el juego arranca y se lanzan el puente y Z-ROX; si se cerrara antes, el hilo que espera a `larp.exe` moriría con el lanzador.
- **Nota sobre Mandy y Lucía.** El trainer aprende su outfit solo cuando las ha visto cerca (150 m, cada 5 s); si cambias antes, el modelo aparece sin ropa. No uses «Take off all clothes → cambiar → Put clothes back» para suplirlo: aplica ropa de otro modelo y puede deformar el cuerpo. Usa **Yourself** para volver al personaje original, o guarda a una persona real con **Save the person nearest me**.

## Correcciones de v0.2.4

- **Detección de Proton sin duplicados**: en Linux, si `~/.steam/steam` o `~/.steam/root` apuntan (symlink) al mismo Steam que `~/.local/share/Steam`, la misma versión de Proton aparecía varias veces en el selector. Ahora las rutas se resuelven y cada instalación se muestra una sola vez, con su ruta real.
- **Orden por versión real**: la lista de Proton se ordena comparando los números de versión (`Proton 10.0` antes que `Proton 9.0`, `GE-Proton11-17` antes que `GE-Proton9-9`), no alfabéticamente. Se mantiene Experimental primero y GE después, de más nuevo a más viejo.
- **Tests**: nuevos tests del núcleo para la deduplicación a través de symlinks y el orden natural de versiones.

## Alcance

- Este proyecto **solo es una GUI**.
- **No incluye** el port `larp`, el título, archivos del título, código del título ni assets propietarios.
- La app descarga paquetes de los repositorios soportados; tú aportas tu propia copia del título.
- No está afiliada ni respaldada por los autores de `larp` ni por los titulares del título.
- **Soporte actual:** repositorio oficial [larp-more-better](https://github.com/larp-more-better/larp-more-better).

## Descargas

| Plataforma | Archivo |
| --- | --- |
| Linux x86_64 / Proton | `Larp-Launcher-x86_64.AppImage` |
| Windows 10/11 x64 | `Larp-Launcher-Windows-x86_64.zip` |

### SHA-256 de v0.3.0

| Archivo | SHA-256 |
| --- | --- |
| `Larp-Launcher-x86_64.AppImage` | `01bde065ba619fe7b12011f6c57c60d8df7004cd42106788a9cabe314235297c` |
| `Larp-Launcher-Windows-x86_64.zip` | `79e7f73779f8d03ce22d94dfc48c2ef3988d14d667bdf023307ba0b5d207f8e0` |

### SHA-256 de v0.2.6

| Archivo | SHA-256 |
| --- | --- |
| `Larp-Launcher-x86_64.AppImage` | `3a5728c849ec11716ce9f18acaf7f399eca0d67f277c4fa4ec75fc11b903139c` |
| `Larp-Launcher-Windows-x86_64.zip` | `c5827e3105c16322c8c5414b13ca1af095f607723c6b17691142f84c00265c01` |

### Linux

```sh
chmod +x Larp-Launcher-x86_64.AppImage
./Larp-Launcher-x86_64.AppImage
```

Necesitas Proton (Steam), `umu-run` y `winetricks`, además de tu copia del título.

### Windows

1. Descomprime el ZIP.
2. Ejecuta `LarpLauncher.exe`.
3. Si SmartScreen avisa por no estar firmado: **Más información → Ejecutar de todas formas**.

Necesitas PowerShell, drivers NVIDIA o AMD y tu copia del título.

## Novedades de v0.2.3

- **Compatibilidad con los nombres nuevos de `larp`**: desde v1.2.0 el repositorio oficial publica `*-linux-FULL.zip` y `*-windows-FULL.zip`; el launcher ahora reconoce esos nombres además de los antiguos `linux-proton` y `windows-nvidia`.
- **Lista actualizada**: se muestran los releases más recientes del repositorio oficial y del fork.
- **Aviso de lista guardada**: si GitHub no responde, el launcher lo indica y permite reintentar con **Actualizar lista** en vez de mostrar datos viejos en silencio.

## Novedades de v0.2.2

- **Todos los perfiles muestran todas las versiones publicadas**, incluidas las de prueba. Ya no hay que activar un interruptor para verlas.
- Las versiones de prueba se marcan como **`prueba`** en el selector y en el diagnóstico.
- Los releases se ordenan por **fecha de publicación real**, también en el perfil oficial.
- Se eliminaron los filtros que ocultaban los builds no estables.

## Correcciones de v0.2.1

- **Windows**: el ZIP se genera ahora como archivo estándar, sin entradas `./` ni campos Unix. El Explorador de Windows lo abre y extrae correctamente.
- **Perfil `larp-amd`**: los releases se ordenan por fecha de publicación real. Antes la API podía devolver un build antiguo como si fuera el último; ahora se instala el más reciente del perfil.
- Se mantiene la compatibilidad con los ZIP ya instalados.

## Novedades de v0.2.0

- **Perfiles**: `official` (por defecto) y `larp-amd` (opt-in). Cada perfil usa su propia carpeta, versión y configuración.
- **Perfil `larp-amd`**: instala y actualiza los paquetes completos del fork `iceboerg00/larp-amd`.
  - En Windows usa el paquete completo del fork.
  - En Linux usa el paquete del fork y le añade el runner Linux/Proton oficial.
  - Incluye sus opciones propias: `heap_first_lane`, `wave_lanes`, `fsr_fg_version`, `darner_mouse` y `gpu_debug`.
  - Las versiones de prueba del fork son opt-in.
- **Cambio de perfil seguro**: no se mezclan archivos entre la instalación oficial y la del fork.
- **Versión por perfil**: el lanzador recuerda qué versión instaló en cada carpeta.
- **Conservación de opciones**: al actualizar se mantienen `options.ini`, `bindings.ini`, `controls.ini`, `game-dir.txt` y `launcher.ini`.
- **Instalación desde ZIP**: también acepta paquetes del fork.
- **Diagnóstico**: `--check`, `--json` y `--profile` muestran el perfil y las versiones del perfil elegido.

## Base de v0.1.0

- Instalación guiada desde releases.
- Actualización con paquete FULL o UPDATE.
- Selector de versión.
- Canales Windows NVIDIA estable y AMD test (solo perfil oficial).
- Configuración de imagen, entrada, rendimiento y opciones avanzadas.
- Detección de Proton, `umu-run` y `winetricks` en Linux.
- Detección de GPU, perfil de shaders NVIDIA con UAC y script de lanzamiento en Windows.
- Mantenimiento: caché, controles, exportar partidas, carpetas y registros.
- Protección para no instalar, actualizar ni limpiar la caché con el título en ejecución.

## Limitaciones conocidas

- El `.exe` de Windows no está firmado; SmartScreen puede pedir confirmación.
- La detección de GPU en Windows usa PowerShell. Si falla, el canal se puede elegir a mano.
- En GPUs AMD antiguas de 8 GB, FSR4 puede dejar la escena en negro; usa **Upscaler → Ninguno**.
- El lanzador no parchea el port ni el título; solo genera configuración y scripts de lanzamiento.

## Verificación

- Linux: tests del núcleo, compilación release y AppImage generado.
- Windows: ejecutable x64 con subsistema GUI, tests del núcleo y flujo de instalación/actualización probado con el paquete oficial de `larp-more-better`.

## Licencia y créditos

GPL-3.0-or-later.

- `larp`: https://github.com/larp-more-better/larp-more-better
- Interfaz basada en Victory-xmem-tux (TuxArchi).
- Tipografía Geist (SIL OFL) e iconos Remix Icon (Apache-2.0).
