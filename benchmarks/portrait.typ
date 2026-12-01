#set page(height: auto, width: auto, margin: 0cm, fill: none)
#let phase = plugin("/target/wasm32-unknown-unknown/release/phase.wasm")
#let resolution = (600, 600)
#let domain = (real: (-1.5, 1.5), imag: (-1.5, 1.5))
#let pixels = phase.phase_rgb(..(sys.inputs.expr, "z", domain, resolution).map(cbor.encode))
#image(
  pixels,
  format: (encoding: "rgb8", width: resolution.first(), height: resolution.last()),
  width: 10cm,
  scaling: "smooth",
)
