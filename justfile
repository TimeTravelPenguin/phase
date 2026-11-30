compile-wasm:
  cargo build-wasm

build-docs:
  mdbook build docs

serve-docs:
  mdbook serve docs --open

[working-directory("assets")]
build-assets:
  typst c banner.typ banner.svg
  typst c logo.typ logo.svg
  
