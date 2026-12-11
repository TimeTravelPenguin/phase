![banner](./assets/banner.svg)

[![Typst Package](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FTimeTravelPenguin%2Fphase%2Fmain%2Ftypst.toml&query=%24.package.version&prefix=v&logo=typst&label=package&color=239DAD)](https://typst.app/universe/package/phase)
[![MIT License](https://img.shields.io/badge/license-MIT-blue)](https://github.com/TimeTravelPenguin/phase/blob/main/LICENSE)
[![Documentation](https://img.shields.io/badge/documentation-736ad9)](https://TimeTravelPenguin.github.io/phase/)
<!-- [![Test Status](https://github.com/USERNAME/phase/actions/workflows/run_tests.yml/badge.svg)](https://github.com/USERNAME/phase/actions/workflows/run_tests.yml) -->

_Phase_ is a package for Typst, aimed at providing fast, high-quality visualisations of
complex-valued functions.

> [!IMPORTANT]
> This project is still under early development.
> Many parts of this README will either not work or will be out of date.

---

## Rust workspace

The Typst plugin and CLI both depend on `phase-core`.

| Crate | Purpose |
| --- | --- |
| [`phase-core`](crates/core) | Parses expressions, samples complex functions and renders RGB8 phase portraits. |
| [`phase-wasm`](crates/wasm) | Handles CBOR and exports `eval`, `eval_points` and `phase_rgb` to Typst. |
| [`phase-cli`](crates/cli) | Prints the Phase version and checks the Symbolica license. |

Run these commands from the repository root.

```sh
cargo test --workspace
cargo build-wasm
cargo run -p phase-cli
```

`cargo build-wasm` builds only the plugin and its dependencies. Typst loads
the result from `target/wasm32-unknown-unknown/release/phase.wasm`.

### Symbolica license for the CLI

The CLI looks for a [personal Symbolica key](https://symbolica.io/docs/installation/)
in priority order and stops at the first configured source.

| Priority | Source | Example |
| --- | --- | --- |
| 1 | Command-line argument | `phase-cli --license YOUR_KEY` |
| 2 | Environment variable | `export SYMBOLICA_LICENSE=YOUR_KEY` |
| 3 | `.env` in the working directory | `SYMBOLICA_LICENSE=YOUR_KEY` |

Prefer the environment or `.env` to keep keys out of command arguments and
process listings. Git ignores `.env` in this repository.

You can check the key before starting a long run.

```sh
cargo run -p phase-cli -- --check-license
```

The check exits with status 0 if Symbolica accepts the key and 1 if it is
missing or rejected. Normal runs allow Symbolica's restricted mode when no
key is configured. An empty or rejected key stops the run without trying
another source.
