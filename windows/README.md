# Larp Launcher para Windows

La misma interfaz que el lanzador de Linux, adaptada a los paquetes oficiales
de [larp-more-better](https://github.com/larp-more-better/larp-more-better)
para Windows.

> **Solo GUI.** Este repositorio no incluye el port `larp`, el título, archivos
> del título ni assets. La app descarga los paquetes oficiales del repositorio
> `larp-more-better`. No está afiliada ni respaldada por sus autores ni por los
> titulares del título.
>
> **Soporte actual:** únicamente el repositorio oficial
> [larp-more-better](https://github.com/larp-more-better/larp-more-better). El
> repositorio anterior (`gamingwithhomie/larp`) fue retirado por DMCA. El
> perfil `larp-amd` se eliminó en v0.3.0: si tenías una instalación del fork,
> bórrala e instala de nuevo.

## Paquete

- **Paquete único**: `LarpMoreBetter-<versión>.zip` para todas las GPU, más
  drop-in `*-dropin-*.zip` atados a una versión concreta (el lanzador usa
  siempre el completo). Los antiguos canales `windows-nvidia`/`windows-amd`
  dejaron de existir con el cambio de repositorio.

## Qué hace

- **Instalar / reparar**: descarga el paquete completo elegido,
  extrae en una carpeta temporal y copia sobre la instalación. Limpia el
  directorio del programa para no mezclar DLL/shaders de versiones distintas y
  conserva los datos de usuario.
- **Actualizar**: descarga el paquete completo más reciente.
- **Elegir versión**: última o cualquier release que tenga paquete
  Windows.
- **Configurar**: perfil alto/bajo, `stream_budget`, FPS, upscaler/calidad,
  generación de fotogramas, Reflex, HDR, exposición, resolución, primera
  persona, controles, prompts, sensibilidad, mando, DirectStorage, hilos de
  precarga, idioma y opciones avanzadas.
- **NVIDIA**: aplica el perfil de shaders (1024/2048 MB) con UAC, lo comprueba
  o lo quita; MFGUnlocker y CVV.
- **Mantenimiento**: limpiar la caché, editar controles, exportar partidas a
  ZIP, abrir carpetas y ver registros.
- **Jugar**: genera `launch-larp.ps1` con el entorno y los argumentos
  configurados, lanza el ejecutable oficial y escribe `logs\play.log`. Si se
  cierra el lanzador, el título sigue.

## Requisitos

- Windows 10/11 de 64 bits.
- PowerShell.
- Drivers de NVIDIA o AMD.
- Tu copia del título.
- El `.exe` no está firmado: SmartScreen puede pedir **Más información →
  Ejecutar de todas formas**.

## Uso

1. Descomprime `Larp-Launcher-Windows-x86_64.zip`.
2. Ejecuta `LarpLauncher.exe`.
3. Elige el **ejecutable del título**.
4. Elige versión y **Instalar**; después **Jugar**.

## Rutas

| Qué | Dónde |
| --- | --- |
| Instalación | La carpeta elegida (por defecto `%USERPROFILE%\Larp`) |
| Caché | `<instalación>\cache` |
| Datos y partidas | `<instalación>\data` |
| Log del título | `<instalación>\logs\play.log` |
| Configuración | `%APPDATA%\larp-launcher\config.toml` |
| Log del lanzador | `%LOCALAPPDATA%\larp-launcher\launcher.log` |

## Notas

- Cierra el título antes de instalar, actualizar, aplicar el perfil NVIDIA o
  limpiar la caché. La app lo comprueba.
- Si la escena se queda en negro pero el menú se ve, prueba **Upscaler →
  Ninguno** y limpia la caché. En 8 GB usa el **perfil bajo** y
  `stream_budget` 2500.
- NVIDIA: si aparece `0x887A0005`, aplica el perfil de shaders en
  Mantenimiento.
- Si el equipo usa la GPU integrada, abre **Configuración de gráficos** y pon
  el ejecutable de `larp` en Alto rendimiento.

## Compilar

### En Windows

```powershell
cargo build --release --manifest-path windows/Cargo.toml
.\windows\target\release\LarpLauncher.exe
```

### Desde Linux (cross)

Requiere `rustup target add x86_64-pc-windows-gnu` y `mingw-w64-gcc`:

```sh
./windows/build-windows.sh
```

Genera `windows/Larp-Launcher-Windows-x86_64.zip` con el `.exe` y el LEEME.

GPL-3.0-or-later. Interfaz basada en
[Victory-xmem-tux](https://github.com/TuxArchi/Victory-xmem-tux).
