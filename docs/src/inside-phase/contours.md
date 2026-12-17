# What contours reveal

A phase portrait gives 1 and 2 the same hue. Drawing the curve
`|f(z)| = 1` distinguishes them immediately when `f(z) = z`. A curve
of this kind is a **level set**. It collects the input points where a
chosen quantity has a particular value.

The following examples motivate the enhanced portrait design. They
describe geometry that the ordinary renderer does not yet draw.

## A level belongs to the output

| Function | Inputs where the modulus equals 4 | Inputs with phase zero |
| --- | --- | --- |
| `f(z) = z` | Circle of radius 4 | Positive real ray |
| `f(z) = z²` | Circle of radius 2 | Both real rays, excluding zero |

Squaring a complex number squares its modulus and doubles its angle.
Changing the function can therefore move a contour or change how many
branches it has. Zooming changes which part of the set fits on the page.
It leaves the selected output level at 4.

For a polar **input grid**, the row angle determines where we sample
the domain. A **phase contour** depends on the argument of the result.
The identity function makes those angles coincide away from zero.
Squaring shows why the distinction matters.

## A circle between four samples

Return to the [even-sized grid](sampling.md#does-the-image-sample-the-origin).
For `f(z) = z` and the level 0.5, consider the signed difference
`|f(z)| − 0.5`. At each of the four nearest centres it is about +0.2071.
At the origin it is −0.5. An algorithm looking only for changes of sign
between neighbouring centres has no evidence of this circle.

This gives two distinct jobs to a future renderer. A colour sample
contributes to the pixel's colour. A geometry probe can help find a
crossing without giving that location extra colour weight.

At the origin the identity function gives
[`SampleValue::Zero`](evaluation.md#keep-the-classification-until-the-renderer-knows-how-to-use-it).
The proposed contour algorithm would refine the cell and exclude that
exceptional value from interpolation. What can it use instead?

Probe the midpoint between the origin and the centre at (0.5, 0.5).
At (0.25, 0.25) the modulus is approximately 0.3536, below 0.5.
At (0.5, 0.5) it is approximately 0.7071, above 0.5. Both outputs are
finite and nonzero. For the continuous identity function these two
ordinary samples bracket a crossing. A small loop translated away from
the origin can still escape a fixed set of probes.

## Why rings get close together

One way to select modulus levels is to multiply a reference level by
successive powers of a ratio `q > 1`. With reference 1 and `q = 2`
the levels include ¼, ½, 1, 2 and 4. For the identity function the
corresponding radii halve at every inward step.

If the whole geometric family is selected, every positive level has
another level below it. There is **no smallest positive ring**. Reducing
the density by increasing the ratio moves the levels apart. A lower
selection bound removes levels. Fading changes their visibility. These
choices affect different parts of the calculation.

As a concrete example, a 600-pixel-wide image over [−1.5, 1.5] covers
200 pixels per real unit. With equal scale on both axes, the level
1/256 has radius 0.78125 pixels. A stroke comparable to its diameter
can make it look like a dot. To diagnose such a mark, check the chosen
levels, the mapping into the image and the stroke width separately.

Compare three different ways to change that picture.

| Choice | Consequence for the identity function |
| --- | --- |
| Change the ratio from 2 to 4 | The levels 1, ¼ and 1/16 remain. So does 1/256, since it is 4⁻⁴. |
| Keep powers of two from 1/128 upwards | The first selected radius is now 1.5625 pixels. The level 1/256 is absent. |
| Fade closely spaced strokes | The selected levels stay the same. Their contrast can fall as neighbouring curves approach each other. |

A fixed lower bound acts on output values. It cannot guarantee a minimum
visible radius across different functions. For example, `f(z) = z²`
places the level 1/256 at input radius 1/16, or 12.5 pixels at the
same scale. A visibility rule based on pixels would have to account
for the function and the zoom.

## Why stroke width belongs in image space

In the [shifted rectangular example](sampling.md#locating-a-pixel-on-the-page),
two pixels span four real units horizontally and two imaginary units
vertically. A fixed distance in the input plane would give different
apparent stroke widths along the two directions. A width specified in
pixels needs a distance measured in the displayed image.

The distinction also affects the join between strips. A stroke can
cover pixels on both sides of a strip boundary even when its centre
lies in only one strip. A convincing check compares the same portrait
rendered whole and in several different partitions.
