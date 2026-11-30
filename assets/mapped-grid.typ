#import "logo.typ": mapped-grid
#import "palette.typ": ink, ivory, vermilion

#let wordmark(font: "Baskerville", size: 34pt, color: ink) = text(
  font: font,
  size: size,
  fill: color,
)[phase]

#let lockup(
  font: "Baskerville",
  size: 34pt,
  foreground: ink,
  accent: vermilion,
) = [
  #mapped-grid(width: 0.92 * size, foreground: foreground, accent: accent)
  #h(0.13 * size)
  #wordmark(font: font, size: size, color: foreground)
]

#let ui = ("Avenir Next", "Arial")
#let muted-ink = ink.lighten(30%)
#let rule = ink.lighten(75%)
#let caption(body) = text(
  font: ui,
  size: 9pt,
  weight: "medium",
  fill: muted-ink,
  body,
)
#let demo-panel(body, fill: none, height: 35mm, stroke: 0.6pt + rule) = block(
  width: 100%,
  height: height,
  fill: fill,
  stroke: stroke,
  align(center + horizon, body),
)

#set page(width: 224mm, height: 158mm, margin: (x: 12mm, y: 10mm), fill: ivory)
#set text(font: ui, size: 10pt, fill: ink)

#text(font: "Baskerville", size: 29pt)[Mapped grid]
#v(1mm)
#caption[The image of a Cartesian grid under $w = z + 0.29 z^2$.]

#v(5mm)
#grid(
  columns: (1fr, 1fr),
  gutter: 5mm,
  [
    #demo-panel(lockup(size: 42pt))
    #v(1mm)
    #caption[Light lockup]
  ],
  [
    #demo-panel(lockup(size: 42pt, foreground: ivory), fill: ink, stroke: none)
    #v(1mm)
    #caption[Dark lockup]
  ],
)

#v(5mm)
#grid(
  columns: (1fr, 1fr, 1fr),
  gutter: 5mm,
  [
    #demo-panel(height: 35mm)[
      #mapped-grid(width: 12mm)
      #linebreak()
      #wordmark(size: 24pt)
    ]
    #v(1mm)
    #caption[Stacked lockup]
  ],
  [
    #demo-panel(lockup(size: 27pt, accent: ink), height: 35mm)
    #v(1mm)
    #caption[Single-colour lockup]
  ],
  [
    #demo-panel(height: 35mm)[
      #grid(
        columns: (1fr, 1fr, 1fr),
        column-gutter: 5mm,
        ..((16, 12pt), (24, 18pt), (32, 24pt)).map(((px, width)) => [
          #block(height: 9mm)[#align(
            bottom + center,
            mapped-grid(width: width),
          )]
          #v(1mm)
          #caption[#px px]
        ]),
      )
    ]
    #v(1mm)
    #caption[Icon sizes]
  ],
)

#pagebreak()

#text(font: "Baskerville", size: 29pt)[Wordmark type]
#v(1mm)
#caption[Same mark and type size across six families.]

#let fonts = (
  ("Baskerville", [The closest match to the banner’s serif lettering.]),
  ("STIX Two Text", [A text serif designed for scientific publishing.]),
  ("Charter", [Sturdier strokes and a larger lowercase.]),
  ("Big Caslon", [A display serif with more contrast and character.]),
  ("Palatino", [Open letterforms and a more calligraphic rhythm.]),
  ("Avenir Next", [A sans-serif comparison with geometric forms.]),
)

#v(5mm)
#grid(
  columns: (1fr, 1fr),
  column-gutter: 5mm,
  row-gutter: 3.5mm,
  ..fonts.map(((font, note)) => [
    #demo-panel(lockup(font: font, size: 32pt), height: 20mm)
    #v(0.7mm)
    #text(weight: "semibold")[#font]
    #h(1.5mm)
    #caption(note)
  ]),
)
