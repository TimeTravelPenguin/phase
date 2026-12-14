#import "../inside-phase.typ": *
#show: diagram.with(height: 238pt)

// One unit has the same length in both examples, including the half-unit radius.
#let unit = 38pt
#let midline = 116pt

#let square-grid(centre, count) = {
  let half = count * unit / 2
  let left-edge = centre - half
  let top-edge = midline - half

  for edge in range(count + 1) {
    let x = left-edge + edge * unit
    let y = top-edge + edge * unit
    segment((x, top-edge), (x, midline + half))
    segment((left-edge, y), (centre + half, y))
  }

  for row in range(count) {
    for column in range(count) {
      dot(left-edge + (column + 0.5) * unit, top-edge + (row + 0.5) * unit)
    }
  }
}

#let odd = 134pt
#let even = 370pt
#caption(odd, 20pt)[*3 × 3 pixels*]
#caption(even, 20pt)[*4 × 4 pixels*]
#square-grid(odd, 3)
#square-grid(even, 4)

#dot(odd, midline, paint: accent, radius: 5pt)
#caption(odd, 215pt)[One sample at the origin]

#let radius = unit / 2
#place(
  top + left,
  dx: even - radius,
  dy: midline - radius,
  circle(radius: radius, stroke: 2pt + accent),
)
#caption(even, 215pt)[No sample inside the circle]
