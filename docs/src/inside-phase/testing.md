# Testing the sampling rules

Suppose that the top-left corner of a portrait looks wrong. Where did
the error first appear? A useful test suite lets us stop at the axis,
the complex input point, the evaluated value or the final bytes.

## Predict a result before calling the implementation

Work out a few points on paper. In a test for the renderer, calculating
the expected result with `Grid::row` would import the numerical sampling
rule into the answer. A bug shared by both sides of the assertion could
then pass the test.

[`image_coordinates`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/rendering/portrait.rs)
uses `build_evaluator` to compile `f(z) = z`. The first `parse!("z")`
supplies the expression, the second names its sole parameter. The two
empty slices indicate no substitutions and no supplied functions.
The helper visits a requested range of rows and keeps the real and
imaginary parts of each result.

```rust,ignore
let mut identity = build_evaluator(parse!("z"), &[parse!("z")], &[], &[]).unwrap();
let mut samples = Vec::new();

visit_image_rows(&mut identity, grid.pixels(), rows, |batch| {
    samples.extend(batch.iter().map(|sample| (sample.re, sample.im)));
})
.unwrap();

samples
```

The closure borrows `samples` mutably and appends the valid values in
visit order. Each result equals the corresponding input because the
function is the identity. Changing the expression would change what this
helper measures.

The expected points stay in the test beside the bounds and resolution.
An array of rows makes orientation visible. `expected.as_flattened()`
borrows the array as a single slice in row order, matching the visitor's
output without allocating a second set of expected values.

## Seven ways to expose a wrong answer

| Case | What the check distinguishes |
| --- | --- |
| 5 × 1 over [−2, 2] × [2, 4] | Endpoints versus five centres, and a singleton midpoint of 3. |
| Symmetric 3 × 3 | A correct origin can hide a reflected row or column. Check all nine positions. |
| Symmetric 4 × 4 | Both conventions skip zero. The nearest coordinates have magnitude 0.5 on each pixel axis and ⅔ on each numerical axis. |
| Shifted 4 × 3 | A horizontal step of two and vertical step of one reveal swapped dimensions. |
| 1 × 1 away from the origin | The sample is 4 − 3i. A hard-coded zero or the lower bounds would fail. |
| Polar 1 × 2 | Both radii are 1.5, with 67.5° above 22.5°. Checking hue alone misses the radius. |
| Last row at `usize::MAX` height | A single-row request preserves the half-cell offset without allocating the full image. |

For the polar example, recover the radius with `real.hypot(imag)` and
the angle with `imag.atan2(real)`. This checks the specified polar
coordinates independently of the forward sine and cosine calculation.
Both expected angles lie in the first quadrant. For angles that cross a
full turn, comparing raw angles would need extra care because 0° and
360° describe the same direction.

## Test the grid separately

The portrait tests cross several layers. To isolate the grid, call
`grid.pixels().row(image_row)` and give the returned closure a column.
The test can inspect a complex point without compiling an expression.

The [polar grid test](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/sampling/grid.rs)
uses two columns and two rows over radii [1, 5] and angles [0, π].
The radial centres are 2 and 4. In the top row the angle is 135°, so
the cosine is −√2/2 and the sine is √2/2. Moving down to 45° changes
only the cosine's sign.

| Row | Radius 2 | Radius 4 |
| --- | --- | --- |
| Top | −√2 + √2i | −2√2 + 2√2i |
| Bottom | √2 + √2i | 2√2 + 2√2i |

Moving right doubles both components. Moving down reflects the point
across the imaginary axis. Those two predictions catch different errors
in the [shared row conversion](grid-views.md#turn-two-coordinates-into-a-complex-number).

## Match the comparison to the question

Use exact equality for exactly representable coordinates and RGB8 bytes.
A small absolute tolerance is useful for the chosen polar example because
of the trigonometric round trip. The `approx` assertions in the grid tests
make that tolerance visible.

A single global tolerance would be dangerous. On a 64-bit machine the
last-row example expects about 5.42 × 10⁻²⁰, much smaller than
`f64::EPSILON` ≈ 2.22 × 10⁻¹⁶. An absolute tolerance of one epsilon
would accept zero. For that example, compare directly with
`1.0 / height as f64`. For a radius that varies across many powers of two, the
[numerical property test](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/evaluation/tests.rs)
uses a relative tolerance with zero absolute floor.

A property test checks a relationship across generated inputs. For
a symmetric axis of `N` cells, the mirror of index `i` is `N − 1 − i`.
Their centre coordinates must be exact negatives. When an index is its
own mirror, the only finite solution is zero. Generating both odd and
even counts exercises all three branches of `cell_centre`.

## Reproduce the checks

Run these commands from the repository root.

```sh
cargo test --locked -p phase-core --lib sampling::grid::tests
cargo test --locked -p phase-core --lib rendering::portrait::tests
cargo test --locked -p phase-core --test regions
cargo check --locked -p phase-core --tests --target wasm32-unknown-unknown
```

The first command checks [the two grid views](grid-views.md) directly.
The second exercises the active renderer through the identity helper.
For the five-pixel row, the first sample must reach the visitor as
−1.6 + 3i. Getting −2 + 2i instead would match the numerical grid
exactly. If the grid tests pass, inspect which row function the
renderer calls before changing the arithmetic in `cell_centre`.

The [region tests](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/tests/regions.rs)
answer two different questions. Rendering strips in arbitrary partitions
and reassembling them checks agreement with a full image. Checking the
coordinates themselves requires an independent prediction. Reversing
numerical rows gives the right orientation with the wrong sample positions.

The last command checks compilation for the WASM target. It does not
execute a plugin. `approx` is a development dependency on both targets.
The current `proptest` configuration uses host randomness and the
partition test saves failing cases locally, so the generated tests run
natively. The plugin supplies its own randomness function when linked.

## Read a failing image comparison

Start with the first pixel that differs. For the identity function,
its hue tells us the angle of the input point. Work out which point
each sampling rule would put there before changing any expected bytes.

The CLI example below starts with a PNG. The
[Typst example](#check-the-raw-bytes-returned-to-typst) starts with a
byte buffer. Once the PNG has been decoded, both examples have the
same layout. Each pixel contributes three consecutive bytes, red first,
then green, then blue. Rows run from top to bottom.

## Predict a polar PNG from the command line

The [CLI test](https://github.com/TimeTravelPenguin/phase/blob/main/crates/cli/tests/render.rs)
launches the executable in a temporary directory. The equivalent command
with an unused output path is

```sh
phase-cli render w -p w --width 3 --radius 1 2 \
  --angle -1.5707963267948966 1.5707963267948966 -o plot.png
```

The first `w` is the expression. The second names its parameter, so the
function is `f(w) = w`. Omitting `--height` exercises the
[CLI default](https://github.com/TimeTravelPenguin/phase/blob/main/crates/cli/src/render.rs)
that uses the width for both dimensions.

Why write out the decimals? The CLI parses the bounds as `f64` values
separately from the expression. Named constants such as `pi` and `e`
are planned for numerical arguments. Writing `pi/2` would also require
arithmetic in those arguments.

### Work from the edges to the hues

The angle arguments are in radians and span −π/2 to π/2. Three rows
divide this half-turn into 60° intervals. Row zero starts at the upper
edge, 90°. Moving half a row down places the first centre at 60°.
Each subsequent centre is another 60° lower.

| Row | Edges, top to bottom | Centre | Hue | RGB8 per pixel |
| --- | --- | --- | --- | --- |
| Top | 90° to 30° | 60° | 60° | Yellow `[255, 255, 0]` |
| Middle | 30° to −30° | 0° | 0° | Red `[255, 0, 0]` |
| Bottom | −30° to −90° | −60° | 300° | Magenta `[255, 0, 255]` |

Adding one turn to −60° gives 300°. These three hues fall on boundaries
between [HSV sectors](evaluation.md#what-survives-colouring), so every
channel is either zero or 255. Endpoint sampling would instead put the
outer rows at ±90°. The middle row alone cannot distinguish the rules.

The radial interval [1, 2] has width ⅓ per column. Its centres are
7/6, 3/2 and 11/6. At a fixed angle, multiplying by any positive radius
leaves the argument unchanged. All three pixels in a row therefore have
the same colour. This example checks angular sampling and orientation.
The [polar coordinate tests](#test-the-grid-separately) check the radii
directly.

### Compare all 27 decoded bytes

The test builds the command with `render_command`, keeping each flag
beside its values, as in `.args(["--radius", "1", "2"])`. After checking
that the process succeeded, `decode` checks the PNG dimensions, RGB
colour type and eight-bit channel depth. It returns the decoded bytes
in image order.

The expected image has the same shape as the table above. Each inner
array holds the red, green and blue channels of one pixel. The `; 3`
repeats that pixel across the row.

```rust,ignore
let bytes = decode(&directory, 3, 3);

let expected = [
    [[255, 255, 0]; 3], // +60°
    [[255, 0, 0]; 3],   //   0°
    [[255, 0, 255]; 3], // −60°
];

let pixels = expected.as_flattened();
assert_eq!(bytes, pixels.as_flattened());
```

The first `as_flattened()` borrows the nine pixels in row order as
`&[[u8; 3]]`. The second borrows their 27 channels as `&[u8]`, the
same sequence the decoder stores in a `Vec<u8>`. Both slices refer to
the original array. No extra buffer or row offsets are needed.
Equality checks the length and every channel, so even a single missing
or extra byte fails the test.

## Check the raw bytes returned to Typst

Why would the third byte of a portrait change from 64 to 98 while the
first two stay at 0 and 255? The
[Cartesian portrait test](https://github.com/TimeTravelPenguin/phase/blob/main/crates/wasm/src/tests.rs)
lets us trace that byte back to the top-left sample.

### Four encoded inputs, one image

The three portrait tests share a private helper, `render_identity`. It calls
[`phase_rgb`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/wasm/src/lib.rs)
with four separate CBOR byte slices. CBOR is the binary format used to
pass structured values between Typst and the plugin.

| Argument | Decoded value for the Cartesian example |
| --- | --- |
| Expression | `"z"` |
| Parameter name | `"z"` |
| Domain | `{"real": [-1, 1], "imag": [-1, 1]}` |
| Resolution | `[3, 2]`, width first |

Each caller builds a domain map with `json!` and lends the resulting
`serde_json::Value` to the helper. The error test can reuse the same
map for both resolutions. The helper uses
[`codec::encode`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/wasm/src/codec.rs)
to serialise each input to CBOR.

```rust,ignore
fn render_identity(domain: &Value, size: (usize, usize)) -> Result<Vec<u8>, Error> {
    let z = codec::encode("z")?;
    let domain = codec::encode(domain)?;
    let resolution = codec::encode(&size)?;

    phase_rgb(&z, &z, &domain, &resolution)
}
```

The expression and parameter have different roles but identical spelling,
so the helper encodes `"z"` once and lends its bytes to both arguments.
Each `?` returns early if encoding fails. Otherwise the helper passes
the binding's result straight back to the caller.

On success, `phase_rgb` returns a `Vec<u8>` containing raw RGB8 channels.
The first pixel starts at byte zero. Decoding the result as CBOR would
make sense for the numerical `eval` export, which returns structured
complex values. Typst can pass the portrait bytes straight to its image
decoder.

### Locate the changed channel in a 3 × 2 image

Both axes span two units. Each column is ⅔ wide and each row is one
unit high. From the top-left corner −1 + i, move ⅓ right and ½ down
to reach the first centre, −⅔ + ½i. The table gives the predicted RGB8
triples in the order that Typst reads them.

| Imaginary part ↓ / real part → | −⅔ | 0 | ⅔ |
| --- | --- | --- | --- |
| ½ | `[0, 255, 98]` | `[128, 255, 0]` | `[255, 157, 0]` |
| −½ | `[0, 98, 255]` | `[128, 0, 255]` | `[255, 0, 157]` |

The first centre lies above the negative real axis. Its angle from
that axis is `atan((½) / (⅔)) = atan(¾) ≈ 36.87°`. Measured from the
positive real axis, its hue is therefore `180° − 36.87° ≈ 143.13°`.

Between green at 120° and cyan at 180°, only blue increases. It covers
the full range from 0 to 255 over 60°. This explains the first difference.

| Sample | Hue | Blue before rounding | Blue byte |
| --- | ---: | ---: | ---: |
| Corner −1 + i | 135° | 255 × 15 / 60 = 63.75 | 64 |
| Centre −⅔ + ½i | ≈ 143.13° | 255 × 23.13 / 60 ≈ 98.30 | 98 |

At the top right, the hue is 36.87°, so green rounds to 157.
The middle column lies on the imaginary axis. Its two hues remain
90° and 270° under either sampling rule. Reflecting the top row across
the real axis negates each angle, swapping green and blue in these
triples. That gives the bottom row and completes the 18-byte prediction.

### Divide a quarter turn into two rows

The polar case has one column over radii [1, 2], so its radius is 1.5.
Its angle bounds are zero and π/2 radians. Splitting 90° into two rows
gives a 45° step. Start half a step below the upper bound.

| Row | Angle | Varying channel before rounding | RGB8 |
| --- | ---: | --- | --- |
| Top | 67.5° | Red = 255 × (120 − 67.5) / 60 = 223.125 | `[223, 255, 0]` |
| Bottom | 22.5° | Green = 255 × 22.5 / 60 = 95.625 | `[255, 96, 0]` |

These six bytes distinguish the two centres from the endpoints at
90° and 0°. As in the CLI example, the hue alone cannot verify the
radius.

### Keep failures independent

Separate Cartesian and polar tests let the test runner report both
mismatches in one run. Each test supplies its own expected RGB triples
from the geometry above. Calling the renderer's colour function to
calculate the expectation would hide a mistake shared by both sides.

The Cartesian array groups pixels into rows, just like the
[CLI example](#compare-all-27-decoded-bytes). Two calls to
`as_flattened()` expose the 18 channels. The polar image has one
pixel per row, so the test stores two RGB triples. One call exposes
all six channels. Both comparisons check the complete byte sequence.

A third test, `portrait_rejects_invalid_resolutions`, keeps the
`Result` intact so it can match the exact error returned for each size.
The two invalid sizes exercise different checks in the
[renderer](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/rendering/portrait.rs).

| Resolution | Expected error | Reason |
| --- | --- | --- |
| `(0, 1)` | `InvalidResolution` | The grid needs at least one column. |
| `(usize::MAX, 2)` | `ImageTooLarge` | Multiplying width by height overflows before allocation. |

Both errors must arrive as `Error::Evaluation`. A CBOR failure would
produce `Error::Codec` and fail the assertion even though the call also
returned an error.

The stage that detects the problem determines the error. For example,
reversed bounds fail while decoding the domain (`Error::Codec`). A
width of zero decodes as an integer and fails when the core constructs
the grid (`Error::Evaluation`). A string such as `"z + ("` decodes
successfully but fails during parsing (`Error::Expression`).

Running the Rust tests on the host exercises the binding as a Rust
function. Compiling a Typst document against the built WASM plugin also
exercises Typst's CBOR encoder and the exported function across the
plugin boundary. The same two tables predict the bytes for both checks.

### Which results change with pixel sampling?

When a refactor preserves all outputs, the existing
[`benchmarks/compare.typ`](https://github.com/TimeTravelPenguin/phase/blob/main/benchmarks/compare.typ)
checks that two builds return identical bytes for `eval`, `eval_points`
and `phase_rgb`. Giving the three fixed colours names is one such
refactor. Moving portrait samples to pixel centres changes the expected
image, so that comparison would reject a correct migration.

Consider the 3 × 2 Cartesian example above. Both plugins receive the
same CBOR arguments for `f(z) = z` on [−1, 1]². The first value depends
on which export we call.

| First result | Before migration | After migration |
| --- | --- | --- |
| `eval` starts at the lower left | −1 − i | −1 − i |
| `phase_rgb` starts at the upper left | −1 + i → `[0, 255, 64]` | −⅔ + ½i → `[0, 255, 98]` |

If a document mixes saved PNGs with portraits rendered by the plugin,
regenerate the older PNGs with the matching CLI build. Images can also
change where the function returns [zero, infinity or NaN](evaluation.md#four-colours-at-the-same-input).

For `eval`, the three columns include both ends of the real axis, so
their spacing is `(1 − (−1)) / (3 − 1) = 1`. The two rows lie at the
imaginary bounds. The identity function returns the input points in
this order.

| Numerical row | Left | Middle | Right |
| --- | --- | --- | --- |
| First | −1 − i | −i | 1 − i |
| Second | −1 + i | i | 1 + i |

In a one-off comparison, both builds encoded these six values in the
same 81 bytes of CBOR. The first blue channel of the image changed
from 64 to 98. The numerical result stayed the same because only the
portrait renderer switched to pixel centres.

The [Rust binding tests](https://github.com/TimeTravelPenguin/phase/blob/main/crates/wasm/src/tests.rs)
check the numerical grid, its CBOR encoding and explicit point results.
The Typst portrait tests check the current plugin against the colours
derived above. Anyone who builds Phase can run them without finding an
older plugin.

### Run the assertions in Typst

Both portrait tests use Tytanic's
[compile-only mode](https://typst-community.github.io/tytanic/reference/tests/unit.html).
From the repository root, run the whole suite with `just test-typst`
or choose a test by name.

```sh
just test-typst portrait/cartesian
just test-typst portrait/polar
```

The [recipe](https://github.com/TimeTravelPenguin/phase/blob/main/justfile)
runs `cargo build-wasm --locked` first. If the build fails, the recipe
stops before Tytanic can test an older copy of the plugin. On success,
it runs `tt --root . run` with any arguments you supplied. Tytanic takes
the test name from the directory between `tests/` and `test.typ`.
Setting the repository as Typst's root lets the test load
`/target/wasm32-unknown-unknown/release/phase.wasm`.

The [Cartesian test](https://github.com/TimeTravelPenguin/phase/blob/main/tests/portrait/cartesian/test.typ)
passes the square's bounds and a resolution of three columns by two rows.

```typ
#let domain = (real: (-1, 1), imag: (-1, 1))
#let args = ("z", "z", domain, (3, 2)).map(cbor.encode)
#let actual = phase.phase_rgb(..args)
```

The first `"z"` is the expression and the second names its parameter.
Mapping `cbor.encode` over the tuple encodes each of the four inputs
separately. The spread operator `..` passes them as four arguments to
the plugin. Encoding the entire tuple in one call would produce a
single argument.

The result is already a sequence of RGB8 bytes. The test writes the
[six predicted colours](#locate-the-changed-channel-in-a-3--2-image)
as two rows of triples, then checks the whole sequence in one assertion.

```typ
#assert.eq(array(actual), expected.flatten())
```

`flatten()` visits the top row first and keeps the channels in RGB order.
Converting the returned bytes to an array makes a failure readable.
With the endpoint plugin the first three numbers are `0, 255, 64` and
the test expects `0, 255, 98`. Comparing two byte buffers directly would
display `bytes(18)` on both sides. The assertion also catches a missing
channel, an extra pixel or a reversed row before any image scaling.

The [polar test](https://github.com/TimeTravelPenguin/phase/blob/main/tests/portrait/polar/test.typ)
changes the domain and resolution. The angle bounds are in radians,
so `calc.pi / 2` gives the upper edge of the quarter turn.

```typ
#let domain = (radius: (1, 2), angle: (0, calc.pi / 2))
#let args = ("z", "z", domain, (1, 2)).map(cbor.encode)
```

Each row contains one pixel. The same assertion checks the two
[predicted triples](#divide-a-quarter-turn-into-two-rows) in image order.
The first triple alone helps identify two different mistakes.

| First sample | Angle | First RGB triple |
| --- | ---: | --- |
| Top centre | 67.5° | `[223, 255, 0]` |
| Upper endpoint | 90° | `[128, 255, 0]` |
| Bottom centre if rows are reversed | 22.5° | `[255, 96, 0]` |

At any of these angles, changing the radius from 1.5 to 1 would leave
the hue unchanged. The [Rust coordinate test](#seven-ways-to-expose-a-wrong-answer)
checks the radius before colour conversion discards it.

### Why call the plugin directly?

The Cartesian and polar tests each load the plugin, encode four
arguments and call `phase_rgb`. Those few repeated lines show exactly
what a Typst caller sends to the WASM export.

Suppose the polar figure shows orange at the top where we expect
yellow-green. If `phase_rgb` returns `[255, 96, 0]` first for the inputs
above, the plugin has already put the bottom colour first. If all six
bytes are correct, a separate package test can check which bounds the
package sends and how it places the image against the axes.

### What can we test before packaging?

The proposed local `portrait` helper would choose between `phase_rgb`
for ordinary portraits and `phase_rgb_with` for configurable ones. Its
contour constructors would translate an author's Typst values into the
settings the plugin expects. We can test that translation independently
of the figure layout.

For example, suppose an author requests 12 phase contours spaced 30°
apart, starting at 0°, with bounds `(0deg, 450deg)`. The helper must
send the full interval from 0 to 5π/2 radians. Reducing 450° to 90°
preserves the final direction but loses a whole turn. The shorter
interval selects just four directions, 0°, 30°, 60° and 90°. The full
interval selects all 12 once.

These helpers are prototypes. Trying the calls early can reveal which
distinctions the renderer needs to preserve, such as the span of an
angle interval. When designing the library, review the whole interface
again, including the defaults, units, error messages and implementation.
The examples and tests can guide that review even if the helpers change
or are replaced.

### What can a rendered PNG tell us?

Once the Typst library can place the portrait in a figure, a rendering
test can compare the finished page with a reviewed PNG reference.
For example, check that a highlighted unit circle for `f(z) = z`
crosses the real axis at the ticks labelled −1 and 1. A change in the
position of the axes could move those ticks while leaving every byte
from `phase_rgb` unchanged.

The reverse is possible too. In an ordinary portrait, `i` and `2i`
have different magnitudes but the same hue. A PNG comparison could
miss that numerical change. Checking `eval` and `eval_points` directly
keeps the complex values available for comparison.

## Render a row when the full image cannot fit

The [tall-image test](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/tests/regions.rs)
sets the width to one and the height `H` to `usize::MAX`. The grid can
describe this image using just the axis bounds and counts. Its pixel
count fits in a `usize`. Its RGB8 byte count, `3 × H`, overflows.

The [regional renderer](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/rendering/portrait.rs)
uses the full height to **locate** a row and the length of the requested
range to **size** its output. Rust ranges exclude their upper bound,
so the last valid row is `H − 1` and the range can end at `H` itself.

| Request | Number of rows | Required output bytes |
| --- | ---: | ---: |
| First row, `0..1` | 1 | 3 |
| Last row, `H − 1..H` | 1 | 3 |
| Full image, `0..H` | H | 3 × H |

Both single-row requests must succeed with a three-byte output buffer.
This catches a renderer that insists the whole image fit before drawing
any part of it. The test does not measure peak memory or prove a bound
on all temporary allocations.

### Derive the two colours

The single column covers [0, 1], giving real coordinate 0.5. The imaginary
span [−1, 1] has cell height `2/H`, so each outer centre sits `1/H` inside
its edge. For `f(z) = z` the two points are complex conjugates.

| Row | Imaginary coordinate | Hue | RGB8 |
| --- | --- | --- | --- |
| First | 1 − 1/H | ≈ 63.435° | `[240, 255, 0]` |
| Last | −1 + 1/H | ≈ 296.565° | `[240, 0, 255]` |

On a 64-bit target the imaginary coordinates round to ±1 in `f64`.
On a 32-bit target the small offsets survive. Both give the same rounded
colours. For the top point, the angle is approximately `atan2(1, 0.5)`.
Between yellow at 60° and green at 120°, red falls linearly from 255 to
zero. Its value here is `255 × (120 − 63.435) / 60 ≈ 240.4`.

This also explains the [separate precision test](precision.md). Placing
the lower bound at zero makes the tiny bottom offset directly observable.
An eight-bit colour comparison cannot resolve that distance.

### Check both requests before comparing colours

The test gives each call the same three-byte output buffer. After the
first call, `let top = row;` copies the bytes because `[u8; 3]` implements
`Copy`. The test can then change `row` without changing `top`.

| Operation | Reusable buffer | Saved top row |
| --- | --- | --- |
| Initialise with `[42; 3]` | `[42, 42, 42]` | — |
| Render `0..1` and copy the result | `[240, 255, 0]` | `[240, 255, 0]` |
| Call `row.fill(42)` | `[42, 42, 42]` | `[240, 255, 0]` |
| Render `H − 1..H` | `[240, 0, 255]` | `[240, 255, 0]` |

The value 42 is a **sentinel**. It differs from every expected channel.
Imagine the second call skips the red channel. Without the reset, the
first row's red value of 240 would still be correct for the second row.
With the reset, the result would be `[42, 0, 255]`, exposing the missed
write.

Each call checks for a rendering error immediately with `.unwrap()`.
The two exact colour assertions come after both calls. This ordering
ensures a wrong top colour cannot prevent the test from requesting
the last row.

## Predict a strip independently

The [fixed strip test](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/tests/regions.rs)
compares a full render with an independent prediction. It then renders
strips in reverse order and compares the assembled image with the same
prediction. A failure at the first assertion occurs **before any strip
is rendered**. A failure at the second means the full image already
matched the reference.

Consider a single pixel over [−1, 1] × [−2, 2] with `f(z) = z`. Calling
`evaluate_expression` and reversing the numerical rows would leave the
single sample at −1 − 2i, giving `[15, 0, 255]`. The pixel centre is 0.
The [sample classifier](evaluation.md#why-the-order-of-the-checks-matters)
maps every signed representation of zero to black, `[0, 0, 0]`. The
disagreement starts at the choice of input point.

### Calculate the reference points

The [partition property](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/tests/regions.rs)
already checks that strips agree with a full render. Both paths call
`visit_image_rows`, so an error there could make both images wrong in
exactly the same way. An independent prediction gives the fixed test a
second way to detect that error.

The test helper `reference_pixel_centres` borrows a `&GridDomain` and
reads its bounds. It returns a flat `Vec<(f64, f64)>` of real and
imaginary pairs in display order. The local `centre` function starts
at the first edge and moves half a cell beyond the requested index.

```rust,ignore
let centre = |first: f64, last: f64, index: usize, count: usize| {
    let fraction = (index as f64 + 0.5) / count as f64;
    first + (last - first) * fraction
};
```

| Axis | First edge | Last edge |
| --- | --- | --- |
| Column | Minimum real coordinate or radius | Maximum real coordinate or radius |
| Image row | Maximum imaginary coordinate or angle | Minimum imaginary coordinate or angle |

The outer loop calls `centre(top, bottom, row, height)`. The negative
span makes each successive row descend. The inner loop calls
`centre(left, right, column, width)` to move right. For polar images,
the two values are radius and angle. The helper converts them to
`(r cos θ, r sin θ)` before appending the point.

The largest fixed case has 19 × 11 = 209 points. Measuring every centre
from one edge and storing the whole image is practical here. The
[very tall image](precision.md) shows why the renderer needs another
approach for extreme sizes.

### Compare the bytes

The test collects the points once per image size and domain. It borrows
the same list for `z`, `1/z` and `if(z, z^2, -1)`. The two domains,
five resolutions and three expressions give 30 cases.

```rust,ignore
let expected: Vec<_> = evaluate_coordinates(&mut evaluator, &points)
    .unwrap()
    .into_iter()
    .flat_map(phase_color)
    .collect();
```

[`evaluate_coordinates`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/evaluation/mod.rs)
preserves point order. Each call to `phase_color` yields three bytes.
`flat_map` places those bytes consecutively, so `collect` builds a
`Vec<u8>` that both assertions compare exactly. There is no row reversal
in the prediction.

The reference bypasses `Grid::row`, `PixelGrid::row` and both render
functions. It shares expression evaluation and colour conversion.
Separate tests check those operations. The
[identity tests](#predict-a-result-before-calling-the-implementation)
still matter because a change in radius can leave the colour unchanged.

### Start with the last row

Take the 9 × 7 Cartesian case over the same bounds. Three rows per strip
leave a short strip at the bottom. The test uses `chunks_mut` to borrow
each strip's destination in the output buffer. Calling `enumerate()`
before `rev()` keeps the original strip indices 2, 1 and 0 as the test
walks backwards. Each strip starts at three times its original index.

| Call order | Global rows | Byte range in the assembled image |
| --- | --- | --- |
| First | `6..7` | `162..189` |
| Second | `3..6` | `81..162` |
| Third | `0..3` | `0..81` |

Each row takes 9 × 3 = 27 bytes. In the first call, column 4 is halfway
across the image. Row 6 is centred 6½ cell heights below the top edge.
The sample is `0 − (12/7)i` because `2 − 4 × (6.5 / 7) = −12/7`. For the identity
function its colour is `[128, 0, 255]`. Look for it at byte offset 12 in
the strip and 174 in the assembled image. If the worker starts sampling
at global row zero, the point lands above the origin and turns
`[128, 255, 0]`.

## Proving a refactor preserves results

When extracting a shared conversion, take a baseline first. Compare
both real and imaginary components as bytes across Cartesian and polar
domains, singleton dimensions, short final batches and branching
expressions. A rendered image alone can hide a change in magnitude.

[`benchmarks/compare.typ`](https://github.com/TimeTravelPenguin/phase/blob/main/benchmarks/compare.typ)
compares the raw outputs of `eval`, `eval_points` and `phase_rgb` with
a saved plugin. This is useful when behaviour should stay the same.
During an intentional change in pixel locations, keep the numerical byte
checks and compare image bytes to independently derived new expectations.

A WASM file can contain source locations. Adding a documentation comment
above an export can move its `wasm_func` attribute to a different line
and change the file's hash. Comparing the returned bytes checks what
Typst actually receives.
