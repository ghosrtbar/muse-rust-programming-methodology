# Muse Programación Rust — Edición Base

[English](README.md)

**Versión:** Edición Base 1.0.1 (2026-12-31)

La edición base de una metodología de programación para un agente de
IA en Rust, para proyectos pequeños. Es usable tal como está
publicada: descarga un paquete y dáselo a tu agente.

## Descarga el paquete base

- Español: [`base/skill-rust-base-español.zip`](base/skill-rust-base-español.zip)
- English: [`base/skill-rust-base-english.zip`](base/skill-rust-base-english.zip)

Cada paquete es autónomo: metodología (explica), proceso (ejecuta),
criterios base (evalúan) y dos skills de apoyo, más los resultados
medidos.

## Cómo instalarla

No hay instalador, cuenta ni clave API. Descarga el paquete base de
arriba en tu idioma y descomprímelo. Después dale la carpeta
descomprimida a tu agente de IA — o colócala donde tu agente carga
sus skills — y apúntalo al `LEEME.md` que trae dentro. Solo necesitas un agente que pueda leer archivos; el toolchain de
Rust hace falta para los proyectos que construyas, no para el
paquete en sí.
Los nombres internos de carpeta están en español en ambos paquetes.

En uso: lee `metodología/` una vez, ejecuta `proceso/` en cada
proyecto pequeño y revisa `complemento/` (criterios base) antes de
entregar.

## Qué proyectos cubre

Proyectos pequeños, de un solo propósito y un solo usuario, ejecutados
en local: herramientas de línea de comandos, analizadores de CSV y de
logs, utilidades de archivos, generadores de reportes (incluido
Excel) y scripts y automatizaciones pequeñas. Los resultados medidos
de abajo son ejemplos de ese tamaño.

## Límites

La edición base no está hecha para trabajo de mayor riesgo: pagos,
sistemas multiusuario o en tiempo real, datos sensibles, exposición
pública en internet, ni sistemas críticos de archivos grandes,
búsqueda, mensajería o recuperación. Su revisión es básica por
diseño: no es una auditoría profunda ni validación independiente.
Los resultados se midieron en los proyectos concretos nombrados aquí;
tus resultados variarán y no se promete ningún resultado. Si un
proyecto crece hacia alguna de las áreas de mayor riesgo de arriba,
ya superó la edición base.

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
repositorio y aún no está disponible públicamente. Todavía no hay
fecha de lanzamiento ni precio anunciados para ella. Este
repositorio publica solo la edición base.

## Otras ediciones base

- [Rust](https://github.com/ghosrtbar/muse-rust-programming-methodology)
- [Python 3.13](https://github.com/ghosrtbar/muse-python-313-programming-methodology)
- [Python 3.14](https://github.com/ghosrtbar/muse-python-314-programming-methodology)
- [Repositorio central](https://github.com/ghosrtbar/muse-programming-methodology)

## Versión, soporte y comentarios

**Versión actual: Edición Base 1.0.1** (2026-12-31). Cuando el
paquete base cambie, el número de versión aumentará aquí, así esta
línea te dice si tu copia está al día.

**No se promete soporte.** ghostbar y Shadow no ofrecen soporte
individual, tiempos de respuesta ni correcciones para proyectos
concretos. La edición base se ofrece tal cual, para usarla con tu
propio agente.

**Las mejoras de quienes la prueben son bienvenidas** y se tendrán
en cuenta para versiones futuras. Si la pruebas, abre un Issue de
GitHub en este repositorio indicando qué idioma y versión usaste,
con qué agente, en qué tipo de proyecto pequeño, qué pasó y qué
esperabas. No incluyas datos personales, credenciales ni código
privado. No toda sugerencia se adoptará y no se promete ningún
plazo.

## Licencia y uso

Términos completos: [LICENSE](LICENSE) · [LICENSE.es.md](LICENSE.es.md)

La **edición base publicada aquí es gratis para usar (no es código abierto)**: puedes
descargarla, usarla en tus propios proyectos (incluidos los
comerciales) y copiarla o adaptarla para tu propio uso. No puedes
vender ni redistribuir el paquete base en sí, ni presentarlo como
obra tuya. Se ofrece tal cual, sin garantía.

La edición completa, que sigue en beta, no está incluida aquí y este
repositorio no concede derechos sobre ella: todos los derechos de la
edición completa están reservados.

[Artículo técnico](articulo-tecnico/es/articulo.md)
