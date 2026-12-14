use symbolica::prelude::Complex;

use super::GridDomain;
use crate::evaluation::EvaluationError;

/// Immutable geometry shared by numerical sampling and image rendering.
///
/// Rows increase in imaginary coordinate or polar angle. Columns increase in
/// real coordinate or radius. A one-sample axis uses its lower bound.
#[derive(Debug, Clone, Copy)]
pub struct Grid {
    columns: Axis,
    rows: Axis,
    coordinates: Coordinates,
}

#[derive(Debug, Clone, Copy)]
enum Coordinates {
    Cartesian,
    Polar,
}

impl Grid {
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

    pub fn width(&self) -> usize {
        self.columns.count
    }

    pub fn height(&self) -> usize {
        self.rows.count
    }

    /// Prepare a row once, including the polar rotation where applicable.
    pub(crate) fn row(&self, index: usize) -> impl Fn(usize) -> Complex<f64> + '_ {
        let row = self.rows.at(index);
        let rotation = match self.coordinates {
            Coordinates::Cartesian => None,
            Coordinates::Polar => Some(row.sin_cos()),
        };

        move |column| {
            let x = self.columns.at(column);
            match rotation {
                None => Complex::new(x, row),
                Some((sin, cos)) => Complex::new(x * cos, x * sin),
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Axis {
    min: f64,
    max: f64,
    step: f64,
    count: usize,
}

impl Axis {
    fn new((min, max): (f64, f64), count: usize) -> Self {
        let step = (max - min) / (count - 1).max(1) as f64;
        Self {
            min,
            max,
            step,
            count,
        }
    }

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
    use super::Axis;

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
