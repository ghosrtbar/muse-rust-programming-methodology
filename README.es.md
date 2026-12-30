# Muse Programación Rust — Edición Base

[English](README.md)

La edición base de una metodología de programación para un agente de
IA en Rust, para proyectos pequeños. Es usable tal como está
publicada: descarga un paquete y dáselo a tu agente.

## Descarga el paquete base

- Español: [`base/skill-rust-base-español.zip`](base/skill-rust-base-español.zip)
- English: [`base/skill-rust-base-english.zip`](base/skill-rust-base-english.zip)

Cada paquete es autónomo: metodología (explica), proceso (ejecuta),
criterios base (evalúan) y dos skills de apoyo, más los resultados
medidos.

## El problema

El código generado por IA suele funcionar en el camino feliz y fallar
en los bordes. Las «mejoras» posteriores también pueden cambiar en
silencio un resultado ya aprobado. Los tests verdes no evitan ninguno
de los dos fallos.

## Resultados medidos con la edición base

| Proyecto construido con la base | Tests | Resultado |
|---|---|---|
| Analizador de gastos (CLI CSV) | 11/11, clippy limpio | 100.000 filas en 0,093 s mediana, 24,1 MiB RSS; la revisión básica halló rechazo de BOM, desbordamiento con total negativo y `--help` como error |

En todos los casos la primera versión se conservó con huella, la
revisión básica halló fallos reales en código con tests ya verdes y la
salida de ejemplo se verificó idéntica tras las correcciones. Los
límites están declarados en cada informe; no se promete ningún
resultado.

## Base vs. edición completa

La base cubre construir, medir, una revisión básica y entregar con
límites declarados, para proyectos pequeños. La edición completa
agrega lo que la base deja fuera a propósito: auditoría profunda con
baterías de ataque, segunda ronda de revisión en contexto fresco,
validación independiente, módulos por disparador para trabajo de mayor
riesgo (pagos, multiusuario, tiempo real, archivos grandes, búsqueda,
mensajería, recuperación) y criterios completos por fase. Esas partes
no se detallan aquí.


La edición completa sigue en **beta**: no está incluida en este
repositorio y aún no está disponible públicamente. Este repositorio
publica solo la edición base.

## Otras ediciones base

- [Rust](https://github.com/ghosrtbar/muse-rust-programming-methodology)
- [Python 3.13](https://github.com/ghosrtbar/muse-python-313-programming-methodology)
- [Python 3.14](https://github.com/ghosrtbar/muse-python-314-programming-methodology)
- [Repositorio central](https://github.com/ghosrtbar/muse-programming-methodology)

## Licencia y uso

La **edición base publicada aquí es de uso libre**: puedes
descargarla, usarla en tus propios proyectos (incluidos los
comerciales) y copiarla o adaptarla para tu propio uso. No puedes
vender ni redistribuir el paquete base en sí, ni presentarlo como
obra tuya. Se ofrece tal cual, sin garantía.

La edición completa, que sigue en beta, no está incluida aquí y este
repositorio no concede derechos sobre ella: todos los derechos de la
edición completa están reservados.
