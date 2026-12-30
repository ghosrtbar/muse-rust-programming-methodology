# Muse Rust Programming — Base Edition

[Español](README.es.md)

The base edition of a working programming methodology for an AI agent
in Rust, for small projects. It is usable as published: download
a package below and give it to your agent.

## Download the base package

- English: [`base/skill-rust-base-english.zip`](base/skill-rust-base-english.zip)
- Español: [`base/skill-rust-base-español.zip`](base/skill-rust-base-español.zip)

Each package is self-contained: methodology (explains), process
(executes), base criteria (evaluate) and two support skills, plus the
measured results.

## The problem

AI-generated code usually works on the happy path and fails at the
boundaries. Later "improvements" can also silently change a result
that was already approved. Green tests prevent neither failure.

## Measured results with the base edition

| Project built with the base | Tests | Result |
|---|---|---|
| Expense analyzer (CSV CLI) | 11/11, clippy clean | 100,000 rows in 0.093 s median, 24.1 MiB RSS; basic review found BOM rejection, overflow with negative total and `--help` treated as error |

In every case the first version was kept with a fingerprint, the basic
review found real faults in code whose tests were already green, and
the example output was verified identical after the fixes. Limits are
declared in each report; no outcome is promised.

## Base vs. complete edition

The base covers building, measuring, a basic review and delivery with
declared limits, for small projects. The complete edition adds what
the base deliberately leaves out: deep audit with attack batteries, a
second review round in a fresh context, independent validation,
trigger-loaded modules for higher-risk work (payments, multi-user,
real time, large files, search, messaging, recovery) and complete
criteria per phase. Those parts are not detailed here.


The complete edition is currently in **beta**: it is not included in
this repository and is not publicly available yet. This repository
publishes only the base edition.

## Other base editions

- [Rust](https://github.com/ghosrtbar/muse-rust-programming-methodology)
- [Python 3.13](https://github.com/ghosrtbar/muse-python-313-programming-methodology)
- [Python 3.14](https://github.com/ghosrtbar/muse-python-314-programming-methodology)
- [Central repository](https://github.com/ghosrtbar/muse-programming-methodology)

## License and use

The **base edition published here is free to use**: you may download
it, use it in your own projects (including commercial ones), and copy
or adapt it for your own use. You may not sell or redistribute the
base package itself, or present it as your own work. It is provided
as is, without warranty.

The complete edition, currently in beta, is not included here and no
rights to it are granted by this repository: all rights to the
complete edition are reserved.
