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

visit_image_rows(&mut identity, grid, rows, |batch| {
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
During the transition the grid tests pass and the seven portrait tests
expose the old endpoint behaviour. For example, the first sample of
the five-pixel row reaches the visitor as −2 + 2i. It should be
−1.6 + 3i. Both coordinates match the numerical grid exactly. That is
a reason to inspect which row function the renderer calls before
changing the arithmetic in `cell_centre`.

The [region tests](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/tests/regions.rs)
answer two different questions. Rendering strips in arbitrary partitions
and reassembling them checks agreement with a full image. A separate
test currently predicts the image by reversing numerical rows. When
the renderer changes conventions, that prediction needs independent
pixel-centre expectations. The numerical endpoint tests remain valid.

The last command checks compilation for the WASM target. It does not
execute a plugin. `approx` is a development dependency on both targets.
The current `proptest` configuration uses host randomness and the
partition test saves failing cases locally, so the generated tests run
natively. The plugin supplies its own randomness function when linked.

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
The compiled binary can change even when its outputs agree.
