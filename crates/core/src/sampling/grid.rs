use symbolica::prelude::Complex;

use super::GridDomain;
use crate::evaluation::EvaluationError;

/// Immutable geometry shared by numerical sampling and image rendering.
///
/// Columns increase in real coordinate or radius. Numerical rows start at
/// the lowest imaginary coordinate or polar angle. Each numerical axis
/// includes both endpoints, or just the lower bound for a single sample.
///
/// [Portraits](crate::rendering::render_phase_rgb) use the same bounds as
/// image edges. Rows start at the top and samples lie at pixel centres.
/// A single row or column samples the midpoint of its axis.
#[derive(Debug, Clone, Copy)]
pub struct Grid {
    columns: Axis,
    rows: Axis,
    coordinates: Coordinates,
}

/// A borrowed view of a validated grid in image order.
///
/// The bounds are the outer edges of the image. Keeping the grid reference
/// private gives image code a row method that always samples pixel centres.
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct PixelGrid<'grid>(&'grid Grid);

#[derive(Debug, Clone, Copy)]
enum Coordinates {
    Cartesian,
    Polar,
}

impl Coordinates {
    /// Convert horizontal coordinates to complex points along a fixed row.
    ///
    /// A Cartesian row fixes the imaginary component. A polar row fixes the
    /// angle, so every radius in the row shares one sine and cosine pair.
    fn prepare_row(self, vertical: f64) -> impl Fn(f64) -> Complex<f64> {
        let rotation = match self {
            Self::Cartesian => None,
            Self::Polar => Some(vertical.sin_cos()),
        };

        move |horizontal| match rotation {
            None => Complex::new(horizontal, vertical),
            Some((sin, cos)) => Complex::new(horizontal * cos, horizontal * sin),
        }
    }
}

impl Grid {
    /// Store a domain and its `(width, height)` without allocating pixel storage.
    ///
    /// The dimensions count real and imaginary coordinates for a Cartesian
    /// domain, or radii and angles for a polar domain.
    ///
    /// # Errors
    ///
    /// Returns [`EvaluationError::InvalidResolution`] if either dimension is zero.
    pub fn new(
        domain: impl Into<GridDomain>,
        (width, height): (usize, usize),
    ) -> Result<Self, EvaluationError> {
        if width == 0 || height == 0 {
            return Err(EvaluationError::InvalidResolution);
        }

        let (coordinates, columns, rows) = match domain.into() {
            GridDomain::Cartesian(d) => (Coordinates::Cartesian, d.real(), d.imag()),
            GridDomain::Polar(d) => (Coordinates::Polar, d.radius(), d.angle()),
        };

        Ok(Self {
            columns: Axis::new(columns, width),
            rows: Axis::new(rows, height),
            coordinates,
        })
    }

    /// Number of columns in the full grid.
    pub fn width(&self) -> usize {
        self.columns.count
    }

    /// Number of rows in the full grid.
    pub fn height(&self) -> usize {
        self.rows.count
    }

    /// Borrow the same bounds and dimensions for pixel-centre sampling.
    pub(crate) fn pixels(&self) -> PixelGrid<'_> {
        PixelGrid(self)
    }

    /// Prepare a numerical row, counting upwards from the lower bound.
    pub(crate) fn row(&self, index: usize) -> impl Fn(usize) -> Complex<f64> + '_ {
        let to_complex = self.coordinates.prepare_row(self.rows.at(index));
        move |column| to_complex(self.columns.at(column))
    }
}

impl<'grid> PixelGrid<'grid> {
    /// Number of pixel columns in the full image.
    pub(crate) fn width(self) -> usize {
        self.0.width()
    }

    /// Number of pixel rows in the full image.
    pub(crate) fn height(self) -> usize {
        self.0.height()
    }

    /// Prepare a row of pixel centres, counting down from the top of the image.
    ///
    /// Reverse the global row index before sampling the ascending axis. This
    /// keeps the same coordinates when rendering a strip in isolation.
    pub(crate) fn row(self, image_row: usize) -> impl Fn(usize) -> Complex<f64> + 'grid {
        debug_assert!(image_row < self.height());
        let grid = self.0;
        let ascending_row = self.height() - 1 - image_row;
        let vertical = grid.rows.cell_centre(ascending_row);
        let to_complex = grid.coordinates.prepare_row(vertical);

        move |column| to_complex(grid.columns.cell_centre(column))
    }
}

/// Bounds and count shared by both views. Only numerical samples use `step`.
#[derive(Debug, Clone, Copy)]
struct Axis {
    min: f64,
    max: f64,
    step: f64,
    count: usize,
}

impl Axis {
    /// A single sample has no gaps. Use a divisor of one to avoid dividing
    /// by zero even though [`Self::at`] never uses the step in that case.
    fn new((min, max): (f64, f64), count: usize) -> Self {
        let step = (max - min) / (count - 1).max(1) as f64;
        Self {
            min,
            max,
            step,
            count,
        }
    }

    /// Use the stored bounds to avoid rounding the final numerical sample.
    /// Check `index == 0` first so a one-sample axis returns its lower bound.
    fn at(&self, index: usize) -> f64 {
        if index == 0 {
            self.min
        } else if index == self.count - 1 {
            self.max
        } else {
            self.min + index as f64 * self.step
        }
    }

    /// Return the centre of cell `index`, counting upwards from the lower bound.
    ///
    /// An image divides the span into `count` cells. The `step` used by
    /// [`Self::at`] spans one of the `count - 1` intervals between numerical samples.
    ///
    /// Count whole cells from the nearer bound while the indices are still
    /// integers. This preserves a small offset even when `index` and `count`
    /// round to the same `f64`. The middle cell of any odd count, including
    /// one, lies at the midpoint of the bounds.
    fn cell_centre(&self, index: usize) -> f64 {
        use std::cmp::Ordering;

        debug_assert!(index < self.count);
        let from_min = index;
        let from_max = self.count - 1 - index;

        // Divide first so a large finite span cannot overflow the intermediate product.
        let offset = |whole_cells: usize| {
            let fraction = (whole_cells as f64 + 0.5) / self.count as f64;
            (self.max - self.min) * fraction
        };

        match from_min.cmp(&from_max) {
            Ordering::Less => self.min + offset(from_min),
            Ordering::Equal => self.min.midpoint(self.max),
            Ordering::Greater => self.max - offset(from_max),
        }
    }
}

#[cfg(test)]
mod tests {
    use symbolica::prelude::Complex;

    use super::{Axis, Grid};
    use crate::sampling::{Domain, PolarDomain};

    /// The same bounds describe numerical endpoints and pixel edges. A 2 × 3
    /// image has two columns of width four and three rows of height two.
    /// Its first row samples the top cell while numerical rows start below.
    #[test]
    fn pixel_rows_descend_from_the_top_while_numerical_rows_ascend() {
        let domain = Domain::new((-3.0, 5.0), (-4.0, 2.0)).unwrap();
        let grid = Grid::new(domain, (2, 3)).unwrap();
        let pixels = grid.pixels();

        assert_eq!((pixels.width(), pixels.height()), (2, 3));
        for (row, imag) in [1.0, -1.0, -3.0].into_iter().enumerate() {
            let point_at = pixels.row(row);
            assert_eq!(point_at(0), Complex::new(-1.0, imag));
            assert_eq!(point_at(1), Complex::new(3.0, imag));
        }

        assert_eq!(grid.row(0)(0), Complex::new(-3.0, -4.0));
        assert_eq!(grid.row(2)(1), Complex::new(5.0, 2.0));
    }

    /// The upper half-plane splits into rows centred at 135° and 45°.
    /// At radii two and four, both components have magnitude √2 and 2√2
    /// respectively. Only the real component changes sign between rows.
    #[test]
    fn polar_pixel_rows_rotate_each_radius_by_the_row_centre_angle() {
        use std::f64::consts::{PI, SQRT_2};

        let domain = PolarDomain::new((1.0, 5.0), (0.0, PI)).unwrap();
        let grid = Grid::new(domain, (2, 2)).unwrap();
        let pixels = grid.pixels();
        let top = pixels.row(0);
        let bottom = pixels.row(1);

        let tolerance = 4.0 * f64::EPSILON;
        for (column, magnitude) in [SQRT_2, 2.0 * SQRT_2].into_iter().enumerate() {
            let upper = top(column);
            let lower = bottom(column);

            approx::assert_abs_diff_eq!(upper.re, -magnitude, epsilon = tolerance);
            approx::assert_abs_diff_eq!(upper.im, magnitude, epsilon = tolerance);
            approx::assert_abs_diff_eq!(lower.re, magnitude, epsilon = tolerance);
            approx::assert_abs_diff_eq!(lower.im, magnitude, epsilon = tolerance);
        }
    }

    /// Reversing the final image row must give ascending cell zero, even at
    /// the largest height. Its centre is half a cell above the lower bound.
    #[test]
    fn last_pixel_row_preserves_the_offset_above_zero_at_maximum_height() {
        let domain = Domain::new((0.0, 1.0), (0.0, 2.0)).unwrap();
        let grid = Grid::new(domain, (1, usize::MAX)).unwrap();
        let bottom = grid.pixels().row(usize::MAX - 1);

        assert_eq!(bottom(0), Complex::new(0.5, 1.0 / usize::MAX as f64));
    }

    /// Five cells span four units. Their centres start half a cell (0.4)
    /// inside each bound, whereas the numerical samples include both endpoints.
    #[test]
    fn five_cell_centres_are_spaced_four_fifths_apart() {
        let axis = Axis::new((-2.0, 2.0), 5);
        let expected = [-1.6, -0.8, 0.0, 0.8, 1.6];

        for (index, centre) in expected.into_iter().enumerate() {
            approx::assert_abs_diff_eq!(axis.cell_centre(index), centre, epsilon = f64::EPSILON);
        }
    }

    /// A single cell covers the entire interval. Its midpoint is finite even
    /// though adding the two bounds before dividing by two would overflow.
    #[test]
    fn singleton_midpoint_survives_an_overflowing_sum() {
        let axis = Axis::new((f64::MAX / 2.0, f64::MAX), 1);

        assert_eq!(axis.at(0), f64::MAX / 2.0);
        assert_eq!(axis.cell_centre(0), 0.75 * f64::MAX);
    }

    /// The second of four centres lies three eighths of the way across.
    /// Multiplying the span by 1.5 before dividing by four would overflow.
    #[test]
    fn a_large_finite_span_keeps_its_interior_centre_finite() {
        let axis = Axis::new((0.0, f64::MAX), 4);

        assert_eq!(axis.cell_centre(1), 0.375 * f64::MAX);
    }

    /// Use the smallest positive f64 as one unit. Each cell spans two units,
    /// so all four centres are representable even at this scale.
    #[test]
    fn subnormal_cell_centres_remain_distinct() {
        let unit = f64::from_bits(1);
        let axis = Axis::new((0.0, 8.0 * unit), 4);
        let centres = [0, 1, 2, 3].map(|index| axis.cell_centre(index));

        assert_eq!(centres, [unit, 3.0 * unit, 5.0 * unit, 7.0 * unit]);
    }

    /// Put zero at each end in turn so the half-cell offset is representable.
    /// Measuring from the distant bound can round the coordinate to zero.
    #[test]
    fn maximum_cell_count_preserves_the_offset_at_either_end() {
        let count = usize::MAX;
        let positive = Axis::new((0.0, 2.0), count);
        let negative = Axis::new((-2.0, 0.0), count);
        let half_cell = 1.0 / count as f64;

        assert_eq!(positive.cell_centre(0), half_cell);
        assert_eq!(negative.cell_centre(count - 1), -half_cell);
    }

    #[cfg(not(target_arch = "wasm32"))]
    proptest::proptest! {
        /// Mirroring an index on a symmetric axis must negate its coordinate.
        /// With an odd count, the middle cell maps to itself and must be zero.
        #[test]
        fn symmetric_axes_have_exactly_opposite_centres(
            radius in 1.0f64..1_000_000.0,
            count in 1usize..=128,
        ) {
            let axis = Axis::new((-radius, radius), count);

            for index in 0..count {
                let mirror = count - 1 - index;
                proptest::prop_assert_eq!(axis.cell_centre(index), -axis.cell_centre(mirror));
            }
        }
    }
}
