#import "../inside-phase.typ": *
#show: diagram.with(height: 182pt)

#let start = 52pt
#let span = 400pt
#let numerical = 49pt
#let pixels = 134pt
#let guide = (paint: rule, dash: "dotted")

// The same bounds enclose four gaps on the first axis and five cells on the second.
#for edge in (start, start + span) {
  segment((edge, numerical), (edge, pixels), stroke: guide)
}

#caption(252pt, 21pt)[*Numerical grid* · Four gaps of width 1]
#segment((start, numerical), (start + span, numerical))

#for (column, value) in ("−2", "−1", "0", "1", "2").enumerate() {
  let x = start + column * span / 4
  dot(x, numerical, paint: accent)
  caption(x, numerical + 19pt, box(fill: paper, inset: 2pt, [#value]))
}

#caption(252pt, 101pt)[*Pixel grid* · Five cells of width 0.8]
#let cell = span / 5

#for edge in range(6) {
  let x = start + edge * cell
  segment((x, pixels - 12pt), (x, pixels + 12pt))
}

#segment((start, pixels), (start + span, pixels))

#for (column, value) in ("−1.6", "−0.8", "0", "0.8", "1.6").enumerate() {
  let x = start + (column + 0.5) * cell
  dot(x, pixels)
  caption(x, pixels + 23pt, value)
}
