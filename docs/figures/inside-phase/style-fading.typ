#import "../inside-phase.typ": *
#show: diagram.with(height: 260pt)

// At the proposed 256-pixel scale, a five-pixel gap lies one quarter
// of the way through the transition from four to eight pixels.
#let gap = 5
#let progress = (gap - 4) / (8 - 4)
#let visibility = progress * progress * (3 - 2 * progress)

// The ten inner rings share one style. The unit circle has its own.
// Keep all radii and stroke widths identical across panels.
#let panel(x, inner: false, outer: false) = {
  let y = 143pt
  let state(enabled) = if enabled { [on] } else { [off] }
  let percent(enabled) = if enabled { calc.round(100 * visibility) } else { 100 }

  caption(x, 18pt)[*Fading* · Inner #state(inner), outer #state(outer)]

  for radius in range(50, 101, step: gap) {
    let unit = radius == 100
    let fade = if unit { outer } else { inner }
    let colour = if unit { accent } else { sample }
    let paint = if fade { colour.transparentize((1 - visibility) * 100%) } else { colour }
    let width = if unit { 3pt } else { 1.75pt }
    let size = radius * 1pt

    place(
      top + left,
      dx: x - size,
      dy: y - size,
      circle(radius: size, stroke: width + paint),
    )
  }

  caption(x, y - 9pt)[Inner *#percent(inner)%*]
  caption(x, y + 9pt)[Outer *#percent(outer)%*]
}

#panel(126pt, inner: true)
#panel(378pt, outer: true)
