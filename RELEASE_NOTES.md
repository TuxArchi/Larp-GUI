# Larp Launcher v0.1.0

Primera versión pública de **Larp Launcher**, una interfaz gráfica para instalar, actualizar y configurar los paquetes **oficiales** de `larp` en Linux y Windows.

## Alcance

- Este proyecto **solo es una GUI**.
- **No incluye** el port `larp`, el título, archivos del título, código del título ni assets propietarios.
- La app descarga los paquetes publicados por el repositorio oficial de `larp`; tú aportas tu propia copia del título.
- No está afiliada ni respaldada por los autores de `larp` ni por los titulares del título.
- **Soporte actual:** únicamente el repositorio oficial de `larp`.
- **Roadmap (sin fecha):** posibilidad de añadir perfiles para dar soporte a algunos forks. No está implementado.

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

## Novedades

- **Instalación guiada** desde los releases oficiales.
- **Actualización** con el paquete del canal elegido.
- **Selector de versión**: última o una versión concreta con paquete para la plataforma.
- **Canales Windows**: NVIDIA estable y AMD Radeon (test).
- **Configuración**: perfil alto/bajo, `stream_budget`, FPS, upscaler, generación de fotogramas, Reflex, HDR, exposición, resolución, primera persona, controles, prompts, sensibilidad, mando, DirectStorage, hilos de precarga, idioma y opciones avanzadas.
- **Linux**: detección de Proton, `umu-run` y `winetricks`; preparación del prefijo; lanzamiento con `linux/run.sh`.
- **Windows**: detección de GPU, perfil de shaders NVIDIA con UAC, MFGUnlocker, CVV, script de lanzamiento y log del título.
- **Mantenimiento**: limpiar caché, editar controles, exportar partidas a ZIP, abrir carpetas y consultar registros.
- **Protecciones**: no instala, actualiza ni limpia la caché con el título en ejecución; limpia la caché al cambiar de versión o canal (configurable).

## Limitaciones conocidas

- Solo se soporta el repositorio oficial de `larp`.
- El `.exe` de Windows no está firmado; SmartScreen puede pedir confirmación.
- La detección de GPU en Windows usa PowerShell. Si falla, el canal se puede elegir a mano.
- En GPUs AMD antiguas de 8 GB, FSR4 puede dejar la escena en negro; usa **Upscaler → Ninguno**.
- El lanzador no parchea el port ni el título; solo genera configuración y scripts de lanzamiento.

## Verificación

- Linux: tests del núcleo y AppImage generado.
- Windows: ejecutable x64 con subsistema GUI, tests del núcleo bajo Wine, interfaz probada bajo Wine y flujo de instalación/actualización por versión probado con el paquete Windows.

## Checksums

```text
Linux AppImage:   ad2918b36d68717e2865f77640e1d85ddcf8bd0c5878cc608ab3b3889260c64d
Windows ZIP:      98412427d380e16ca6ac9ec27b5fddf24ffd31f94b93116da75211fa9bf5d055
```

## Licencia y créditos

GPL-3.0-or-later.

- `larp`: https://github.com/gamingwithhomie/larp
- Interfaz basada en Victory-xmem-tux (TuxArchi).
- Tipografía Geist (SIL OFL) e iconos Remix Icon (Apache-2.0).
