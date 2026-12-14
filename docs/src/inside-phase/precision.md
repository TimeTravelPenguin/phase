# Calculating a cell centre

The last row of an exceptionally tall image makes a good test of
arithmetic. Nobody needs to allocate that image. A request for the final
pixel of a one-column strip should take the same amount of storage whether
the image has ten rows or billions.

Take imaginary bounds [0, 2] and height `H`. The bottom cell spans
[0, 2/H]. Its centre is exactly **1/H** in real arithmetic. On a 64-bit
machine, setting `H = usize::MAX` gives about 5.421 × 10⁻²⁰.

## Where a half-pixel disappears

Counting down from the top, the last image row has index `H − 1`.
The geometry gives

```text
y = 2 − 2 × ((H − 1 + ½) / H).
```

An `f64` has 53 significant binary digits. At the largest 64-bit
`usize`, converting `H` and `H − 1` separately to `f64` gives the same
value. Adding half a cell cannot restore the lost distinction. The
fraction can round to one, and the subtraction then produces zero.

The small answer itself is representable to high relative precision.
We lost it while computing the distance from the other end of the axis.

## Count from the nearer end

The image view first converts a top-down row into an ascending cell
index. For the bottom row this gives `H − 1 − (H − 1) = 0` using integer
arithmetic. [`Axis::cell_centre`](https://github.com/TimeTravelPenguin/phase/blob/main/crates/core/src/sampling/grid.rs)
then works on **one ascending axis**. It knows nothing about screen
orientation, complex numbers or colours.

For index `i` and count `N`, count the whole cells on either side.

```rust,ignore
debug_assert!(index < self.count);
let from_min = index;
let from_max = self.count - 1 - index;
```

The debug assertion catches a caller supplying an invalid index during
development. A validated axis has at least one cell, so `self.count - 1`
is the last valid index. Subtracting the current index counts the whole
cells still to its right.

The local closure turns a whole-cell count into a physical distance.

```rust,ignore
let offset = |whole_cells: usize| {
    let fraction = (whole_cells as f64 + 0.5) / self.count as f64;
    (self.max - self.min) * fraction
};
```

The extra half reaches the centre. Dividing first keeps the fraction
small. For example, the second of four cells over [0, `f64::MAX`] has
its centre at three eighths of the maximum. Multiplying the span by
1.5 first would overflow before the division by four.

```rust,ignore
match from_min.cmp(&from_max) {
    Ordering::Less => self.min + offset(from_min),
    Ordering::Equal => self.min.midpoint(self.max),
    Ordering::Greater => self.max - offset(from_max),
}
```

In the five-cell example over [−2, 2], the comparison picks the following
calculations.

| Index | From minimum | From maximum | Calculation |
| ---: | ---: | ---: | --- |
| 0 | 0 | 4 | −2 + 4 × (0.5 / 5) = −1.6 |
| 1 | 1 | 3 | −2 + 4 × (1.5 / 5) = −0.8 |
| 2 | 2 | 2 | midpoint(−2, 2) = 0 |
| 3 | 3 | 1 | 2 − 4 × (1.5 / 5) = 0.8 |
| 4 | 4 | 0 | 2 − 4 × (0.5 / 5) = 1.6 |

The two outer cells use the same offset with opposite signs. On a
symmetric axis, reflecting an index therefore negates its coordinate.
The [property test](testing.md) checks this across many axes.

## Why the middle gets its own branch

Equal counts identify the central cell of an odd-sized axis, including
a singleton. Rust's `f64::midpoint` handles large bounds whose sum would
overflow. For instance, the midpoint between half the largest finite
value and the largest finite value is three quarters of that maximum.

For symmetric bounds this branch gives exactly zero. Evaluating `1/z`
at zero and evaluating it a small distance away can give fundamentally
different results. This is why an absolute error tolerance alone cannot
establish that the central sample is correct.

## What precision can and cannot buy

Two extreme cases put the distinction in perspective.

- **A tiny but representable centre.** Let one unit be `f64::from_bits(1)`,
  the smallest positive subnormal value. Four cells spanning eight such
  units have centres at 1, 3, 5 and 7 units. All four can be represented.
- **A gap between consecutive floats.** If two bounds are adjacent
  representable values, there is no `f64` strictly between them. Even a
  perfect real-valued formula must round the result to an endpoint.

Choosing the nearer bound protects small offsets at the ends. It cannot
guarantee that every pair of adjacent cells maps to distinct floating-point
values. The tests choose cases where the expected distinction is observable.
