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
| [`phase-cli`](crates/cli) | Command-line entry point. Currently prints the Phase version. |

Run these commands from the repository root.

```sh
cargo test --workspace
cargo build-wasm
cargo run -p phase-cli
```

`cargo build-wasm` builds only the plugin and its dependencies. Typst loads
the result from `target/wasm32-unknown-unknown/release/phase.wasm`.
