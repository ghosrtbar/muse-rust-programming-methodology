# Muse Rust Programming Methodology — Demo

[Español](README.es.md)

A working methodology for an AI agent programming in Rust. This
repository is a demonstration: it shows the problem and measurable results with runnable sample projects. The beta is not included.

## The problem

AI-generated code usually works on the happy path and fails at the
boundaries. Later "improvements" can also silently change a result
that was already approved. Green tests prevent neither failure.

## Measurable results

| Included case | Type | Tests | Result |
|---|---|---|---|
| Task manager | CLI + JSON | 5/5 | 20 processes × 5 rounds with no data loss; demo output identical after the changes |
| Log analyzer | data processing | 18/18 | 2M lines in 0.35 s using 11 MiB; identical output in the final version (−5.2% lines) |
| Inventory manager | CLI + JSON + history | 10/10 | review found 10 groups of real failures (two security) in green-tested code; same demo output after fixes; 10,000 products listed in ~37 ms |

In all three cases the review found real failures in code whose tests
were already green, and the measured result was preserved.

Before/after example (task manager): 444 lines / 4 tests in the first version →
529 after review → 522 adjusted → 547 with a later recovery
improvement, 5/5 tests and the same demo output.

## Sample projects

- [`samples/gestor-tareas`](samples/gestor-tareas) — task manager,
  std only, zero dependencies. Run: `cargo test --release`.
- [`samples/prueba-analizador-logs`](samples/prueba-analizador-logs)
  — log analyzer, std only. Run: `cargo test --release`, then
  `cargo run --release -- ejemplo.log`.
- [`samples/gestor-inventario`](samples/gestor-inventario) —
  inventory manager with movement history, std only.
  Run: `cargo test --release`.

Each sample includes a report in English (`REPORT.md`) and in
Spanish (`INFORME.md`) with its figures and limits.

## Also tested by another agent

The written process was applied by Claude, a different agent, to a
new CSV inspector program: 11/11 tests, 1,000,000 rows measured, 4
real failures found and fixed, limitations declared in its own
report. See the [central repository](https://github.com/ghosrtbar/muse-programming-methodology/tree/main/claude-tests).

## Limitations, honestly

- Review does not replace fuzzing, human review or testing in the
  real environment.
- Applying the full process to a trivial program can be overhead.
- Comparing results requires deterministic or comparable output.
- It guarantees neither performance nor absence of failures.

## Demo vs. beta

This demo shows the problem, results and three runnable
samples. The beta contains the methodology. It is organized by function — methodology explains, process executes, criteria evaluate — with separate, self-contained packages per language. It is not detailed here and will keep expanding.

## Other demos
- [Rust](https://github.com/ghosrtbar/muse-rust-programming-methodology)
- [Python 3.13](https://github.com/ghosrtbar/muse-python-313-programming-methodology)
- [Python 3.14](https://github.com/ghosrtbar/muse-python-314-programming-methodology)

The beta: coming soon.

## License

No license is granted for this demo: all rights reserved.
