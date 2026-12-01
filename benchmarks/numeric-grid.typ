#let phase = plugin("/target/wasm32-unknown-unknown/release/phase.wasm")
#let domain = (real: (-1.5, 1.5), imag: (-1.5, 1.5))
#let inputs = ("(z^3 + 1) / (z^3 - 1)", "z", domain, (600, 600)).map(cbor.encode)
#assert(phase.eval(..inputs).len() > 0)
