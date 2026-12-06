# Diseño

La interfaz toma el sistema de diseño de **Victory-xmem-tux**: fondo casi negro,
dos brillos de atardecer que cambian con el estado, paneles de vidrio, una sola
píldora coral por pantalla, tipografía Geist y datos en Geist Mono.

## Paleta

| Uso | Color |
| --- | --- |
| Fondo | `#0a0610` |
| Texto | `#f7f0f4` |
| Texto atenuado | `#ccbfcc` / `#ab9fb0` |
| Acción | coral `#f76685` (hover `#ff86a0`) |
| Océano / violeta | `#4c5fca` / `#813dbb` |
| Atardecer | `#ff885f` |
| Éxito / aviso / error | `#7fe3c4` / `#ffa948` / `#ff5a4e` |

## Reglas

- Una sola píldora coral por pantalla. Las acciones secundarias son de vidrio.
- Los brillos reflejan el estado: reposo, pendiente, trabajando, listo o error.
- Nada de casillas: interruptores.
- Los errores se explican en palabras simples; el detalle técnico queda en el
  registro a un clic.
- Cada zona desplazable tiene su propio identificador para que no comparta
  posición con otra.
- No se anidan paneles de vidrio.

## Pantallas

- **Inicio**: estado, un botón principal y «Tu equipo».
- **Ajustes**: instalación, título, imagen, entrada, rendimiento y avanzado.
- **Mantenimiento**: acciones a la izquierda y registro del trabajo a la derecha.
- **Registro**: log del lanzador y `play.log`, con búsqueda y filtro de errores.

## Créditos del diseño

Sistema original de [Victory-xmem-tux](https://github.com/TuxArchi/Victory-xmem-tux),
GPL-3.0-or-later. Tipografía Geist (OFL) e iconos Remix Icon (Apache-2.0).
