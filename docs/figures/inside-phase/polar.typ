#import "../inside-phase.typ": *
#show: diagram.with(height: 242pt)

#let baseline = 196pt
#let unit = 76pt
#let column = 126pt
#let origin = 296pt

#caption(column, 20pt)[*Image coordinates*]
#caption(origin + unit, 20pt)[*Complex plane*]

// The two image rows share the same radial interval, from 1 to 2.
#for (index, angle) in ("0°", "45°", "90°").enumerate() {
  let y = baseline - index * unit
  segment((column - unit / 2, y), (column + unit / 2, y))
  caption(column - unit / 2 - 19pt, y, angle)
}

#for radius in (1, 2) {
  let x = column + (radius - 1.5) * unit
  segment((x, baseline), (x, baseline - 2 * unit))
  caption(x, baseline + 19pt, str(radius))
}

#let guide = (paint: rule, thickness: 1pt, dash: "dashed")
#segment((column, baseline), (column, baseline - 2 * unit), stroke: guide)
#caption(column, baseline + 19pt)[1.5]

// Clip to the first quadrant, leaving room for the stroke along the outer edge.
#let arc(radius, stroke) = {
  let padding = 1pt
  let extent = radius + padding
  let ring = circle(radius: radius, stroke: stroke)
  let quadrant = box(
    width: extent,
    height: extent,
    clip: true,
    place(top + left, dx: -radius, dy: padding, ring),
  )

  place(top + left, dx: origin, dy: baseline - extent, quadrant)
}

#let point(radius, angle) = (
  origin + radius * unit * calc.cos(angle),
  baseline - radius * unit * calc.sin(angle),
)

#for angle in (0deg, 90deg) {
  segment((origin, baseline), point(2.2, angle))
}

#segment(point(1, 45deg), point(2, 45deg))
#arc(unit, 1pt + rule)
#arc(1.5 * unit, guide)
#arc(2 * unit, 1pt + rule)
#caption(origin + 2.4 * unit, baseline)[Re]
#caption(origin - 18pt, baseline - 2 * unit)[Im]
#caption(origin, baseline + 19pt)[0]

#for radius in (1, 1.5, 2) {
  caption(origin + radius * unit, baseline + 19pt, str(radius))
}

// Label both views so the mapping remains legible without colour.
#for (name, angle, paint) in (("A", 67.5deg, sample), ("B", 22.5deg, accent)) {
  let y = baseline - angle / 45deg * unit
  dot(column, y, paint: paint)
  caption(column + 17pt, y, strong(name))
  caption(column + 67pt, y, str(angle.deg()) + "°")

  let (x, y) = point(1.5, angle)
  dot(x, y, paint: paint)
  caption(x + 13pt, y - 10pt, strong(name))
}
