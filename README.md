![banner](./assets/banner.svg)

[![Typst Package](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FTimeTravelPenguin%2Fphase%2Fmain%2Ftypst.toml&query=%24.package.version&prefix=v&logo=typst&label=package&color=239DAD)](https://typst.app/universe/package/phase)
[![MIT License](https://img.shields.io/badge/license-MIT-blue)](https://github.com/TimeTravelPenguin/phase/blob/main/LICENSE)
[![Documentation](https://img.shields.io/badge/documentation-736ad9)](https://TimeTravelPenguin.github.io/phase/)
<!-- [![Test Status](https://github.com/USERNAME/phase/actions/workflows/run_tests.yml/badge.svg)](https://github.com/USERNAME/phase/actions/workflows/run_tests.yml) -->

_Phase_ is both a CLI tool and package for Typst, aimed at providing fast, high-quality
visualisations of complex-valued functions.

> [!IMPORTANT]
> This project is still under early development.
> Many parts of this README will either not work or will be out-of-date.

## About

Within the field of mathematics, there are a many kinds of visualisations that are
difficult or time consuming to prepare. One such example is _Phase Portraits_ of
complex-valued functions.

Typically, you would need to use something like Python and package such as matplotlib (or
one of the many more use-case specific packages). Depending on what you want to produce
and the quality of the rendered output, it can be difficult to achieve the desired result.

Phase is my solution to this (or at least, something that will cover most uses). I want to
be able to create many diagrams within my Typst project, making things simpler when it
comes to compiling my final document or making minor changes.

Phase is powered in part by [Symbolica](https://symbolica.io/), which makes evaluations of
function expressions _FAST_! If things are still not fast enough, or you have a slightly
different use case, Phase is also a CLI application that allows you to generate figures in
bulk. The CLI offers many optimisations that the Typst plugin is unable to utilise, so
this may be more desirable for large documents with many different figures.

[Domain Coloring]: https://complex-analysis.com/content/domain_coloring.html

## Features

- [x] Render phase portraits directly in Typst, with hue showing the argument of `f(z)`.
- [ ] Render enhanced phase portraits with curves of constant phase, constant modulus,
      or both.

---

## Rust workspace

The Typst plugin and CLI both depend on `phase-core`.

| Crate                       | Purpose                                                                         |
| --------------------------- | ------------------------------------------------------------------------------- |
| [`phase-core`](crates/core) | Parses expressions, samples complex functions and renders RGB8 phase portraits. |
| [`phase-wasm`](crates/wasm) | Handles CBOR and exports `eval`, `eval_points` and `phase_rgb` to Typst.        |
| [`phase-cli`](crates/cli)   | Renders phase portraits to PNG and checks the Symbolica license.                |

Run these commands from the repository root.

```sh
cargo test --workspace
cargo build-wasm
cargo run -p phase-cli
```

`cargo build-wasm` builds only the plugin and its dependencies. Typst loads
the result from `target/wasm32-unknown-unknown/release/phase.wasm`.

### Render a portrait from the CLI

Build the native release binary and render a 4096 × 4096 portrait.

```sh
cargo build --release -p phase-cli
target/release/phase-cli render '(z^3 + 1) / (z^3 - 1)' --width 4096 -o portrait.png
```

Include the saved image in Typst with `#image("portrait.png", width: 10cm)`.
Subsequent document compiles can reuse the PNG. Run the render command again
with `--force` to replace an existing file after the new PNG finishes writing.

The default grid is 600 × 600 with both axes spanning `[-1.5, 1.5]`. The height
defaults to the width. Use `--parameter` to change the complex variable from `z`.

```sh
target/release/phase-cli render 'exp(w)' --parameter w --width 2400 --height 1600 \
    --real -3 3 --imag -2 2 -o exponential.png

target/release/phase-cli render 'z^2 - 1' --width 2048 \
    --radius 0 2 --angle -3.141592653589793 3.141592653589793 -o polar.png
```

Either `--radius` or `--angle` selects a polar grid. Radius increases from left
to right and angle in radians increases from bottom to top. The default polar
bounds are `[0, 1.5]` and `[-π, π]`. Each axis includes its endpoints. An axis
with one pixel uses its lower bound.

Phase streams full-width strips into a lossless RGB8 PNG. Each rendering thread
reuses one strip buffer of up to 128 KiB, or one row if it is wider. The CLI
reports the number of rendering threads used. It respects the available CPUs,
the number of strips and Symbolica's thread limit. Use `--threads 4` to request
at most four workers or `--threads 1` to render on the calling thread.

To see why a render used fewer threads than requested, pass `-v` or
`--verbose` before or after `render`. Phase writes the image dimensions,
evaluation mode, requested and available threads, strip count and selected
workers to stderr. Use `-vv` to also see whether the final PNG write allows
replacement.

```sh
target/release/phase-cli -v render 'z' --width 257 --height 347 --threads 4 -o debug.png
```

Setting `PHASE_LOG=debug` has the same effect as `-v` when no verbosity flags
are present. Use `-q` or `--quiet` to suppress diagnostics for one command.
The success summary and errors remain visible.

### Symbolica license for the CLI

The CLI looks for a [personal Symbolica key](https://symbolica.io/docs/installation/)
in priority order and stops at the first configured source.

| Priority | Source                          | Example                             |
| -------- | ------------------------------- | ----------------------------------- |
| 1        | Command-line argument           | `phase-cli --license YOUR_KEY`      |
| 2        | Environment variable            | `export SYMBOLICA_LICENSE=YOUR_KEY` |
| 3        | `.env` in the working directory | `SYMBOLICA_LICENSE=YOUR_KEY`        |

Prefer the environment or `.env` to keep keys out of command arguments and
process listings.

You can check the key before starting a long run.

```sh
cargo run -p phase-cli -- --check-license
```

The check exits with status 0 if Symbolica accepts the key and 1 if it is
missing or rejected. Normal runs allow Symbolica's restricted mode when no
key is configured. An empty or rejected key stops the run without trying
another source.

## Acknowledgement of AI Usage

I used AI throughout the development of Phase, primarily to help write project
specifications and manage tasks using [OpenSpec] and [Backlog]. Given the scope of the
project and the number of decisions involved, having some help organising my thoughts and
keeping track of those decisions made development considerably more manageable.

I also used AI to assist with writing code. Once a specification was complete, I worked
through the implementation one step at a time, asking for an explanation of the underlying
theory and the reasoning behind each proposed implementation. My goal was to understand
every part of the codebase well enough to explain, challenge and improve upon it myself.

What surprised me most was how much I learnt from the back-and-forth. Sometimes it exposed
gaps in my own understanding. Other times, suggesting a more idiomatic way of expressing
something in Rust led to discussions that uncovered useful invariants and ultimately made
the code easier to reason about.

I'm not particularly fond of _vibe coding_. This was a deliberately slower approach to
AI-assisted development, and one that allowed me to retain control over the design and
implementation of Phase at every step.

If you have any questions or concerns about how I've used AI in this project, feel free to
reach out or open a discussion!

[OpenSpec]: https://github.com/Fission-AI/OpenSpec
[Backlog]: https://github.com/MrLesk/Backlog.md

## References

Wegert, Elias. _Visual Complex Functions: An Introduction with Phase Portraits_. Birkhäuser, 2012.
