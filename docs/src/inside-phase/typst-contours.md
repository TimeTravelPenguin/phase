# Combining contours in Typst

For the identity function, the points `i` and `1.2i` have the same
colour in an [ordinary portrait](typst.md). Both have phase 90°.
A phase contour follows the ray through both points. The unit modulus
contour crosses that ray at `i`. It tells the two points apart.

The [reference illustration](https://github.com/TimeTravelPenguin/phase/blob/main/backlog/docs/assets/contours-12.webp)
shows this geometry on the left. The right panel applies the same
selections to `(z − 1)/(z² + z + 1)`. The contours bend because the
[levels belong to the output](contours.md#a-level-belongs-to-the-output).
This is a design illustration. The examples below describe proposed
Typst helpers, and the current plugin renders ordinary portraits only.

## Two selections in one call

Keep the expression and domain fixed. Supplying `contours` is the
only change needed to request the combined portrait.

```typ
#let domain = phase.cartesian(real: (-2, 2), imag: (-2, 2))

#phase.portrait("z", domain)
#phase.portrait("z", domain, contours: phase.default-contours())
```

The convenience constructor returns the same ordered array that
an author can assemble from the two family constructors.

```typ
#let contours = (
  phase.phase-contours(),
  phase.modulus-contours(),
)

#phase.portrait("z", domain, contours: contours)
```

Each entry describes a **family** of levels. The two families have
equal emphasis. Because the preset is an array, an author can reuse
the pair or append another selection.

## Why these spacings go together

Dividing a full turn into 12 equal steps gives 30°, or π/6 radians.
Starting at zero gives 0°, 30°, 60°, …, 330°. The next step returns
to the first direction. For `f(z) = z` this gives twelve rays.

To take steps of the same size in the natural logarithm of the
modulus, start at `ln(1) = 0` and add or subtract π/6 at each step.
Exponentiating gives `exp(kπ/6)` for integer `k`. Moving one step
outwards multiplies the modulus by about 1.688.

| Step | −2 | −1 | 0 | 1 | 2 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Modulus | 0.351 | 0.592 | 1 | 1.688 | 2.850 |

These are five members of the family. The ratio describes the whole
sequence, including levels approaching zero. The helper can pass a
single selection to the renderer without listing every ring.
[Ring visibility](contours.md#why-rings-get-close-together) is a
separate question from which levels the author selected.

## What omission means

Omitting `contours` or supplying `contours: ()` requests the ordinary
portrait. Calling a family constructor with no arguments selects that
family's defaults. This distinction lets an author build a list
conditionally and pass an empty result without turning on contours.

One open choice is whether to also accept `contours: auto` as shorthand
for `contours: phase.default-contours()`. Requiring an array gives
every explicit request the same form. The shorthand would make a
one-off plot shorter, but readers would need to know that `auto`
selects both families while omission selects neither.

Either way, the Typst helper would pass the same ordered selections
to the proposed `phase_rgb_with` export in its fifth CBOR argument.
The ordinary call can continue to use `phase_rgb`.
