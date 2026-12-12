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
}
