// Compare the raw plugin outputs before Typst decodes or displays them.
#let before = plugin(sys.inputs.at("baseline"))
#let after = plugin("/target/wasm32-unknown-unknown/release/phase.wasm")
#let cartesian = (real: (-1.5, 1.5), imag: (-1.5, 1.5))
#let polar = (radius: (0.0, 2.0), angle: (-calc.pi, calc.pi))

#for (f, domain, size) in (
  ("(z^3 + 1) / (z^3 - 1)", cartesian, (600, 600)),
  ("if(z, z^2, -1)", polar, (19, 13)),
  ("1/z", cartesian, (9, 3)),
  ("exp(z) + sin(z)", polar, (7, 1)),
  ("log(z)", cartesian, (17, 5)),
  ("z^5 + (2 + 3*𝑖)*z - 1", polar, (8, 7)),
  ("z", cartesian, (1, 1)),
) {
  let args = (f, "z", domain, size).map(cbor.encode)
  assert.eq(before.phase_rgb(..args), after.phase_rgb(..args), message: "phase_rgb " + f)
  assert.eq(before.eval(..args), after.eval(..args), message: "eval " + f)
}

#let points = ((0, 0), (1, 0), (2, -1), (0, 2), (-3, 3), (1, 1), (2, 2), (0, 0), (-2, -2))
#for f in ("z^2 + 1i", "if(z, 1, -1)", "1/z") {
  let args = (f, "z", points.map(pair => pair.map(float))).map(cbor.encode)
  assert.eq(before.eval_points(..args), after.eval_points(..args), message: "eval_points " + f)
}
