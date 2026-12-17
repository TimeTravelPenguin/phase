// Render f(z) = z on the square [-1, 1]² using the built WASM plugin.
#let phase = plugin("/target/wasm32-unknown-unknown/release/phase.wasm")
#let domain = (real: (-1, 1), imag: (-1, 1))
#let args = ("z", "z", domain, (3, 2)).map(cbor.encode)

#let actual = phase.phase_rgb(..args)

// The outer columns at ±2/3 distinguish centres from endpoints.
// At the top left, −2/3 + i/2 gives blue 98. The corner −1 + i gives 64.
#let expected = (
  ((0, 255, 98), (128, 255, 0), (255, 157, 0)), // Im = +1/2
  ((0, 98, 255), (128, 0, 255), (255, 0, 157)), // Im = −1/2
)

// Show the channel values in assertion failures, even for equal-length buffers.
#assert.eq(array(actual), expected.flatten())
