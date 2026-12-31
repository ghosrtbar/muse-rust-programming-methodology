# Muse Rust Programming — Base Edition

[Español](README.es.md)

**Version:** Base Edition 1.0.1 (2026-12-31)

The base edition of a working programming methodology for an AI agent
in Rust, for small projects. It is usable as published: download
a package below and give it to your agent.

## Download the base package

- English: [`base/skill-rust-base-english.zip`](base/skill-rust-base-english.zip)
- Español: [`base/skill-rust-base-español.zip`](base/skill-rust-base-español.zip)

Each package is self-contained: methodology (explains), process
(executes), base criteria (evaluate) and two support skills, plus the
measured results.

## How to install

There is no installer, account or API key. Download the base package
above in your language and unzip it. Then give the unzipped folder to
your AI agent — or place it where your agent loads its skills — and
point the agent to `LEEME.md` inside it. You only need an agent that can read files; the Rust toolchain is
needed for the projects you build, not for the package itself.
The internal folder names are in Spanish in both language packages.

In use: read `metodología/` once, run `proceso/` on each small
project, and check `complemento/` (base criteria) before delivering.

## Which projects it covers

Small, single-purpose projects for one user, run locally: command-line
tools, CSV and log analyzers, file utilities, report generators
(including Excel), and small scripts and automations. The measured
results below are examples of that size.

## Limits

The base edition is not made for higher-risk work: payments,
multi-user or real-time systems, sensitive data, public internet
exposure, or critical large-file, search, messaging or recovery
systems. Its review is basic by design — it is not a deep audit and
not independent validation. Results were measured on the specific
projects named here; your results will vary, and no outcome is
promised. If a project grows into any of the higher-risk areas above,
it has outgrown the base edition.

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
this repository and is not publicly available yet. No release date
and no price have been announced for it. This repository publishes
only the base edition.

## Other base editions

- [Rust](https://github.com/ghosrtbar/muse-rust-programming-methodology)
- [Python 3.13](https://github.com/ghosrtbar/muse-python-313-programming-methodology)
- [Python 3.14](https://github.com/ghosrtbar/muse-python-314-programming-methodology)
- [Central repository](https://github.com/ghosrtbar/muse-programming-methodology)

## Version, support and feedback

**Current version: Base Edition 1.0.1** (2026-12-31). When the base
package changes, the version number increases here, so this line
tells you whether your copy is current.

**No support is promised.** ghostbar and Shadow do not offer
individual support, response times, or fixes for specific projects.
The base edition is provided as is, for you to use with your own
agent.

**Improvements from people who try it are welcome** and will be
considered for future versions. If you test it, open a GitHub Issue
in this repository saying which language and version you used, which
agent, what kind of small project, what happened and what you
expected. Do not include personal data, credentials or private code.
Not every suggestion will be adopted, and no timeline is promised.

## License and use

Full terms: [LICENSE](LICENSE) · [LICENSE.es.md](LICENSE.es.md)

The **base edition published here is free of charge to use (not open source)**: you may download
it, use it in your own projects (including commercial ones), and copy
or adapt it for your own use. You may not sell or redistribute the
base package itself, or present it as your own work. It is provided
as is, without warranty.

The complete edition, currently in beta, is not included here and no
rights to it are granted by this repository: all rights to the
complete edition are reserved.

[Technical article](articulo-tecnico/en/article.md)
