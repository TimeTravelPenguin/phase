# An ordinary portrait in Typst

Consider the function `(z^3 + 1) / (z^3 - 1)`. The numerator vanishes
at the three cube roots of −1 and the denominator at the three cube roots of 1.
All six points lie on the unit circle. In particular, there is a zero
at −1 and a pole at 1.

## What the plugin needs today

The [working Typst example](https://github.com/TimeTravelPenguin/phase/blob/main/benchmarks/portrait.typ)
passes the expression, parameter name, domain and resolution to
[`phase_rgb`](sampling.md#read-the-three-results-in-typst). Typst encodes
each argument separately as CBOR. The plugin returns three bytes per pixel, so a
600 × 600 portrait contains 1,080,000 bytes. Typst needs the dimensions
again to interpret the bytes as rows of pixels.

The example places the image at a width of 10 cm. That length controls
its size on the page. The resolution controls how many points Phase
samples, and the domain determines where those points lie.

## Why the domain is required

The bounds change what a reader can see. With both axes spanning
[−1.5, 1.5], the zero at −1 and the pole at 1 each have half a unit of
space before the nearest edge. With bounds [−1, 1], those points sit on
the edges, cutting off half of each neighbourhood. Both pictures can
look plausible even if the author meant to draw the other one.

The proposed Typst helper therefore requires the domain. An author can
define it once and reuse it across figures. The helper would handle
CBOR encoding and image decoding. Omitting contours gives an ordinary
portrait.

```typ
#let domain = phase.cartesian(real: (-1.5, 1.5), imag: (-1.5, 1.5))
#phase.portrait("(z^3 + 1) / (z^3 - 1)", domain)
```

An editor may show only part of a function signature. If the helper
silently chose bounds, the author could miss that choice entirely.
Declaring `domain` as a required positional parameter lets Typst report
`missing argument: domain` at the call site, before any rendering.
The call takes the domain directly as its second argument.

## Naming the input variable

The expression tells Phase what to compute. The parameter tells Phase
which variable receives the complex coordinate of each pixel.
The [plugin](https://github.com/TimeTravelPenguin/phase/blob/main/crates/wasm/src/lib.rs)
parses the two strings separately and passes the parameter to the
[evaluator](evaluation.md#work-through-five-samples).

Consider `z^2 + 1` on the square above at 3 × 3. The middle column
samples `i`, `0` and `−i` from top to bottom. Squaring and adding one
gives `0`, `1` and `0`, so the pixels are black, red and black.
Renaming both the variable and the parameter to `w` leaves all 27 RGB
bytes unchanged.

The proposed Typst helper defaults to `parameter: "z"`, matching the
[CLI](https://github.com/TimeTravelPenguin/phase/blob/main/crates/cli/src/render.rs).
Use the named argument to change the variable. These two calls would
produce the same portrait.

```typ
#phase.portrait("z^2 + 1", domain, resolution: (3, 3))
#phase.portrait("w^2 + 1", domain, parameter: "w", resolution: (3, 3))
```

The helper always passes the selected name to the plugin as its second
CBOR argument. Omitting `parameter: "w"` in the second call would send
`"z"`, leaving `w` undefined. The plugin reports an error when compiling
the expression. A constant such as `1` works with either name because
it ignores the input coordinate. An expression such as `w^2 + z` has
two names, so guessing one would still leave the other undefined.

## Telling the axes apart

The domain constructor has a different problem. Both axes take a pair
of numbers. For `z - 1.5`, the zero lies at (1.5, 0). A real range of
[−2, 2] and an imaginary range of [−1, 1] include it. Exchanging the
ranges puts the zero outside the picture, even though both pairs are
still valid.

To check this on a 4 × 1 image, follow the rightmost pixel. Its centre
lies at 1.5 in the wide domain, so the function returns zero and the
pixel is black. After exchanging the ranges, the centre lies at 0.75.
The function returns −0.75, giving cyan. Both calls succeed.

The proposed Cartesian constructor names both ranges so the reader can
identify each axis without remembering an argument order.

```typ
#let domain = phase.cartesian(real: (-2, 2), imag: (-1, 1))
```

Typst requires defaults for named parameters in user-defined functions.
The constructor would use `none` to mark a missing argument. If either
range is missing, it would name that axis in an error before calling
the plugin. The author must supply both ranges. Writing `imag:` first
leaves the domain unchanged.

## Matching the resolution to the domain

Return to the six zeros and poles on the unit circle. They form a
regular hexagon. To see what happens to its shape in a rectangular
image, keep the imaginary bounds and widen the real range.

```typ
#let domain = phase.cartesian(
  real: (-8 / 3, 8 / 3),
  imag: (-1.5, 1.5),
)
```

The real span is 16/3 and the imaginary span is 3. At 1200 pixels
across, one unit occupies `1200 ÷ (16/3) = 225` pixels. To use that same
scale vertically, the three imaginary units need `3 × 225 = 675` rows.

| Resolution | Pixels per real unit | Pixels per imaginary unit |
| --- | ---: | ---: |
| 1200 × 675 | 225 | 225 |
| 675 × 675 | 126.5625 | 225 |

With square pixels on the page, the first resolution preserves the
regular hexagon. The second compresses it horizontally.
Both images cover exactly the same domain.

The proposed Cartesian helper accepts two pixel counts or lets the
author write `auto` for one dimension. These three calls all request
the same 1200 × 675 image.

```typ
#let expression = "(z^3 + 1) / (z^3 - 1)"
#phase.portrait(expression, domain, resolution: (1200, 675))
#phase.portrait(expression, domain, resolution: (1200, auto))
#phase.portrait(expression, domain, resolution: (auto, 675))
```

| Given | Calculation | Result |
| --- | --- | --- |
| Width | width × imaginary span ÷ real span | 1200 × 3 ÷ (16/3) = 675 rows |
| Height | height × real span ÷ imaginary span | 675 × (16/3) ÷ 3 = 1200 columns |

Typst would resolve `auto` before calling the plugin. The plugin still
receives two positive integer counts. Fractional results need rounding,
and very narrow domains can produce large images, so the helper must
check the dimensions before rendering. Supplying both counts directly
lets authors choose unequal scales. A radius and an angle have different
units, so their spans alone give no equivalent rule for polar domains.

## Choosing a shape for the figure

Omitting `resolution:` in the proposed Typst helper requests **1200 × 1200 pixels**.
The bounds stay as written. This gives equal scales for the square domain
at the start of the chapter. On the wider domain above, the same default
compresses the hexagon horizontally. Use `(1200, auto)` to follow the
domain's shape.

### Constructing a resolution from a ratio

Sometimes the layout determines the shape first. A slide might have a
16∶9 slot and space for 1200 pixels across. The proposed `resolution`
helper takes the width-to-height ratio as a required positional argument.
Typst can then report `missing argument: ratio` at the call site.
Exactly one named pixel count fixes the size.

```typ
#let slide = phase.resolution((16, 9), width: 1200)
#let same-size = phase.resolution((16, 9), height: 675)
#phase.portrait(expression, domain, resolution: slide)
```

Both calls to `resolution` give `(1200, 675)`. Given the width, multiply
by 9/16 to find the height. Given the height, multiply by 16/9 to find
the width.
The pair can be reused for several panels. Check that each domain has
the same proportions if equal scales matter.

The ratio alone gives no pixel count. Both 640 × 360 and 1200 × 675
fit the same slot. If neither dimension is supplied, the helper should
ask for one. If both are supplied, the author can pass the pair directly
as `resolution: (1200, 675)`. This avoids deciding which input to ignore
when the two counts disagree with the ratio.

### Reusing a document setting

Typst's `.with` lets an author set a resolution once for a document.
Here `plot` uses 640 columns for the first two figures and the author
requests 1200 for the third.

```typ
#let plot = phase.portrait.with(resolution: (640, auto))
#plot("z", domain)
#plot("z^2", domain)
#plot(expression, domain, resolution: (1200, auto))
```

## When a dimension falls between pixels

Consider a 2∶1 rectangle with a fixed width of five pixels. Equal
scales would require 2.5 rows. The choice between two and three rows
changes which points Phase evaluates.

For `f(z) = z` on [−2, 2] × [−1, 1], the middle column lies on the
imaginary axis. At 5 × 2 its two centres are at 0.5i and −0.5i.
At 5 × 3 the middle pixel lands on zero and the plugin returns black.
Both sizes cover the full domain. The difference follows from
[sampling cell centres](sampling.md#five-points-or-five-cells).

The design for both `resolution` and Cartesian `auto` preserves the
supplied count and rounds only the calculated dimension to the nearest
pixel. Exact halves round up, so the five-column example gets three
rows. Always rounding up is useful for a minimum pixel requirement,
but it can add almost a whole pixel when matching a ratio.

| Width at 16∶9 | Ideal height | Nearest, halves up | Always up |
| ---: | ---: | ---: | ---: |
| 1000 | 562.5 | 563 | 563 |
| 1001 | 563.0625 | 563 | 564 |
| 1002 | 563.625 | 564 | 564 |

### Keeping a half-pixel intact

At a width of 50 and a ratio of 100∶29, the ideal height is 14.5.
In Typst 0.15.1, `50 * (29 / 100)` gives `14.499999999999998`.
Rounding that value gives 14. For an integer ratio, dividing the
integer product 1450 by 100 gives a quotient of 14 and a remainder
of 50. The remainder is exactly half the divisor, so the rounding
rule gives 15. Large products can overflow even when the final
answer fits. Cancelling common factors first can help, though the
remaining product still needs an overflow check.

Cartesian spans can be floating-point values. Typst's
[`calc.round`](https://typst.app/docs/reference/foundations/calc/)
rounds positive halves up and preserves the input type. A rounded
`3.0` is still a float. The current plugin rejects that CBOR value
as a dimension and accepts the integer `3`. Check the result and
convert it to an integer before encoding.

### When the calculated dimension rounds to zero

A dimension smaller than one pixel can still round to one. Consider
`phase.resolution((4000, 1), width: 1200)`. The ideal height is the
width divided by 4000. Cartesian `auto` gives the same calculation for
a real span of 4000 and an imaginary span of 1.

| Supplied width | Ideal height | Nearest integer |
| ---: | ---: | ---: |
| 1200 | 0.3 | 0 |
| 1999 | 0.49975 | 0 |
| 2000 | 0.5 | 1 |
| 4000 | 1 | 1 |

The plugin accepts a single row and samples the midpoint of the
imaginary interval. It rejects zero rows. A width of 2000 is the
first that rounds to one row, while 4000 is the smallest width that
reproduces the requested ratio exactly. The same reasoning applies to
a single column when the author supplies the height.

If the calculated dimension rounds to zero, the proposed helper reports
an error before rendering. Silently forcing a single row would change
4000∶1 to 1200∶1 in this example. A useful diagnostic gives the author
enough information to choose the next step.

```text
The calculated height of 0.3 pixels rounds to zero.
Increase the width to at least 2000 pixels, or request (1200, 1) explicitly.
```

## Validating a resolution

### Checking the arguments

The ratio describes proportions. The counts describe whole pixels.
Checking these separately lets the proposed helper explain an error
in the author's own terms before it calls the plugin.

| Input | Problem | Suggested correction |
| --- | --- | --- |
| `resolution: (1200, 0)` | An explicit count must be positive. | Supply a height of at least one pixel. |
| `resolution: (1200.0, 675)` | The plugin expects integer counts, even when a float has no fractional part. | Use `(1200, 675)`. |
| `resolution: (auto, auto)` | The domain supplies proportions but no pixel count. | Fix one dimension or omit the pair for the square default. |
| `phase.resolution((16, 0), width: 1200)` | A ratio needs two positive, finite components. | Supply the intended proportions, for example `(16, 9)`. |

The calculation itself can overflow. For example, two equal spans of
`1e308` describe a square. In Typst, `1200 * 1e308 / 1e308` overflows
at the multiplication. Taking the ratio first gives the expected 1200
in this case. As the [half-pixel example](#keeping-a-half-pixel-intact)
shows, changing the order alone cannot solve every precision problem.

### Limits of a raster

Typst checks the arguments and resolves the two pixel counts. Rust
knows how the renderer stores the pixels and which sizes its target
can represent. Keeping these checks in Rust also protects callers who
use the plugin directly.

The current [RGB renderer](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/rendering/portrait.rs)
uses `checked_mul` to calculate the pixel count. For example, 65,536 ×
65,536 is 2³² pixels. On the current 32-bit WASM target this exceeds
`usize`, so the calculation fails before any pixel buffer is allocated.

If the count fits, `try_reserve_exact` attempts to reserve the storage
for three-byte pixels. This can fail because the requested
[Rust allocation](https://doc.rust-lang.org/std/alloc/struct.Layout.html)
cannot be represented or because memory is unavailable. A maximum pixel
count copied into Typst could drift as the renderer changes, and it
would tell us little about the memory available during a compile.

### A valid image can still be expensive

Consider a real span of 1 and an imaginary span of 100. An author
requesting `(1200, auto)` gets 1200 × 120,000 pixels. The RGB data
alone would occupy 432,000,000 bytes, about 412 MiB. Typst 0.15.1
[copies the plugin output](https://github.com/typst/typst/blob/v0.15.1/crates/typst-library/src/foundations/plugin.rs#L597-L612)
and [copies the bytes again when decoding the raster](https://github.com/typst/typst/blob/v0.15.1/crates/typst-library/src/visualize/image/raster.rs#L101-L151).
The raw buffer size therefore understates the memory needed for a compile.

The proposed helper leaves the choice of detail with the author and
applies no extra pixel cap. [Typst can reuse a plugin result](https://typst.app/docs/reference/foundations/plugin/)
when the arguments match. For example, changing the width on the page
can leave all four arguments unchanged. A new resolution changes the
plugin input. The first render still needs enough memory to finish.

### Explaining a failed render

Consider a taller domain with real span 1 and imaginary span 600.
An author who wants 1200 pixels on the long side might accidentally
fix the width. With `(1200, auto)`, the height becomes
`1200 × 600 = 720000`. The current plugin reports
`Resolution is too large for an RGB image buffer` when given those
dimensions. The plugin receives two integers, so it can include the
size in a short error without having to know which axis the author fixed.
For example, a proposed message is

```text
Cannot create a 1200 × 720,000 RGB image. Try a smaller resolution.
```

To put 1200 pixels on the long side, use `(auto, 1200)`. This keeps
the same domain and gives a 2 × 1200 image with 7,200 RGB bytes.
Phase leaves the choice of axis to the author.

[Typst reports a plugin trap separately](https://github.com/typst/typst/blob/v0.15.1/crates/typst-library/src/foundations/plugin.rs#L488-L516).
If the host itself runs out of memory, Phase may never get a chance
to explain the failure.

## Sizing a portrait for publication

Start with the width the **raster itself** will occupy on the page.
For a figure with axes and a colour bar, the raster may occupy only
part of a column. Its effective density in pixels per inch (ppi) is
`pixel width × 25.4 ÷ width in mm`. To meet a minimum density, reverse
the calculation and round the required pixel count up.

At 100 mm, a target of 300 ppi needs at least 1182 pixels. This is why
the proposed Typst helper defaults to **1200 × 1200**. The CLI keeps
its 600 × 600 default. The table gives calculated densities rounded to
the nearest whole ppi. Memory counts only the raw RGB8 pixels.

| Pixels | 90 mm | 100 mm | 180 mm | RGB bytes |
| --- | ---: | ---: | ---: | ---: |
| 600 × 600 | 169 | 152 | 85 | 1,080,000 |
| 1024 × 1024 | 289 | 260 | 144 | 3,145,728 |
| 1200 × 1200 | 339 | 305 | 169 | 4,320,000 |
| 1800 × 1800 | 508 | 457 | 254 | 9,720,000 |
| 2400 × 2400 | 677 | 610 | 339 | 17,280,000 |

To check the density after layout, run `pdfimages -list figure.pdf`
and read the `x-ppi` and `y-ppi` columns. With the rational function at
the start of this chapter, the working example placed the raster at
10 cm. Typst 0.15.1 embedded the 600 × 600 image at 152 ppi on both axes.
Changing just the resolution to 1200 × 1200 gave 305 ppi on both axes.
The compressed file size depends on the image and file format.

### Publisher guidelines

The following publisher guides were checked on 18 December 2026.
Some use dots per inch (dpi) when specifying the required raster
density. Check the intended journal, figure type and final print size
before choosing an export resolution.

| Guide | What to check |
| --- | --- |
| [IEEE journals](https://journals.ieeeauthorcenter.ieee.org/create-your-ieee-journal-article/create-graphics-for-your-article/resolution-and-size/) | Colour rasters should exceed 300 dpi. At IEEE's column widths, 1200 pixels gives about 343 ppi for one column (3.5 inches) and 168 ppi for two (7.16 inches). |
| [Elsevier](https://www.elsevier.com/about/policies-and-standards/author/artwork-and-media-instructions/artwork-sizing) | The guide specifies 300 dpi for halftones, 500 for combination artwork and 1000 for line art. At 90 mm, it lists 1063 pixels for halftones and 1772 for combination artwork. |
| [American Mathematical Society](https://www.ams.org/arc/graphics/graphics-guidelines.pdf#page=1) | A raster combining halftones and line work calls for 600 ppi at final size. At 100 mm that takes at least 2363 pixels. |
| [Nature](https://research-figure-guide.nature.com/figures/building-and-exporting-figure-panels/) | Printed widths are 89 or 183 mm. The 170 mm height limit rules out a square spanning both columns. |
| [PLOS One](https://journals.plos.org/plosone/s/figures) | The target is 300–600 dpi. At 300 dpi the width is 789–2250 pixels and the maximum height is 2625 pixels. Keep each figure file under 10 MB. |

If the journal treats a portrait with rasterised contours as combination
art, use its higher target. For example, a 2400-pixel raster at 100 mm
gives about 610 ppi. Render at that size so Phase samples the extra
detail. Enlarging an existing image cannot recover it.
