# Larp Launcher v0.2.5

Séptima versión pública de **Larp Launcher**, la interfaz gráfica para instalar, actualizar y configurar paquetes de `larp` en Linux y Windows.

## Novedades de v0.2.5

- **Menú de mods (Z-ROX)**: nuevo ajuste opcional para jugar con el menú de mods Z-ROX, integrado en el lanzador en Linux y Windows.
  - **Instalación desde Ajustes**: en *Ajustes → Menú de mods (Z-ROX)* puedes instalar (o reinstalar y quitar) el menú; se copia dentro de la carpeta de larp, en `modmenu/`.
  - **Tecla configurable**: eliges con qué tecla se abre el menú (`F1`…`F12` o ninguna, para abrirlo solo con RB + D-pad izquierda). La tecla se guarda en `zrox.toml`, junto al ejecutable del título.
  - **Interruptor en Inicio**: en la pantalla de Inicio puedes activar o desactivar el menú de mods con un interruptor, y ver su estado (instalado/no instalado, tecla actual).
  - **Arranque automático**: al lanzar el título, si el menú está activado y instalado, el lanzador arranca `Z-ROX.exe` junto con el juego (en Linux con el mismo Proton y prefijo que el título); el menú espera al juego y se inyecta solo.

## Correcciones de v0.2.4

- **Detección de Proton sin duplicados**: en Linux, si `~/.steam/steam` o `~/.steam/root` apuntan (symlink) al mismo Steam que `~/.local/share/Steam`, la misma versión de Proton aparecía varias veces en el selector. Ahora las rutas se resuelven y cada instalación se muestra una sola vez, con su ruta real.
- **Orden por versión real**: la lista de Proton se ordena comparando los números de versión (`Proton 10.0` antes que `Proton 9.0`, `GE-Proton11-17` antes que `GE-Proton9-9`), no alfabéticamente. Se mantiene Experimental primero y GE después, de más nuevo a más viejo.
- **Tests**: nuevos tests del núcleo para la deduplicación a través de symlinks y el orden natural de versiones.

## Alcance

- Este proyecto **solo es una GUI**.
- **No incluye** el port `larp`, el título, archivos del título, código del título ni assets propietarios.
- La app descarga paquetes de los repositorios soportados; tú aportas tu propia copia del título.
- No está afiliada ni respaldada por los autores de `larp`, por los autores de `larp-amd` ni por los titulares del título.
- **Soporte actual:** repositorio oficial de `larp` y perfil opcional `larp-amd`.

## Descargas

| Plataforma | Archivo |
| --- | --- |
| Linux x86_64 / Proton | `Larp-Launcher-x86_64.AppImage` |
| Windows 10/11 x64 | `Larp-Launcher-Windows-x86_64.zip` |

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

- `larp-amd` es un fork de la comunidad, no el proyecto oficial. Revísalo antes de usarlo.
- El fork publica paquetes completos para Windows; en Linux el lanzador les añade el runner oficial. No hay un paquete Linux nativo del fork.
- El `.exe` de Windows no está firmado; SmartScreen puede pedir confirmación.
- La detección de GPU en Windows usa PowerShell. Si falla, el canal se puede elegir a mano.
- En GPUs AMD antiguas de 8 GB, FSR4 puede dejar la escena en negro; usa **Upscaler → Ninguno**.
- El lanzador no parchea el port ni el título; solo genera configuración y scripts de lanzamiento.

## Verificación

- Linux: tests del núcleo, compilación release y AppImage generado.
- Windows: ejecutable x64 con subsistema GUI, tests del núcleo bajo Wine y flujo de instalación/actualización probado con paquetes del perfil oficial y del perfil `larp-amd`.

## Checksums

```text
Linux AppImage:   40fac114d192222e4d4173a949b1714650a5e447677f84a43b42f9e0836898a2
Windows ZIP:      e03e579d21570883a8431ee5a8684092f6c2b0cc7d18bc0e649398554bac9c5f
```

## Licencia y créditos

GPL-3.0-or-later.

- `larp`: https://github.com/gamingwithhomie/larp
- `larp-amd`: https://github.com/iceboerg00/larp-amd
- Interfaz basada en Victory-xmem-tux (TuxArchi).
- Tipografía Geist (SIL OFL) e iconos Remix Icon (Apache-2.0).
