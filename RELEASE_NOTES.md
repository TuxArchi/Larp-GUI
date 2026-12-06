# Larp Launcher v0.2.0

Segunda versión pública de **Larp Launcher**, la interfaz gráfica para instalar, actualizar y configurar paquetes de `larp` en Linux y Windows.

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
Linux AppImage:   f855e546d720a9a953817f49abdb2a7cb145d2381ae2713feebd83cc32713b1d
Windows ZIP:      f672b467ff7a03aec8f7dc1d84188333f37633729f52ea1f3dbf0c2ab43a0e07
```

## Licencia y créditos

GPL-3.0-or-later.

- `larp`: https://github.com/gamingwithhomie/larp
- `larp-amd`: https://github.com/iceboerg00/larp-amd
- Interfaz basada en Victory-xmem-tux (TuxArchi).
- Tipografía Geist (SIL OFL) e iconos Remix Icon (Apache-2.0).
