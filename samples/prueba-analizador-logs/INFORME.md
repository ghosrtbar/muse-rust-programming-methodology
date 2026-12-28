# Analizador de logs — informe

Muestra en Rust, solo biblioteca estándar, cero dependencias.

## Qué hace

Lee un log con líneas `2026-12-27T10:00:00 NIVEL mensaje`
(`INFO`/`WARN`/`ERROR`/`DEBUG`) y resume total, válidas,
malformadas, conteo por nivel, rango de tiempo y mensajes de error
más frecuentes. Salida en texto o `--json`; `--top N` admite de 1
a 100 (defecto 5).

## Cifras

| Momento | Líneas `src/` | Tests | Salida del caso de referencia |
|---|---:|---:|---|
| Primera versión | 447 | 11/11 | registrada |
| Tras la revisión | 671 | 18/18 | idéntica |
| Versión ajustada | 636 (−5,2 %) | 18/18 | idéntica |

Rendimiento medido: 2.000.000 de líneas / 72 MB en 0,35 s con
11 MiB de memoria y conteos exactos. Una línea única de 200 MB se
procesó con 11 MiB.

## Ejemplo de uso

```console
$ ./analizador-logs ejemplo.log
Total: 12
Válidas: 10
Malformadas: 2
Por nivel:
  INFO: 3
  WARN: 2
  ERROR: 4
  DEBUG: 1
Rango: 2026-12-27T09:59:00 .. 2026-12-27T10:07:00
Top errores:
  3 x conexión rechazada
  1 x timeout al leer "datos"
```

## Límites

- Formato estricto: sin zona horaria ni fracciones de segundo y
  niveles solo en mayúsculas.
- Las líneas muy largas cuentan como malformadas y el resumen de
  errores rastrea un número acotado de mensajes distintos, con
  aviso si se supera.
- No se probaron tuberías como entrada ni archivos de varios GB.
