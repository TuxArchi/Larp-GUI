LARP LAUNCHER PARA WINDOWS
==========================

Interfaz gráfica para instalar, actualizar y configurar paquetes de larp en
Windows. Incluye un perfil opcional para el fork AMD larp-amd.

IMPORTANTE
----------
Este lanzador SOLO es una GUI. No incluye el port, el título, archivos del
título ni assets propietarios. Descarga paquetes de los repositorios
soportados y tú aportas tu propia copia del título.

Soporte actual: repositorio oficial de larp y perfil opcional larp-amd.
Cada perfil usa su propia carpeta y no se mezcla con el otro.

REQUISITOS
----------
- Windows 10 u 11 de 64 bits.
- PowerShell (viene con Windows).
- Drivers de NVIDIA o AMD.
- Tu copia del título.

CÓMO SE USA
-----------
1. Descomprime este ZIP y ejecuta LarpLauncher.exe.
   Si SmartScreen avisa por no estar firmado, elige "Más información" ->
   "Ejecutar de todas formas".
2. Elige el ejecutable del título.
3. En Ajustes elige el perfil:
   - Oficial (larp): canal Automático, NVIDIA estable o AMD test.
   - AMD (larp-amd): paquetes del fork de la comunidad.
   También puedes elegir una versión concreta en "Versión a instalar".
4. Pulsa Instalar. Se descarga el paquete del perfil y canal elegidos.
5. Pulsa Jugar. La primera partida compila shaders y puede tardar.

QUÉ HACE
--------
- Instalar y reparar, conservando los datos de usuario.
- Actualizar con el paquete del canal o del fork.
- Elegir última versión o una versión concreta.
- Configurar perfil, stream_budget, FPS, upscaler, generación de fotogramas,
  Reflex, HDR, controles, prompts, mando, DirectStorage, idioma, etc.
- NVIDIA: perfil de shaders (1024/2048 MB) con UAC, MFGUnlocker y CVV.
- Mantenimiento: limpiar caché, editar controles, exportar partidas a ZIP,
  abrir carpetas y ver logs.
- Jugar: genera launch-larp.ps1, escribe logs\play.log y lanza el ejecutable
  oficial. Si el lanzador se cierra, el título sigue.

RUTAS
-----
- Instalación: la carpeta que elijas (por defecto %USERPROFILE%\Larp;
  larp-amd usa %USERPROFILE%\Larp-AMD).
- Caché: <instalación>\cache
- Datos y partidas: <instalación>\data
- Log del título: <instalación>\logs\play.log
- Configuración del lanzador: %APPDATA%\larp-launcher\config.toml
- Log del lanzador: %LOCALAPPDATA%\larp-launcher\launcher.log

CONSEJOS
--------
- Cierra el título antes de instalar, actualizar, aplicar el perfil NVIDIA o
  limpiar la caché. El lanzador lo comprueba.
- Si la escena se queda en negro pero el menú se ve, prueba Upscaler "Ninguno"
  y limpia la caché. En 8 GB usa el perfil bajo y stream_budget 2500.
- Si NVIDIA falla con 0x887A0005, aplica el perfil de shaders en Mantenimiento.
- Si el equipo usa la GPU integrada, abre "Configuración de gráficos" y pon el
  ejecutable de larp en Alto rendimiento.

LICENCIA Y CRÉDITOS
-------------------
GPL-3.0-or-later. Interfaz basada en Victory-xmem-tux (TuxArchi).
larp: https://github.com/gamingwithhomie/larp
larp-amd (fork de la comunidad): https://github.com/iceboerg00/larp-amd
