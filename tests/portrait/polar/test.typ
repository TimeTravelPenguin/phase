// Render f(z) = z over a quarter turn. Each point's hue equals its angle.
#let phase = plugin("/target/wasm32-unknown-unknown/release/phase.wasm")
#let domain = (radius: (1, 2), angle: (0, calc.pi / 2))
#let args = ("z", "z", domain, (1, 2)).map(cbor.encode)

#let actual = phase.phase_rgb(..args)

// Each row spans 45°. Sample half a step below 90° and 45° respectively.
// The larger angle comes first, so reversing the rows also fails this check.
#let expected = (
  (223, 255, 0), // 67.5°
  (255, 96, 0),  // 22.5°
)

#assert.eq(array(actual), expected.flatten())
