# Log analyzer — report

Rust sample, standard library only, zero dependencies.

## What it does

Reads a log with lines `2026-12-27T10:00:00 NIVEL mensaje`
(`INFO`/`WARN`/`ERROR`/`DEBUG`) and summarizes total, valid,
malformed, count by level, time range and most frequent error
messages. Output as text or `--json`; `--top N` accepts from 1
to 100 (default 5).

## Figures

| Stage | `src/` lines | Tests | Reference-case output |
|---|---:|---:|---|
| First version | 447 | 11/11 | recorded |
| After the review | 671 | 18/18 | identical |
| Adjusted version | 636 (−5.2%) | 18/18 | identical |

Measured performance: 2,000,000 lines / 72 MB in 0.35 s with
11 MiB of memory and exact counts. A single 200 MB line was
processed with 11 MiB.

## Usage example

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

## Limits

- Strict format: no time zone or fractions of a second, and levels
  only in uppercase.
- Very long lines count as malformed and the error summary tracks a
  bounded number of distinct messages, with a warning if exceeded.
- Pipes as input and multi-GB files were not tested.
