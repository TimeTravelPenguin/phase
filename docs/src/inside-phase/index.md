# Inside Phase

Suppose a change moves the sample at the middle of a strip from **2i** to
**3i**. How much will its colour change?

For the identity function `f(z) = z`, the answer is **none**. Both points
lie on the positive imaginary axis. They have the same argument of 90°,
so Phase gives both the same RGB value, `[128, 255, 0]`. Yet one point is
50% farther from the origin. A contour at modulus 3 would pass through
only one of them.

This is a useful way into the code. To understand a portrait, follow one
point through three decisions.

| Decision | Example for the identity function | Where to look |
| --- | --- | --- |
| Which input point represents the pixel? | The centre of a cell is `3i`. | [Sampling](https://github.com/TimeTravelPenguin/phase/tree/main/crates/core/src/sampling) |
| What value does the function return there? | `f(3i) = 3i`. | [Evaluation](https://github.com/TimeTravelPenguin/phase/tree/main/crates/core/src/evaluation) |
| Which information reaches the image? | The argument determines the hue. | [Rendering](https://github.com/TimeTravelPenguin/phase/tree/main/crates/core/src/rendering) |

## A route through the code

1. [Where a sample lands](sampling.md) works out the input coordinates by
   hand. It explains how both 2i and 3i can arise from the same bounds.
2. [Calculating a cell centre](precision.md) turns that geometry into
   floating-point arithmetic. The last row of a very tall image exposes a
   rounding error that small examples hide.
3. [Two views of one grid](grid-views.md) shows how a borrowed Rust type
   keeps the two sampling rules separate and how a polar row becomes a
   sequence of complex points.
4. [From a row to RGB](evaluation.md) follows a five-pixel row through
   an eight-sample evaluator, then out to Typst or a PNG.
5. [Testing the sampling rules](testing.md) shows how to locate the first
   incorrect value, even when the final picture looks right.
6. [What contours reveal](contours.md) explores why a circle can cross four
   pixels and escape detection at every centre.
7. [An ordinary portrait in Typst](typst.md) shows how a proposed
   `portrait` call would supply the four arguments the plugin needs.
   The [publication guide](typst.md#sizing-a-portrait-for-publication)
   connects print dimensions to pixel counts and links to the publishers'
   figure guidelines.
8. [Combining contours in Typst](typst-contours.md) shows how two
   selections describe the rays and rings of the identity function.

## Which path does a call take?

Numerical grid evaluation uses `Grid` and includes the endpoints of each
multi-sample axis. The CLI and Typst renderers use `PixelGrid` to sample
cell centres in image order. On the five-column strip in the next chapter,
Typst's `eval` samples 2i in the middle and `phase_rgb` samples 3i.
Both use the same bounds and resolution.

The contour chapters explore a proposed extension to these ordinary
portraits.

[Start with a five-pixel row →](sampling.md)
