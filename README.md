# Muse Rust Programming Methodology — Demo

[Español](README.es.md)

A working methodology for an AI agent programming in Rust. This
repository is a demonstration: it shows the problem and measurable results with runnable sample projects. The complete
methodology is not included.

## The problem

AI-generated code usually works on the happy path and fails at the
boundaries. Later "improvements" can also silently change a result
that was already approved. Green tests prevent neither failure.

## Measurable results

| Included case | Type | Tests | Result |
|---|---|---|---|
| Task manager | CLI + JSON | 5/5 | 20 processes × 5 rounds with no data loss; demo output identical after the changes |
| Log analyzer | data processing | 18/18 | 2M lines in 0.35 s using 11 MiB; identical output in the final version (−5.2% lines) |

In both cases the review found real failures in code whose tests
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

Each sample includes a report (`INFORME.md`, in Spanish) with its
figures and limits.

## Limitations, honestly

- Review does not replace fuzzing, human review or testing in the
  real environment.
- Applying the full process to a trivial program can be overhead.
- Comparing results requires deterministic or comparable output.
- It guarantees neither performance nor absence of failures.

## Demo vs. complete version

This demo shows the problem, results and two runnable
samples. The complete version contains the full methodology; it is
not detailed here.

## Other demos
- [Rust](https://github.com/ghosrtbar/muse-rust-programming-methodology)
- [Python 3.13](https://github.com/ghosrtbar/muse-python-313-programming-methodology)
- [Python 3.14](https://github.com/ghosrtbar/muse-python-314-programming-methodology)

Interested in the complete version? Open an issue in this repository.

## License

No license is granted for this demo: all rights reserved.
