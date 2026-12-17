# Two views of one grid

Take a 2 × 3 grid over [−3, 5] × [−4, 2]. Ask for the first column
of row zero. Two answers are useful.

| Operation | Column coordinates | Row coordinates in visit order | First point |
| --- | --- | --- | --- |
| Numerical grid | −3, 5 | −4, −1, 2 | −3 − 4i |
| Pixel view | −1, 3 | 1, −1, −3 | −1 + i |

Both answers come from one validated [`Grid`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/sampling/grid.rs).
The columns and rows are `Axis` values. Each holds the bounds, count and
numerical step. A `Coordinates` enum records whether the axes are
Cartesian or polar. The grid stores enough information to calculate a
point on demand, without allocating a matrix of points.

`Grid::new(domain, (2, 3))` checks that both dimensions are nonzero.
It can describe a grid even when a [full image would be too large](testing.md#render-a-row-when-the-full-image-cannot-fit).
The renderer checks how much storage the requested rows need.

## Make the choice visible in the type

Imagine two methods on `Grid`, one for numerical coordinates and another
for pixel centres. Each returns a closure that maps a column index to a
`Complex<f64>`. Rust gives the closures distinct types, but a generic
evaluator accepting `impl Fn(usize) -> Complex<f64>` can take either.
Swapping the methods could compile and still change every sample.

One option is to wrap each returned closure in a distinct row type. That
protects consumers that explicitly require the corresponding row type.
Here the choice applies to a whole image, so Phase makes it once at the
grid boundary.

```rust,ignore
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct PixelGrid<'grid>(&'grid Grid);
```

- The field is a private reference. A caller holding a `PixelGrid` has
  its pixel methods available. There is no automatic dereference to the
  numerical grid.
- `'grid` ties the view to the lifetime of the borrowed grid. Copying the
  view copies that reference. `repr(transparent)` gives the wrapper the
  layout and calling convention of the reference.
- `pub(crate)` keeps this distinction inside `phase-core`. A function
  taking a `PixelGrid` will reject a plain `&Grid` at compile time.

`Grid::pixels()` constructs the view. Its `width()` and `height()` report
the dimensions of the original image, even for a caller interested in a
single row. This is the distinction a strip renderer needs.

```rust,ignore
let pixels = grid.pixels();
let top = pixels.row(0);
let first = top(0);
```

The first call chooses the convention, the second prepares the row and
the third supplies a column. A generic evaluator still accepts either
kind of closure. The protection takes effect where a caller requires the
view in its signature.

## Reverse the row once

`Grid::row` chooses both coordinates with `Axis::at`. This includes the
numerical endpoints when the count permits. `PixelGrid::row` uses
[`Axis::cell_centre`](precision.md) on both axes.

```rust,ignore
debug_assert!(image_row < self.height());
let grid = self.0;
let ascending_row = self.height() - 1 - image_row;
let vertical = grid.rows.cell_centre(ascending_row);
let to_complex = grid.coordinates.prepare_row(vertical);

move |column| to_complex(grid.columns.cell_centre(column))
```

The debug assertion checks that the row belongs to the full image.
`self.0` retrieves the borrowed grid from the wrapper's single field.
For height three, image rows 0, 1 and 2 map to ascending cells 2, 1
and 0. Imagine requesting only row 2. Using a strip height of one in
that subtraction would give an invalid index. Using the full height
recovers the bottom cell every time.

The `move` closure keeps the prepared conversion and a reference to the
grid. Its lifetime is tied to the original grid, so a row can outlive
the temporary view that created it.

## Render the bottom row on its own

For the 2 × 3 grid above, passing `2..3` to `render_phase_region`
selects just the bottom row. Its two centres are −1 − 3i and 3 − 3i.
The caller supplies six bytes, three per pixel. The last row starts at
byte 12 in the full image (two preceding rows of six bytes each) and
at byte zero in this buffer.

A range of `3..3` is valid with an empty buffer. A range of `3..4`
asks for a row beyond the image. The renderer rejects invalid ranges
and buffer lengths before it writes anything. Evaluation happens in
batches, so if a later batch fails, earlier pixels may already be in
the buffer.

## Turn two coordinates into a complex number

Both views delegate the final conversion to `Coordinates::prepare_row`.
It receives the vertical coordinate **after** the sampling choice.

| System | Horizontal | Vertical | Point |
| --- | --- | --- | --- |
| Cartesian | Real part x | Imaginary part y | x + iy |
| Polar | Radius r | Angle θ in radians | r cos θ + i r sin θ |

A Cartesian row simply pairs each x with its fixed y. For a polar row,
`vertical.sin_cos()` computes the sine and cosine together. The returned
closure saves both values, so every column on the row uses the same
rotation. The two closures have different jobs. One converts a column
**index** into an axis value. The other converts that **value** into a
complex point.

## What is the centre of a polar pixel?

Use radii [1, 2] and angles [0, π/2] at 1 × 2. In image coordinates
the cells are rectangles. In the complex plane they are sectors of an
annulus. Phase takes the midpoint on each **image axis** before applying
the polar transformation. An area centroid of the curved sector would
answer a different question.

<div class="phase-diagram" role="img" aria-label="Two polar cells with common radial midpoint 1.5 map to points on the same arc at 67.5 degrees and 22.5 degrees.">
  <img class="phase-light" src="figures/polar-light.svg" alt="">
  <img class="phase-dark" src="figures/polar-dark.svg" alt="">
</div>

| Image row | Angular interval | Midpoint | Point, rounded |
| --- | --- | --- | --- |
| A, top | 45° to 90° | 3π/8 | 0.574025 + 1.385819i |
| B, bottom | 0° to 45° | π/8 | 1.385819 + 0.574025i |

Both radii are 1.5. Moving to a different column of a wider polar image
would change the radius while preserving the angle. That is why a
phase-colour check alone cannot confirm the radius for the identity
function.

The [renderer](evaluation.md#where-the-pixel-view-fits) passes image
row indices straight to the pixel view. Reversing them first would
put B above A. The same rule applies when a worker renders just one
of the two rows.
