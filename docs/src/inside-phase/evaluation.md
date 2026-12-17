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
uses `Rgb::from_phase` to calculate a colour and `to_rgb8` to turn it
into three bytes. The angle comes from `w.im.atan2(w.re)` and sets
the hue at full HSV saturation and value.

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

## Four colours at the same input

Render one pixel over a square centred on the origin. The input is
`z = 0` in each case. These commands use the CLI's default bounds.

```sh
phase-cli render 'z + 1'    --width 1 -o one.png
phase-cli render 'z'        --width 1 -o zero.png
phase-cli render '1/z'      --width 1 -o inverse.png
phase-cli render 'sin(1/z)' --width 1 -o undefined.png
```

The numerical `eval_points` export lets us inspect the two components
at the origin independently of the portrait. Here are the observed
outputs and the corresponding bytes from both the CLI and Typst.

| Expression | Output (real, imaginary) | Classification | RGB8 |
| --- | --- | --- | --- |
| `z + 1` | `(1, 0)` | `Ordinary` | Red `[255, 0, 0]` |
| `z` | `(0, 0)` | `Zero` | Black `[0, 0, 0]` |
| `1/z` | `(∞, NaN)` | `Infinite` | White `[255, 255, 255]` |
| `sin(1/z)` | `(NaN, NaN)` | `Undefined` | Grey `[128, 128, 128]` |

### Why the order of the checks matters

[`SampleValue::classify`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/rendering/colour.rs)
examines the components of **the output** before computing a hue.

1. Either component is infinite. Return `Infinite` even if the other is NaN.
2. Either component is NaN. Return `Undefined`.
3. Both components equal zero. Return `Zero` for any combination of signs.
4. Otherwise, keep the original complex output in `Ordinary`.

The reciprocal in the table shows why the infinity check comes first.
White records the infinite component. Establishing a mathematical pole
would require more information about the function near the point.

Asking `atan2` for an angle first would also lose information. The pairs
`(+0.0, +0.0)` and `(−0.0, +0.0)` represent the same complex zero but
give angles of 0° and 180°. Checking the components first ensures
that both render black.

### Keep the classification until the renderer knows how to use it

At the same input `z = 0`, the function `f(z) = z` gives zero and
`f(z) = z + 1` gives one. At `z = −1`, the second function gives zero.
The renderer therefore has to classify the evaluated value `w = f(z)`.
Checking the input coordinate would miscolour both examples for `z + 1`.

The private enum separates the numerical decision from the colour.

```rust,ignore
enum SampleValue {
    Ordinary(Complex<f64>),
    Zero,
    Infinite,
    Undefined,
}
```

Only `Ordinary` carries a complex value. The numbers 1 and 2 have the
same red hue, but a modulus contour at 1 passes through only the first.
Keeping the complex value available preserves that distinction.

`SampleValue::colour` matches all four variants explicitly, so Rust will
flag a missing case if a new one is added. Only the ordinary branch
calls `Rgb::from_phase`. The remaining branches select a named colour.

| Classification | Associated constant | Byte in each channel |
| --- | --- | ---: |
| `Zero` | `Rgb::BLACK` | 0 |
| `Infinite` | `Rgb::WHITE` | 255 |
| `Undefined` | `Rgb::GREY` | 128 |

Defining the constants in `impl Rgb` keeps the channel arithmetic in
one place. Each definition calls the private `const fn from_grey8`
at compile time. Its input is a `u8`, so dividing `level as f64` by
`255.0` gives a finite fraction in [0, 1]. Copying that fraction into
red, green and blue guarantees equal channels.

The classification lasts only until the sample has been coloured.
The numerical exports keep returning the original complex values.

The type alone cannot stop code inside the module from constructing
`Ordinary` with a zero. The colour tests exercise the classifier through
`phase_color` with all four signed zeros, both signs of infinity in
either position, and NaNs alone or paired with infinity. A separate
property test generates finite, nonzero complex outputs and verifies
that `Ordinary` preserves both components bit for bit. This includes
values on the axes, where `(−0.0, 1.0)` is still `i`.

The grey fraction is `128 / 255` in each channel. Using 0.5 would
also round to byte 128 for a single sample. Average that channel
with white and the difference becomes visible. The specified grey
gives `(128 + 255) / 2 = 191.5`, which rounds to 192. Half intensity
gives `(127.5 + 255) / 2 = 191.25`, which rounds to 191. A test checks
the fractions before byte conversion to catch this difference.

### A black sample still occupies area

In the proposed enhanced renderer, imagine four colour samples with
equal weights. One evaluates to zero.
The other three are ordinary and end up white after styling. The zero
must bypass styling and contribute black. Each channel of the final
pixel is therefore

```text
round(255 × (0 + 1 + 1 + 1) / 4) = 191
```

Dropping the zero and averaging the remaining samples would give 255.
Painting the zero white would make the same mistake. The zero keeps its
quarter of the pixel even though it cannot be used for
[contour interpolation](contours.md#a-circle-between-four-samples).
A point evaluated only to probe the geometry contributes no colour
weight, whatever its classification.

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
The largest finite pair stays at `[255, 191, 0]`, while `(∞, ∞)` is
white. The test catches an accidental reclassification of either
finite pair.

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

## What should a floating-point colour represent?

Continue with the two samples above. Imagine a function that accepts
three numbers and rounds each one to an RGB8 byte. Which of these rows
would be valid inputs?

| Quantity | Red | Green | Blue |
| --- | ---: | ---: | ---: |
| Colour of `i` | 0.5 | 1 | 0 |
| Colour of `1` | 1 | 0 | 0 |
| Sum of both colours | 1.5 | 1 | 0 |
| Equal-area average | 0.75 | 0.5 | 0 |

The sum is useful arithmetic, but its red channel exceeds one. It
still needs to be divided by the total weight, here two equal units.
The final average rounds to `[191, 128, 0]`. Clipping the sum to one
before dividing would lose part of the red contribution.

### An array or a dedicated type?

An array such as `[f64; 3]` fixes the channel count and works well with
array operations. A type alias such as `type Rgb = [f64; 3]` makes
function signatures easier to read. Rust still accepts the sum anywhere
it accepts the average because both are arrays of the same type.

Phase uses a private struct in
[`colour.rs`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/rendering/colour.rs)
to distinguish a colour from those intermediate totals.

```rust,ignore
#[derive(Clone, Copy, Debug)]
struct Rgb {
    red: f64,
    green: f64,
    blue: f64,
}
```

Here `Rgb` means **three finite channel fractions, each in the
inclusive range [0, 1]**. A function accepting `Rgb` rejects an
unrelated array at compile time. Naming the fields also makes it clear
which channel changes in each hue sector.

The field types alone cannot enforce that range. An `f64` can still
hold 1.5 or NaN. Private fields let the colour module control which
operations can construct an `Rgb`. The constructor `Rgb::new` checks each
channel with a debug assertion. For example, the check on red is
`debug_assert!((0.0..=1.0).contains(&red))`. Both endpoints pass.
NaN fails the comparison, and either infinity lies outside the range.
In a normal release build these checks are disabled. The calculation
itself must produce valid fractions.

For example, an opacity in [0, 1] can mix two valid colours using
`(1 − opacity) × base + opacity × stroke`. Each resulting channel lies
between the inputs in exact arithmetic. Addition has a different
contract. The sum in the table explains why `Rgb` has no general
addition operator. The proposed enhanced renderer will need to keep
running totals and their weights separate until it computes the average.

### Follow `i` through the implementation

The public function connects classification, colour and rounding.

```rust,ignore
pub fn phase_color(value: Complex<f64>) -> [u8; 3] {
    SampleValue::classify(value).colour().to_rgb8()
}
```

For `i`, the classifier returns `Ordinary` and `Rgb::from_phase`
calculates an angle of 90°. Each HSV sector spans 60°, so the point
lies halfway through sector 1, between yellow and green. The code
uses the same calculation for all six sectors.

```rust,ignore
let sector = hue / 60.0;
let position = sector - 2.0 * (sector * 0.5).floor();
let channel = f64::from(1.0 - (position - 1.0).abs());
```

Subtracting whole pairs of sectors leaves a position between zero and
two. The varying channel rises from zero to one in the first sector
of each pair, then falls back to zero in the second. For `i`, the
position is 1.5 and the channel is 0.5. The arithmetic inside
`f64::from` still uses `f32`, preserving the hue precision above.

The integer part of `sector` selects which channel varies. Sector 1
gives `Rgb::new(0.5, 1.0, 0.0)`. There is one extra match case at the
wrap. Adding 360° to a very small negative angle can round to exactly
360° in `f32`. Sector 6 then yields the same red as sector 0.

The test `phase_keeps_fractional_channels_until_rgb8_conversion`
checks these three fractions directly. Rounding red to 128 and then
dividing by 255 would give approximately 0.502. That error would
disappear in a test looking only at the final bytes.

```rust,ignore
fn to_rgb8(self) -> [u8; 3] {
    [self.red, self.green, self.blue].map(|channel| (channel * 255.0).round() as u8)
}
```

The array fixes the order of the three channels. Its `map` scales and
rounds each one, producing `[128, 255, 0]` for `i`. The struct carries
24 bytes of channel data and implements `Copy`, so the method can take
the colour by value. Neither step needs a heap allocation. The
[full and regional renderers](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/rendering/portrait.rs)
still store three bytes per output pixel.

For ordinary portraits the conversion follows the hue calculation
immediately. The proposed enhanced path would shade and average samples
before calling `to_rgb8`. It will also need to decide which samples may
be styled. A sampled zero and a black stroke can both have RGB
`(0, 0, 0)`. Their channels alone cannot tell the renderer which one
must bypass styling. That decision belongs with sample classification.

### Which work could a crate take over?

The ordinary renderer needs a full-saturation hue and one conversion
to bytes. Phase keeps these operations local. A wider range of colour
conversions or mixing operations could justify revisiting a library
behind the same private type.

[Typst 0.15.1](https://github.com/typst/typst/blob/v0.15.1/crates/typst-library/src/visualize/color.rs#L1810-L1820)
uses `palette` for the conversion from HSV to sRGB. Its HSV and RGB
components use `f32`. A candidate for Phase would use that conversion
for finite, nonzero samples, then widen the resulting fractions to
`f64`. A private `struct Rgb(palette::Srgb<f64>)` could keep the same
boundary as the three-field version while reusing the library's
[colour mixing](https://docs.rs/palette/0.7.7/palette/trait.Mix.html).
Keeping the channels in the same encoding matters. Converting to
linear light before mixing changes the arithmetic in the table above.

Two smaller alternatives solve different parts of the problem.
[`rgb::Rgb`](https://docs.rs/rgb/latest/rgb/struct.Rgb.html) supplies
named channels. [`strict_num::NormalizedF64`](https://docs.rs/strict-num/latest/strict_num/struct.NormalizedF64.html)
offers a checked constructor for a single channel in [0, 1]. It can
reject invalid values even inside the colour module. Neither choice
supplies the HSV conversion used by Typst.

### A rounding difference that a colour library can hide

Suppose a stroke with RGB8 colour `[1, 0, 0]` covers half a black pixel
at full opacity. Its red fraction is `1 / 255`. After mixing, the
fraction is `0.5 / 255`, exactly half a byte step above black.

| Conversion | At 0.5 | At 127.5 |
| --- | ---: | ---: |
| Phase's `round()` on nonnegative channels | 1 | 128 |
| [Palette 0.7.7's conversion to bytes](https://docs.rs/palette/0.7.7/src/palette/stimulus.rs.html#161-177) | 0 | 128 |

At a tie, Palette chooses the even neighbour. The 90° hue example
above cannot distinguish the rules because both give 128. The test
`rgb8_conversion_rounds_half_steps_up_in_channel_order` gives
`to_rgb8` the fractions `(0.5 / 255, 0.5, 0.75)` and expects
`[1, 128, 191]`. The first channel distinguishes the rounding rules.
Three distinct results also expose any change in channel order.

If a library becomes useful, compare these colours byte for byte on
native and WASM targets, check the size of the release plugin and
measure the rendering cost. The Typst host and the plugin are separate
builds.
