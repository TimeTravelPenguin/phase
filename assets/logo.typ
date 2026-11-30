#import "@preview/cetz:0.5.2": canvas, draw
#import "palette.typ": ink, ivory, vermilion

#set page(width: auto, height: auto, margin: 0pt, fill: none)

#let rotation = -16deg
#let sample-axis = range(36).map(idx => -1.05 + 2.1 * idx / 35)
#let grid-lines = (-0.8, 0, 0.8)
#let accent-line = 4

// Apply z + 0.29z² to the Cartesian grid, then rotate it for the mark.
#let transform((x, y)) = {
  let re = x + 0.29 * (x * x - y * y)
  let im = y + 0.58 * x * y
  (
    re * calc.cos(rotation) - im * calc.sin(rotation),
    re * calc.sin(rotation) + im * calc.cos(rotation),
  )
}

#let curves = {
  let vertical = grid-lines.map(x => sample-axis.map(y => transform((x, y))))
  let horizontal = grid-lines.map(y => sample-axis.map(x => transform((x, y))))
  let paths = vertical + horizontal
  let points = paths.fold((), (acc, path) => acc + path)
  let xs = points.map(point => point.first())
  let ys = points.map(point => point.last())
  let (left, right) = (calc.min(..xs), calc.max(..xs))
  let (bottom, top) = (calc.min(..ys), calc.max(..ys))
  let scale = 2.17 / calc.max(right - left, top - bottom)

  paths.map(path => path.map(((x, y)) => (
    1.3 + scale * (x - (left + right) / 2),
    1.25 + scale * (y - (bottom + top) / 2),
  )))
}

#let mapped-grid(width: 10mm, foreground: ink, accent: vermilion) = canvas(
  length: width / 2.6,
  baseline: (0, 0.86),
  {
    draw.hide(draw.rect((0, 0), (2.6, 2.5)), bounds: true)
    let pen(paint, weight) = (
      paint: paint,
      thickness: width * weight,
      cap: "round",
      join: "round",
    )

    for (idx, path) in curves.enumerate() {
      if idx != accent-line {
        draw.line(..path, stroke: pen(foreground, 0.047))
      }
    }

    draw.line(..curves.at(accent-line), stroke: pen(accent, 0.061))
  },
)

#mapped-grid(width: 24mm, foreground: rgb("#82776f"))
