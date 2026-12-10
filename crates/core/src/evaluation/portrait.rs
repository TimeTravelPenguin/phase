use symbolica::prelude::Complex;

use super::{EvaluationError, Evaluator, GridDomain, grid::GridSampler};

/// Render a full-saturation, full-value HSV phase portrait as packed RGB8.
/// Pixels run left to right, starting at the largest imaginary coordinate
/// (or largest angle on a polar grid), as expected by Typst's raw image format.
pub fn render_phase_rgb(
    evaluator: &mut Evaluator,
    domain: impl Into<GridDomain>,
    resolution: (usize, usize),
) -> Result<Vec<u8>, EvaluationError> {
    let mut grid = GridSampler::new(evaluator, domain.into(), resolution)?;
    let (width, height) = resolution;
    let count = width
        .checked_mul(height)
        .ok_or(EvaluationError::ImageTooLarge)?;
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(count)
        .map_err(|_| EvaluationError::ImageTooLarge)?;

    for row in (0..height).rev() {
        grid.visit_row(row, |batch| {
            pixels.extend(batch.iter().copied().map(phase_color));
        })?;
    }
    Ok(pixels.into_flattened())
}

fn phase_color(value: Complex<f64>) -> [u8; 3] {
    let degrees = value.im.atan2(value.re).to_degrees() as f32;
    if degrees.is_nan() {
        return [255, 0, 0];
    }
    // Typst stores HSV components as f32, then exposes RGB ratios as f64.
    let hue = if degrees < 0.0 {
        degrees + 360.0
    } else {
        degrees
    };
    let sector = hue / 60.0;
    let position = sector - 2.0 * (sector * 0.5).floor();
    let x = 1.0 - (position - 1.0).abs();
    let channel = (f64::from(x) * 255.0).round() as u8;
    match sector as u8 {
        0 | 6 => [255, channel, 0],
        1 => [channel, 255, 0],
        2 => [0, 255, channel],
        3 => [0, channel, 255],
        4 => [channel, 0, 255],
        _ => [255, 0, channel],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_color_matches_typst_at_rounding_boundaries_and_undefined_phases() {
        for (value, expected) in [
            (
                Complex::new(1.1551157831390042, -0.3286584907477327),
                [255, 0, 67],
            ),
            (Complex::new(0.0, 0.0), [255, 0, 0]),
            (Complex::new(-0.0, 0.0), [0, 255, 255]),
            (Complex::new(f64::NAN, 1.0), [255, 0, 0]),
            (Complex::new(f64::INFINITY, f64::INFINITY), [255, 191, 0]),
        ] {
            assert_eq!(phase_color(value), expected);
        }
    }
}
