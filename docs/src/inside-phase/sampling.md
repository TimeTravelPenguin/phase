# Where a sample lands

A domain gives us bounds. A resolution gives us counts. To turn them into
coordinates we still need to decide what the bounds mean. Consider five
samples across the real interval [−2, 2].

<div class="phase-diagram" role="img" aria-label="The first and last numerical samples touch the bounds. Five pixels fill the same interval with one sample halfway inside each cell.">
  <img class="phase-light" src="figures/centres-light.svg" alt="">
  <img class="phase-dark" src="figures/centres-dark.svg" alt="">
</div>

## Five points or five cells

For a numerical grid, the first and last points sit at the bounds. Five
points leave **four gaps**, so a span of four units gives a step of one.
For an image, the same span holds **five cells**. Each cell has width 0.8
and the first centre lies 0.4 units from the left edge.

| Column | Numerical coordinate | Pixel edges | Pixel centre |
| ---: | ---: | --- | ---: |
| 0 | −2 | −2 to −1.2 | −1.6 |
| 1 | −1 | −1.2 to −0.4 | −0.8 |
| 2 | 0 | −0.4 to 0.4 | 0 |
| 3 | 1 | 0.4 to 1.2 | 0.8 |
| 4 | 2 | 1.2 to 2 | 1.6 |

With a single row over the imaginary interval [2, 4], the numerical
convention takes the lower bound, 2. The pixel covers the entire interval
and its centre is 3. That explains the two possible middle samples
[at the start of this guide](index.md), 2i and 3i.

For a single pixel over [2, 6] × [−4, −2], the two coordinates are
particularly easy to distinguish. The numerical grid starts at 2 − 4i.
The pixel's centre is 4 − 3i. A test using only symmetric bounds could
accidentally pass if the implementation always returned zero for one cell.

## Follow one pixel through the CLI and Typst

Use the same rectangle and the identity function `f(z) = z`. The
midpoints are `(2 + 6) / 2 = 4` and `(−4 + (−2)) / 2 = −3`. The CLI
and the plugin therefore colour the point `4 − 3i`.

```sh
phase-cli render z --width 1 --real 2 6 --imag -4 -2 -o single.png
```

The height defaults to the width. The PNG contains a single RGB8 pixel.
Its hue is about 323.13°, between magenta and red. The blue channel
rounds to `255 × (360 − 323.13) / 60 ≈ 157`, so the decoded pixel is
`[255, 0, 157]`.

| Typst export | Input for the identity function | Result |
| --- | --- | --- |
| `phase_rgb` | The same rectangle at 1 × 1 | Three raw bytes `[255, 0, 157]` |
| `eval` | The same rectangle at 1 × 1 | One numerical row containing `2 − 4i` |
| `eval_points` | The centre, the lower-left corner, then the centre again | A flat sequence `4 − 3i`, `2 − 4i`, `4 − 3i` |

### Read the three results in Typst

Build the plugin with `cargo build-wasm --locked` and compile the
following example with the repository as Typst's root. The first two
calls share [four separately encoded arguments](testing.md#four-encoded-inputs-one-image).
The third takes an explicit list of points in place of the domain and
resolution.

```typ
#let phase = plugin("/target/wasm32-unknown-unknown/release/phase.wasm")
#let domain = (real: (2, 6), imag: (-4, -2))
#let args = ("z", "z", domain, (1, 1)).map(cbor.encode)

#let rows = cbor(phase.eval(..args))
#let pixels = phase.phase_rgb(..args)

#let points = ((4, -3), (2, -4), (4, -3))
#let pairs = points.map(pair => pair.map(float))
#let values = cbor(phase.eval_points(..("z", "z", pairs).map(cbor.encode)))

#assert.eq(rows.first().first(), (re: 2, im: -4))
#assert.eq(array(pixels), (255, 0, 157))
#assert.eq(values, ((re: 4, im: -3), (re: 2, im: -4), (re: 4, im: -3)))
```

`rows.first()` selects a row and the second `first()` selects a value
within it. The portrait already contains RGB8 bytes. Here `array(pixels)`
exposes the channels for comparison. To display the image, pass `pixels`
directly to Typst's RGB8 decoder.

The explicit point list lets us inspect both the centre and the corner.
Its decoder expects floating-point pairs even when the domain accepts
integer bounds. The inner `map(float)` converts each coordinate before
CBOR encoding. The last assertion checks that the repeated centre
survives in its original position in the flat result.

## Locating a pixel on the page

Let `i` be the zero-based column, `j` the zero-based image row, and
`W` and `H` the width and height. In a Cartesian domain the left and
bottom bounds are the smaller values on their axes. Image row zero
starts at the **top**, so the imaginary coordinate decreases as we
walk down the page.

```text
cell width  = (right − left) / W
cell height = (top − bottom) / H

x = left + (i + ½) × cell width
y = top  − (j + ½) × cell height
```

These are geometric identities. The [floating-point implementation](precision.md)
changes the order of operations to protect small offsets.

Try a 4 × 3 image over [−3, 5] × [−2, 1]. A horizontal step covers
two units, a vertical step just one. Starting half a step inside either
boundary gives the following input points.

| Image row | Column 0 | Column 1 | Column 2 | Column 3 |
| --- | --- | --- | --- | --- |
| 0 | −2 + 0.5i | 0.5i | 2 + 0.5i | 4 + 0.5i |
| 1 | −2 − 0.5i | −0.5i | 2 − 0.5i | 4 − 0.5i |
| 2 | −2 − 1.5i | −1.5i | 2 − 1.5i | 4 − 1.5i |

This rectangle exposes mistakes a square can hide. Using the width to
divide both spans would give a vertical step of 0.75. Using the same
step for both axes would move at least one set of centres.

## Does the image sample the origin?

On an axis **symmetric about zero**, an odd cell count puts a centre at
zero. An even count puts a boundary there. To sample the origin, both
axes must have a centre at zero.

<div class="phase-diagram" role="img" aria-label="A 3 by 3 grid has a central sample. On a 4 by 4 grid the origin lies between the four nearest samples and a small circle misses them all.">
  <img class="phase-light" src="figures/origin-light.svg" alt="">
  <img class="phase-dark" src="figures/origin-dark.svg" alt="">
</div>

In the 3 × 3 example both axes span [−1.5, 1.5]. The centre sample is
exactly zero. Flipping the rows would leave that point fixed, which is
why a test must also inspect the outer points.

In the 4 × 4 example both axes span [−2, 2]. The four closest samples
sit at (±0.5, ±0.5). Each has distance √(0.5² + 0.5²) ≈ 0.7071 from
the origin. The drawn circle has radius 0.5. It passes through all four
central pixels while enclosing none of their centres. This observation
will matter when [locating contours](contours.md).

<details>
<summary>In the shifted 4 × 3 example above, which axis samples zero?</summary>

The second column has real coordinate zero, despite the even column count.
The three rows have imaginary coordinates 0.5, −0.5 and −1.5. Zero lies
on a row boundary. The domain's position matters as much as its resolution.

</details>

## Where the rule lives

[Domain validation](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/sampling/domain.rs)
checks finite, strictly increasing bounds and a finite span. A polar
radius must also be nonnegative. [Grid construction](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/sampling/grid.rs)
rejects zero dimensions. Those checks let the two views share the same
validated geometry. Each view then chooses how to sample it.
