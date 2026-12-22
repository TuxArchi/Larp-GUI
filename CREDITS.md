# Créditos

Larp Launcher es un proyecto independiente, GPL-3.0-or-later, que solo aporta
una interfaz gráfica para instalar, actualizar y configurar los paquetes
oficiales de `larp`.

No incluye el port, el título, archivos del título ni assets propietarios. No
está afiliado ni respaldado por los autores de `larp` ni por los titulares del
título.

## Código y diseño

- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)**, GPL-3.0-or-later. El
  lanzador descarga sus paquetes oficiales (fuente actual; el repositorio
  anterior `gamingwithhomie/larp` fue retirado por DMCA). No incluye
  código del port ni archivos del título.
- **[Victory-xmem-tux](https://github.com/TuxArchi/Victory-xmem-tux)**
  (TuxArchi), GPL-3.0-or-later. El lenguaje visual, `theme.rs`, `widgets.rs`,
  la estructura de trabajos en segundo plano y varias ideas de la interfaz
  vienen de este proyecto, adaptadas a `larp`.

## Recursos

- **Geist** (Vercel), SIL Open Font License 1.1. Archivos en
  `launcher/larp-launcher/assets/fonts/` y
  `windows/larp-launcher-win/assets/fonts/`; licencia en `GEIST-OFL.txt`.
- **Remix Icon**, Apache License 2.0. Archivos `remixicon.ttf`; licencia en
  `REMIXICON-LICENSE`.
- **egui / eframe** (Emil Ernerfeldt y colaboradores), MIT/Apache-2.0.
- **rfd** (PolyMeilex), MIT.
- **ureq**, **rustls**, **zip**, **serde**, **toml**, **clap** y el resto de
  dependencias mantienen sus licencias originales; consulta `Cargo.lock`.

## Marcas

NVIDIA, AMD, DLSS, FSR, Proton, Steam y DualSense son marcas de sus
respectivos titulares. Este lanzador no distribuye ningún archivo propietario.
