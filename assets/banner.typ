#import "@preview/cetz:0.5.2": canvas, draw
#import "palette.typ": ink, ivory, vermilion

#let banner-width = 245mm
#let banner-height = 70mm
#set page(width: banner-width, height: banner-height, margin: 0pt, fill: ink)
#set text(
  font: "Hoefler Text",
  fill: ivory,
  top-edge: "bounds",
  bottom-edge: "bounds",
)

#let strands = canvas({
  let start = (15.05, 2.2)
  let end = (21.1, 4.75)
  let (start-x, start-y) = start
  let (end-x, end-y) = end
  let (dx, dy) = (end-x - start-x, end-y - start-y)
  let (mid-x, mid-y) = (start-x + dx / 2, start-y + dy / 2)
  let heights = (
    -1.94,
    -1.12,
    -0.72,
    -0.49,
    -0.32,
    -0.20,
    -0.10,
    0,
    0.12,
    0.24,
    0.37,
    0.72,
    0.88,
    1.65,
  )

  // Fix the canvas to the banner frame, even where arcs extend beyond it.
  draw.hide(
    draw.rect((0, 0), (banner-width / 1cm, banner-height / 1cm)),
    bounds: true,
  )

  draw.floating({
    // Taper the highlighted semicircle to a point at each ivory join.
    let radius = calc.sqrt(dx * dx + dy * dy) / 2
    let chord-angle = calc.atan2(dx, dy)
    let steps = 240
    let edge(side) = range(steps + 1).map(idx => {
      let sweep = 180deg * idx / steps
      let angle = chord-angle + 180deg - sweep
      let from-join = calc.min(sweep, 180deg - sweep)
      let t = calc.min(1, from-join / 2deg)
      let taper = t * t * (3 - 2 * t)
      let edge-radius = radius + side * (0.9pt / 1cm) * taper

      (
        mid-x + edge-radius * calc.cos(angle),
        mid-y + edge-radius * calc.sin(angle),
      )
    })

    draw.line(
      ..edge(1),
      ..edge(-1).rev(),
      close: true,
      fill: vermilion,
      stroke: none,
    )

    for height in heights {
      let through = (mid-x - height * dy, mid-y + height * dx)
      let stroke = 0.75pt + ivory

      if height == 0 {
        draw.line(start, end, stroke: stroke)
      } else {
        draw.arc-through(start, through, end, stroke: stroke)
      }
    }
  })
})

#let dash = box(width: 2.5mm, place(center, dy: -1.5mm, [-]))
#block(width: banner-width, height: banner-height, clip: true)[
  #place(top + left, strands)
  #place(top + left, dx: 14mm, dy: 21.5mm, text(size: 76pt)[phase])
  #place(top + left, dx: 14.5mm, dy: 49.2mm, text(size: 17pt)[
    Complex#dash;valued Visualisations in Typst
  ])
]
