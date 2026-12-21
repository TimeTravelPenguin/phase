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
#phase.portrait("z", domain, contours: auto)
```

The first call gives an ordinary portrait. The second requests both
default families. Here `auto` is shorthand for `phase.default-contours()`.
Use the constructor when you want an array you can reuse or extend.
It returns the same ordered pair of selections as this longer form.

```typ
#let contours = (
  phase.phase-contours(),
  phase.modulus-contours(),
)

#phase.portrait("z", domain, contours: contours)
```

Each entry is a **selection** from one of two **families**, phase
or modulus. This preset has one selection per family and gives the
two equal emphasis. A custom array can include several selections
from the same family.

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

## Omission, an empty array and `auto`

| Argument to `portrait` | Selections |
| --- | --- |
| Omitted or `contours: ()` | None, giving an ordinary portrait |
| `contours: auto` | Default phase and modulus selections |
| `contours: phase.default-contours()` | The same two selections |

An author can build an array conditionally and pass an empty result
without turning on contours. Within an array, calling a family
constructor with no arguments selects that family's defaults.

The proposed Typst helper expands `auto` before encoding the fifth
CBOR argument to `phase_rgb_with`. The plugin receives the same ordered
array whichever spelling the author uses. The ordinary call can
continue to use `phase_rgb`.

## A count or a list of values

Does `levels: 3` ask for three contours or one contour at 3? The
proposed constructors require an array for `levels`, even for one
value. To see the difference, take `f(z) = z` on a larger square
with both axes running from −4 to 4.

| Selection | Result |
| --- | --- |
| `phase.phase-contours(count: 3)` | Three rays at 0°, 120° and 240° |
| `phase.phase-contours(levels: (3deg,))` | One ray at 3° |
| `phase.modulus-contours(levels: (3,))` | One circle of radius 3 |

Typst reads `(3)` as the number `3`. The trailing comma in `(3,)`
creates an array. Similarly, a single phase level needs both the
angle unit and the comma. A useful error for `phase-contours(levels: 3)`
would offer both corrections.

> Use `count: 3` for three evenly spaced phases or `levels: (3deg,)`
> for one phase at 3°.

Only the phase constructor has a `count` argument. For a single modulus
the correction is simply `levels: (3,)`. An empty array `levels: ()`
selects nothing. Omitting all selectors requests the family's defaults.

The 3° example also illustrates how to check the conversion. In exact
arithmetic, 3° is π/60 radians. In Typst 0.15.1, `3deg.rad()` and
`calc.pi / 60` differ by one floating-point step. Allow for that
rounding when comparing the angle with its mathematical value. Once
converted, the one-element array should survive a CBOR round trip
exactly.

## Highlighting the unit contour

Suppose the unit circle should stand out among the black rings of
`f(z) = z`. The preset already includes it because `exp(0 × π/6) = 1`.
Give that level a thick red stroke, let it take precedence over the
other contours, and keep its contrast when the rings crowd together.

```typ
#let emphasis = phase.contour-style(
  colour: red,
  width: 1.5,
  opacity: 1.0,
  priority: 1,
  fade: false,
)

#let unit = phase.modulus-contours(levels: (1,), style: emphasis)
#let contours = (..phase.default-contours(), unit)

#phase.portrait("z", domain, contours: contours)
```

The `..` spreads the two defaults into the new array. The renderer
would receive three selections and draw the unit circle once.
Its neighbours at about 0.592 and 1.688 stay black. The style makes
three decisions independently.

- `colour`, `width` and `opacity` describe the stroke. At 1.5 times
  the usual width, a 2.24-pixel line becomes 3.36 pixels wide.
- `priority` decides which style wins when contours compete. Raising
  it alone leaves the stroke's appearance and fading settings intact.
- `fade: false` keeps crowding from weakening the line and its shading.
  This is the default and gives the contour no extra priority.

### Which style wins?

Try reversing the order of the selections. For a **shared level**,
the higher priority wins. When priorities are equal, the later style
wins. In this example the black rings have priority 0.

| Order in the array | Red priority 0 | Red priority 1 |
| --- | --- | --- |
| Black rings, then red unit circle | Red | Red |
| Red unit circle, then black rings | Black | Red |

Changing the style preserves the spacing of the underlying family.
For example, in a family of powers of two, the unit circle's shading
still extends towards 2 unless the author explicitly changes the band.

At a **crossing**, two distinct strokes may cover the same sample.
For `f(z) = z`, the 90° ray crosses the unit circle at `i`. Both
curves continue through the crossing. Among strokes that contribute
at that sample, the renderer chooses the higher priority, then the
greater coverage, then the later declaration. It applies stroke
opacity only once.

### Adding a guide below the default contours

Priority is a signed integer. Omitting it is equivalent to setting
`priority: 0`. This gives an author room to add a guide below the
default contours while keeping the preset intact.

```typ
#let guide = phase.phase-contours(
  levels: (15deg,),
  style: phase.contour-style(priority: -1, shading: false),
)

#phase.portrait("z", domain, contours: (..phase.default-contours(), guide))
```

The guide lies between the 0° and 30° rays. It has no shading of
its own. Where both strokes contribute, the ring at priority 0 wins
over the guide at −1, even though the guide comes last. Between rings
the guide is still visible. The red unit circle at priority 1 in the
earlier example would take precedence over both.

Only the ordering matters. A priority of 10 gives the same result
against 0 as a priority of 1. Compare the integers directly. Taking
their difference can overflow even when both values fit.

### What does fading change?

For both phase and modulus contours, **directional shading is on by
default and automatic fading is off**. These settings answer different
questions.

- **Shading** shows which way the output phase or modulus increases.
  For `f(z) = z`, the band at the unit circle starts dark and
  brightens outwards towards the next ring.
- **Fading** reduces the contrast of strokes and their bands when
  neighbouring contours in the same family crowd together. With
  fading off, the band still brightens outwards and the stroke
  keeps its configured opacity.

For example, enable fading for a dense set of rays and leave the
rings at their default. The rays can become faint near the origin
while the rings keep their contrast. To judge the thresholds in a
working portrait, hold shading fixed and compare the same view with
fading on and off. Look for both merged lines and lost detail.

Consider a line with opacity 0.8 covering half a sample. With
`fade: false`, its contribution is `0.5 × 0.8 = 0.4`. If fading is
enabled and crowding halves its contrast, the contribution falls to
`0.5 × 0.5 × 0.8 = 0.2`. Disabling fading preserves antialiasing
and the author's choice of opacity. The same crowding factor scales
the depth of the shading.

### When a stroke becomes transparent

Imagine a ring fading out where it crosses the 15° guide. Giving a
fully transparent ring precedence would leave a gap in the guide.
The proposed renderer first calculates each stroke's **effective
alpha** at the sample by multiplying coverage, visibility after
fading and stroke opacity. Only positive results compete.

Suppose the guide has priority −1 and effective alpha 0.4. The
ring has priority 0, full coverage and opacity 0.8.

| Ring visibility | Ring alpha | Stroke applied at the crossing |
| --- | --- | --- |
| 1 | 0.8 | Ring |
| 0.001 | 0.0008 | Ring |
| 0 | 0 | Guide |

Zero coverage or zero opacity excludes a stroke in the same way.
If no stroke contributes, the sample keeps its phase colour and any
applicable shading. A shared level has already been assigned one
style. A transparent stroke cannot bring back a discarded style.

The last two rows are worth comparing in a working renderer. Even a
ring too faint to change a rounded RGB8 value can still win while
its alpha is positive. The guide may therefore reappear abruptly
when the ring reaches zero. Check the crossing as opacity decreases
and again as neighbouring rings become more crowded.

### Two styles in one family

The style determines **whether** a contour can fade. The positions
of nearby levels in the same family determine **how much** it fades.
Omitting `fade` has the same effect as `fade: false`.

For `f(z) = z`, give the ten inner rings from 0.50 to 0.95 one style
and the thicker unit circle another. On the left, only the inner
style sets `fade: true`. On the right, only the outer style does.

<div class="phase-diagram" role="img" aria-label="Both panels show the same eleven rings. On the left, the inner rings retain 16 percent contrast and the outer circle retains 100 percent. On the right, the inner rings retain 100 percent and the outer circle retains 16 percent.">
  <img class="phase-light" src="figures/style-fading-light.svg" alt="">
  <img class="phase-dark" src="figures/style-fading-dark.svg" alt="">
</div>

Why does the outer circle fade on the right when it is the only
level in its selection? Its nearest neighbour is the ring at 0.95.
Both are modulus levels, so the gap counts even though the inner
ring keeps its full contrast. A phase ray crossing the unit circle
would have no effect on this calculation.

The percentages show the fraction of stroke contrast retained in
this illustration. The diagram omits phase colour and shading so the
strokes are easy to compare. At 100 pixels per unit, the 0.05 gap is
5 pixels. For a 256 × 256 image, the draft transition runs from 4 to
8 pixels. A gap of 5 gives `t = (5 − 4) / (8 − 4) = 0.25`. The
smooth transition `t²(3 − 2t)` gives 0.15625, or about 16%. With
gaps of 8 pixels or more both drawings would look the same.

### Reusing a contour style

Suppose the twelve default rays and two extra guides should fade
when crowded, while the rings keep their contrast. Pass the same
style to both phase selections.

```typ
#let faded = phase.contour-style(fade: true)
#let contours = (
  phase.phase-contours(style: faded),
  phase.phase-contours(levels: (15deg, 45deg), style: faded),
  phase.modulus-contours(),
)

#phase.portrait("z", domain, contours: contours)
```

All fourteen rays can now fade. Removing `style: faded` from the
second selection keeps the two guides at full contrast. The guides
still count as neighbours of the other rays.

The `portrait` call takes the completed array. Each selection carries
its own style into the plugin, so the author can reuse the array in
another figure without a separate fading setting on either portrait.
For example, `phase.portrait.with(contours: contours)` binds these
selections while leaving the expression and domain open.
