# Muse Rust Programming Methodology — Demostración

[English](README.md)

Metodología de trabajo para un agente de IA que programa en Rust.
Este repositorio es una demostración: muestra el problema y
resultados medibles con proyectos de muestra ejecutables.
La metodología completa no está incluida.

## El problema

El código generado por IA suele funcionar en el caso feliz y
fallar en las fronteras. Además, cada «mejora» posterior puede
cambiar en silencio un resultado ya aprobado. Que los tests estén
en verde no evita ninguna de las dos cosas.

## Resultados medibles

| Caso incluido | Tipo | Tests | Resultado |
|---|---|---|---|
| Gestor de tareas | CLI + JSON | 5/5 | 20 procesos × 5 rondas sin pérdida de datos; salida de la demo idéntica tras los cambios |
| Analizador de logs | procesamiento de datos | 18/18 | 2 M de líneas en 0,35 s con 11 MiB; salida idéntica en la versión final (−5,2 % de líneas) |

En ambos casos la revisión encontró fallos reales en código cuyos
tests ya estaban en verde, y el resultado medido se mantuvo.

Ejemplo antes/después (gestor): 444 líneas / 4 tests en la primera versión
→ 529 tras la revisión → 522 en la versión ajustada → 547 con una mejora
posterior de recuperación, 5/5 tests y la misma salida de demo.

## Proyectos de muestra

- [`samples/gestor-tareas`](samples/gestor-tareas) — gestor de
  tareas, solo std, cero dependencias. Ejecutar:
  `cargo test --release`.
- [`samples/prueba-analizador-logs`](samples/prueba-analizador-logs)
  — analizador de logs, solo std. Ejecutar: `cargo test --release`
  y `cargo run --release -- ejemplo.log`.

Cada muestra incluye un informe (`INFORME.md`) con sus cifras y
límites.

## Limitaciones, con honestidad

- La revisión no sustituye fuzzing, revisión humana ni pruebas en
  el entorno real.
- Aplicar el proceso entero a un programa trivial puede ser
  sobrecoste.
- Comparar resultados exige una salida determinista o comparable.
- No garantiza rendimiento ni ausencia de fallos.

## Demostración frente a versión completa

Esta demo muestra el problema, resultados y dos
muestras ejecutables. La versión completa contiene la metodología
entera; no se detalla aquí.

## Otras demos
- [Rust](https://github.com/ghosrtbar/muse-rust-programming-methodology)
- [Python 3.13](https://github.com/ghosrtbar/muse-python-313-programming-methodology)
- [Python 3.14](https://github.com/ghosrtbar/muse-python-314-programming-methodology)

¿Te interesa la versión completa? Abre un issue en este repositorio.

## Licencia

No se concede licencia sobre esta demostración: todos los
derechos reservados.
