# From a row to RGB

A row in Phase starts as a function. Give it a column number and it
returns an **input** point. The evaluator calls that function, evaluates
the expression and hands the **output** values to a second function.
Keeping those two roles straight makes the Rust closures easier to read.

## Find the entry point

| Caller | Path through the core | Destination |
| --- | --- | --- |
| Typst `eval` | `evaluate_rows` → `Grid::row` | Nested CBOR rows |
| Typst `eval_points` | `evaluate_coordinates` on supplied points | CBOR in input order |
| Typst `phase_rgb` | `render_phase_rgb` → `visit_image_rows` | One packed RGB8 image |
| CLI `render` | `stream_phase_rgb` → `render_phase_region` → `visit_image_rows` | Strips written to a PNG |

The [Typst exports](https://github.com/TimeTravelPenguin/phase/blob/main/crates/wasm/src/lib.rs)
decode their arguments before calling the core. CBOR is a binary format
for structured values. A numerical result preserves each point's real
and imaginary components. An image returns three colour bytes per pixel
that Typst can read directly. The
[native stream](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/execution/native.rs)
uses the regional renderer even when it runs on a single thread.

Both rendering routes pass `grid.pixels()` to
[`visit_image_rows`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/rendering/portrait.rs).
Numerical grid evaluation goes through
[`visit_row`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/execution/mod.rs).
Each path chooses its input points before handing them to the same evaluator.

## Where the pixel view fits

| Path | Who prepares the row? | Who evaluates it? |
| --- | --- | --- |
| Numerical grid | `visit_row` asks `Grid::row` for a column function | `visit_samples` |
| Image or strip | `visit_image_rows` asks `PixelGrid::row` for a column function | `visit_samples` |

Why require a [pixel view](grid-views.md) at the image visitor's boundary?
Accepting a `&Grid` would leave both sampling rules available inside the
loop. Requiring `pixel_grid: PixelGrid<'_>` lets Rust reject a plain grid
at the call site. The view borrows the grid for the duration of the call.
Here is the entire row loop.

```rust,ignore
for row in rows {
    let point_at = pixel_grid.row(row);
    visit_samples(evaluator, pixel_grid.width(), point_at, &mut visit)?;
}
```

`point_at` is a function of a column index. Preparing it once per row
also prepares the shared sine and cosine for a polar row. The evaluator
uses the full width because a strip spans every column. The `?` returns
an evaluation error immediately, leaving later rows unvisited.

### Render the bottom row on its own

Take the [2 × 3 example](grid-views.md) over [−3, 5] × [−4, 2].
Suppose a worker renders only `2..3`. The range contains a single
global image index, 2. Its output buffer starts at byte zero.

1. The visitor gives the index 2 directly to `PixelGrid::row`. The view
   uses the full height to select ascending cell `3 − 1 − 2 = 0`. Its
   imaginary coordinate is −3.
2. The row closure supplies the two real coordinates, −1 and 3. For
   `f(z) = z` the evaluator therefore returns −1 − 3i and 3 − 3i.
3. The regional callback writes `[49, 0, 255]` and `[255, 0, 191]` to
   bytes 0 through 5. A full render puts the same six bytes at offsets
   12 through 17, after two earlier rows of two RGB pixels each.

Reversing the row in the visitor as well would pass index 0 to the
pixel view. That selects the **top** row, with imaginary coordinate 1.
Renumbering a strip from zero would make the same mistake here.

The shared [sample evaluator](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/evaluation/mod.rs)
needs the row width, a function that supplies points and a callback
for the results. Passing `&mut visit` lends it the callback for one
row. When the call returns, the visitor can lend it again for the
next row. This keeps the output position across rows without storing
a matrix of complex points.

Two [checks](testing.md#reproduce-the-checks) protect different properties.
Hand-calculated coordinates catch the wrong sampling rule even if both
renderers use it. Assembling strips out of order checks that each strip
agrees with its location in the full image.

## Work through five samples

Return to `f(z) = z` on [−2, 2] × [2, 4] at 5 × 1. Here are the
points a row closure gives the evaluator under each convention.

```text
column             0         1      2        3         4
numerical      −2+2i     −1+2i     2i     1+2i      2+2i
pixel view   −1.6+3i   −0.8+3i     3i   0.8+3i    1.6+3i
```

The [compiler](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/evaluation/compiler.rs)
builds an evaluator from the expression, its parameters, substitutions
and supplied functions. For `z` the input parameter is `z` itself. The
compiled evaluator has a reusable workspace, which is why the visitor
takes a mutable reference to it.

Phase can evaluate eight independent points together.
[`ComplexBatch`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/evaluation/batch.rs)
stores eight real components and eight imaginary components in separate
arrays. A batch describes a group of values within one evaluator call.
Worker threads divide the image into strips at a different level.

Five columns leave three spare entries in the final batch.
[`visit_samples`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/evaluation/mod.rs)
repeats the last valid point to fill those entries.

```text
input column       0  1  2  3  4  4  4  4
output delivered   ✓  ✓  ✓  ✓  ✓  ·  ·  ·
```

Only the first five results reach the callback. This lets the evaluator
use its usual batch width without generating three extra pixels or
asking the grid for out-of-range columns.

### Why an expression can change the execution path

Consider `if(z, z^2, -1)` on a row containing both zero and nonzero
values. Each sample must be free to select its own branch. Symbolica
chooses a branch per call, so the compiler uses scalar evaluation when
it finds an `if` in the substituted expression or in any supplied
function. The same visitor then receives one result at a time.

## What survives colouring?

For an ordinary finite nonzero output `w`,
[`phase_color`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/rendering/colour.rs)
gets the angle from `w.im.atan2(w.re)`, converts to degrees and uses
full HSV saturation and value. It rounds the resulting channels to
eight bits. The packed output has three bytes per pixel in RGB order.

For 2i and 3i the angle is 90°. This is halfway from yellow at 60° to
green at 120°. Green stays at 255 and blue stays at zero. Red falls
halfway from 255 to zero, giving 127.5, which rounds to 128. Both
inputs therefore produce `[128, 255, 0]`.

On the symmetric 3 × 3 example the numerical points in image order
are exactly 1.5 times the pixel centres. Every nonzero point retains
its argument after that scaling. A comparison of those images can
therefore miss a systematic sampling error.

<details>
<summary>What happens to the same middle samples if the expression is z² + 1?</summary>

The evaluator now hands the callback −3 and −8. They differ in magnitude
and share an argument of 180°. Capturing the output is useful for checking
the function. To recover input coordinates directly, choose the identity
function, as the [sampling tests](testing.md) do.

</details>

## Why do three different results look red?

Render one pixel over a square centred on the origin. The input is
`z = 0` in each case. These commands use the CLI's default bounds.

```sh
phase-cli render 'z + 1' --width 1 -o one.png
phase-cli render 'z'     --width 1 -o zero.png
phase-cli render '1/z'   --width 1 -o inverse.png
```

All three images currently contain the same red pixel, `[255, 0, 0]`.
Only the first has an ordinary phase of zero degrees. The second
returns zero, whose argument is undefined. The third attempts division
by zero. The colours alone cannot tell us which numerical components
the evaluator produced.

The current `phase_color` asks `atan2` for an angle first. This loses
information. For example, the pairs `(+0.0, +0.0)` and `(−0.0, +0.0)`
represent the same complex zero, yet the first gives a hue of 0° and
the second 180°. One renders red and the other cyan. If the angle
itself is NaN, the function returns red directly.

The [colour tests](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/rendering/colour.rs)
pass complex outputs straight to `phase_color`. This isolates the
conversion from the grid, expression evaluator and PNG encoder.
`phase_color_records_current_exceptional_colours` checks the two
signed zeros above, `(NaN, 1)` and `(∞, ∞)`. Keeping those four
expectations in their own test lets the exceptional colours change
while the finite rounding and magnitude tests stay fixed.

### Proposed rules for exceptional outputs

The [portrait design](https://github.com/TimeTravelPenguin/phase/blob/main/openspec/changes/add-enhanced-portraits/design.md)
examines the real and imaginary components of **the output** before
computing a hue. The first matching row determines the colour.

| Condition, in order | Example pair (real, imaginary) | Planned RGB8 |
| --- | --- | --- |
| Either component is infinite | `(∞, NaN)` | White `[255, 255, 255]` |
| Either component is NaN | `(NaN, 1)` | Grey `[128, 128, 128]` |
| Both components equal zero, with any signs | `(−0.0, +0.0)` | Black `[0, 0, 0]` |
| Finite and nonzero | `(1, 0)` | Ordinary hue, here red `[255, 0, 0]` |

A Typst evaluation of `1/z` at zero produced `(∞, NaN)`. Both of the
first two conditions apply, so their order matters. White records
the infinite component. Establishing a mathematical pole would require
more information about the function near the point.

### Preserve finite hues at both ends of the range

Take `w = t + ti` for any positive finite `t`. Both components are
equal, so the angle is 45°. Green is three quarters of the way from
zero to 255. Rounding 191.25 gives `[255, 191, 0]`.

`phase_color_preserves_hue_at_finite_extremes` checks this prediction
for two choices of `t`.

| Component | Meaning | Result of computing `t² + t²` in `f64` |
| --- | --- | --- |
| `f64::from_bits(1)` | Smallest positive subnormal | Zero |
| `f64::MAX` | Largest finite value | Infinity |

`from_bits(1)` sets only the lowest bit of the floating-point
representation. This gives a smaller value than `f64::MIN_POSITIVE`,
which is the smallest positive **normal** value. A tolerance around
zero would erase the hue of such a small output.

Both pairs have finite, nonzero components. Checking the components
directly avoids the underflow and overflow in the last column.
The current angle calculation also gives `[255, 191, 0]` for `(∞, ∞)`.
Once infinite outputs become white, this test will catch an accidental
reclassification of the largest finite pair.

### Why the precision of the angle matters

The current implementation computes the angle in `f64`, converts it
to degrees and casts the degrees to `f32` for the HSV calculation.
The varying channel is then widened to `f64`, scaled by 255 and rounded.
Changing that sequence can move a channel across a rounding boundary.

Consider a point just to the left of the positive imaginary axis.
The following pixel is centred at `−0.00000001 + i`.

```sh
phase-cli render z --width 1 --real -0.00000002 0 --imag 0 2 -o rounding.png
```

Red decreases from 255 to zero between 60° and 120°. Its value before
rounding is `255 × (120 − hue) / 60`.

| Calculation | Hue in degrees | Red before rounding | RGB8 |
| --- | ---: | ---: | --- |
| Current `f32` hue | 90 | 127.5 | `[128, 255, 0]` |
| Keeping `f64` throughout | ≈ 90.000000573 | ≈ 127.499997565 | `[127, 255, 0]` |

The CLI produces the first row. The unit test
`phase_color_matches_typst_at_rounding_boundaries` checks that same
red byte alongside a second rounding case. The point
`1.1551157831390042 − 0.3286584907477327i` lies below the
positive real axis. Adding 360° to its negative angle gives a hue of
about 344.118°. The blue channel reaches approximately 67.49982, so
it rounds down to 67. Together the two cases check a channel just
below a half and one exactly on a half.

To check either prediction independently in Typst, use
`calc.atan2(real, imag)` and convert `color.hsv(angle, 100%, 100%)`
with `rgb`. Typst takes the real coordinate first here. Rust writes the
same calculation as `imag.atan2(real)`. Multiply each RGB ratio by 255
before rounding.

### Why defer rounding to a whole pixel?

The ordinary renderer uses one sample per pixel. The proposed enhanced
renderer can combine several samples. Suppose `i` and `1` each cover
half a pixel. Their red channels are 0.5 and 1 on a scale from 0 to 1.

| Order of operations | Red calculation | Final byte |
| --- | --- | ---: |
| Average the channels, then round | `(0.5 + 1) / 2 × 255 = 191.25` | 191 |
| Round each sample, then average and round | `(128 + 255) / 2 = 191.5` | 192 |

These are two separate precision decisions. Keeping the existing hue
calculation preserves ordinary colours. Retaining the resulting RGB
fractions until the pixel is complete avoids a second rounding error.
