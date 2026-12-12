set unstable

backlog:
  backlog browser

compile-wasm:
  cargo build-wasm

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
[cache(inputs = "assets/logo.svg", outputs = "docs/theme/favicon.svg")]
_prepare-docs:
  mkdir -p docs/theme
  cp assets/logo.svg docs/theme/favicon.svg

[working-directory("assets")]
build-assets:
  typst c banner.typ banner.svg
  typst c logo.typ logo.svg
  
