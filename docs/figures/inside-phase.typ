// Common drawing style for Inside Phase. Each illustration supplies its geometry.
#import "/assets/palette.typ": ink, ivory, vermilion

#let theme = sys.inputs.at("theme", default: "light")
#assert(
  theme in ("light", "dark"),
  message: "expected theme=light or theme=dark",
)
#let dark = theme == "dark"

#let paper = if dark { ink } else { ivory }
#let foreground = if dark { ivory } else { ink }
#let rule = if dark { rgb("#938981") } else { rgb("#968b80") }
#let sample = if dark { rgb("#69d8cc") } else { rgb("#006e69") }
#let accent = if dark { rgb("#ff8969") } else { vermilion }

// Coordinates are lengths measured from the top left of a fixed-width page.
#let diagram(body, height: auto) = {
  set page(width: 504pt, height: height, margin: 0pt, fill: paper)
  set text(font: "Libertinus Serif", size: 13pt, fill: foreground)
  body
}

// Centre the label on (x, y), independently of the width of the text.
#let caption(x, y, body) = context {
  let size = measure(body)
  place(top + left, dx: x - size.width / 2, dy: y - size.height / 2, body)
}

#let segment(start, end, stroke: 0.9pt + rule) = place(
  top + left,
  line(start: start, end: end, stroke: stroke),
)

#let dot(x, y, paint: sample, radius: 3.6pt) = place(
  top + left,
  dx: x - radius,
  dy: y - radius,
  circle(radius: radius, fill: paint, stroke: 1pt + paper),
)
