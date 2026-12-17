set unstable

_default:
  just --list

backlog:
  backlog browser

compile-wasm:
  cargo build-wasm

# Build the plugin and run all Tytanic tests or the named tests.
[positional-arguments]
test-typst *args:
  cargo build-wasm --locked
  tt --root . run "$@"

bench *args:
  cargo build-wasm --locked
  python3 benchmarks/run.py {{args}}

bench-native size="600" runs="5":
  SYMBOLICA_HIDE_BANNER=1 PHASE_BENCH_SIZE={{quote(size)}} PHASE_BENCH_RUNS={{quote(runs)}} cargo bench --locked -p phase-core --bench native

build-docs: _prepare-docs
  mdbook build docs

serve-docs: _prepare-docs
  mdbook serve docs --open

[script]
build-doc-figures:
  set -eu
  output=docs/src/inside-phase/figures
  mkdir -p "$output"
  for source in docs/figures/inside-phase/*.typ; do
    name=$(basename "$source" .typ)
    for theme in light dark; do
      typst compile --root . --ignore-system-fonts --input "theme=$theme" \
        "$source" "$output/$name-$theme.svg"
    done
  done

[script]
[cache(inputs = "assets/logo.svg", outputs = "docs/theme/favicon.svg")]
_prepare-docs:
  mkdir -p docs/theme
  cp assets/logo.svg docs/theme/favicon.svg

[working-directory("assets")]
build-assets:
  typst c banner.typ banner.svg
  typst c logo.typ logo.svg
  
