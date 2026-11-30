compile-wasm:
  cargo build-wasm

[working-directory("assets")]
build-assets:
  typst c banner.typ banner.svg
  typst c logo.typ logo.svg
  
