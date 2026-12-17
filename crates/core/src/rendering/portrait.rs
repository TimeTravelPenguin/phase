use std::ops::Range;

use symbolica::prelude::Complex;

use super::phase_color;
use crate::{
    evaluation::{EvaluationError, Evaluator, validate_single_parameter, visit_samples},
    sampling::{Grid, GridDomain, PixelGrid},
};

/// Render a phase portrait as packed RGB8 using [`phase_color`] for each output.
///
/// The domain bounds describe the outer edges of the image. Sample each pixel
/// at its centre, left to right and from the highest imaginary coordinate or
/// polar angle downwards. Polar centres are midpoints in radius and angle.
///
/// The result contains `width * height * 3` bytes. Use [`render_phase_region`]
/// to render a strip without allocating the full image.
///
/// # Errors
///
/// Returns [`EvaluationError::InvalidResolution`] for a zero dimension or
/// [`EvaluationError::ImageTooLarge`] if the image cannot be allocated.
/// Returns [`EvaluationError::Evaluation`] if the evaluator does not have
/// exactly one input and one output, or if evaluation fails.
pub fn render_phase_rgb(
    evaluator: &mut Evaluator,
    domain: impl Into<GridDomain>,
    resolution: (usize, usize),
) -> Result<Vec<u8>, EvaluationError> {
    let grid = Grid::new(domain, resolution)?;
    validate_single_parameter(evaluator)?;

    let count = grid
        .width()
        .checked_mul(grid.height())
        .ok_or(EvaluationError::ImageTooLarge)?;

    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(count)
        .map_err(|_| EvaluationError::ImageTooLarge)?;

    // Extend the allocation directly so the plugin never clears a full image first.
    visit_image_rows(evaluator, grid.pixels(), 0..grid.height(), |batch| {
        pixels.extend(batch.iter().copied().map(phase_color));
    })?;

    Ok(pixels.into_flattened())
}

/// Render full-width image rows into a reusable RGB8 buffer.
///
/// `rows` is a half-open range in the full image, counting from zero at the
/// top. Pixel centres match [`render_phase_rgb`] even for out-of-order strips.
/// Supply exactly `grid.width() * rows.len() * 3` bytes, or an empty buffer
/// for an empty range.
///
/// # Errors
///
/// Before writing any pixels, this checks for reversed or out-of-bounds
/// rows ([`EvaluationError::InvalidRowRange`]), byte count overflow
/// ([`EvaluationError::ImageTooLarge`]) and an incorrectly sized buffer
/// ([`EvaluationError::InvalidBufferLength`]).
///
/// [`EvaluationError::Evaluation`] has the same causes as in [`render_phase_rgb`].
/// If evaluation fails mid-strip, earlier pixels may already be written.
pub fn render_phase_region(
    evaluator: &mut Evaluator,
    grid: &Grid,
    rows: Range<usize>,
    output: &mut [u8],
) -> Result<(), EvaluationError> {
    validate_single_parameter(evaluator)?;
    if rows.start > rows.end || rows.end > grid.height() {
        return Err(EvaluationError::InvalidRowRange {
            start: rows.start,
            end: rows.end,
            height: grid.height(),
        });
    }

    let expected = grid
        .width()
        .checked_mul(rows.len())
        .and_then(|n| n.checked_mul(3))
        .ok_or(EvaluationError::ImageTooLarge)?;

    if output.len() != expected {
        return Err(EvaluationError::InvalidBufferLength {
            expected,
            actual: output.len(),
        });
    }

    let mut pixels = output.as_chunks_mut::<3>().0.iter_mut();
    visit_image_rows(evaluator, grid.pixels(), rows, |batch| {
        for (&value, pixel) in batch.iter().zip(&mut pixels) {
            *pixel = phase_color(value);
        }
    })
}

/// Evaluate the requested image rows and pass each batch to `visit` before colouring.
///
/// Pass global image indices through unchanged. [`PixelGrid::row`] handles
/// both the top-down orientation and the position within each cell.
fn visit_image_rows(
    evaluator: &mut Evaluator,
    pixel_grid: PixelGrid<'_>,
    rows: Range<usize>,
    mut visit: impl FnMut(&[Complex<f64>]),
) -> Result<(), EvaluationError> {
    for row in rows {
        let point_at = pixel_grid.row(row);
        visit_samples(evaluator, pixel_grid.width(), point_at, &mut visit)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    //! Check portrait sampling against coordinates worked out by hand.
    //! Using the numerical grid as the reference would repeat its endpoint
    //! sampling rule, while image bounds describe the outer edges of pixels.

    use super::*;
    use crate::{evaluation::build_evaluator, sampling::Domain};
    use symbolica::parse;

    /// Collect the renderer's `(real, imaginary)` sample coordinates in image order.
    ///
    /// The identity function `f(z) = z` returns each sample unchanged. Reading
    /// its values before colouring exposes errors that a phase portrait can hide.
    /// For example, `1 + i` and `2 + 2i` have the same hue at different radii.
    fn image_coordinates(grid: &Grid, rows: Range<usize>) -> Vec<(f64, f64)> {
        let mut identity = build_evaluator(parse!("z"), &[parse!("z")], &[], &[]).unwrap();
        let mut samples = Vec::new();
        visit_image_rows(&mut identity, grid.pixels(), rows, |batch| {
            samples.extend(batch.iter().map(|sample| (sample.re, sample.im)));
        })
        .unwrap();

        samples
    }

    /// Five columns across `[-2, 2]` have width 0.8, so the outer centres
    /// sit 0.4 inside each bound. The single row spans the whole interval
    /// `[2, 4]` and must sample its midpoint, 3. This catches endpoint sampling
    /// on both a multi-pixel axis and a one-pixel axis.
    #[test]
    fn five_pixels_sample_the_centres_of_their_cells() {
        let domain = Domain::new((-2.0, 2.0), (2.0, 4.0)).unwrap();
        let grid = Grid::new(domain, (5, 1)).unwrap();
        let samples = image_coordinates(&grid, 0..1);

        let expected_real = [-1.6, -0.8, 0.0, 0.8, 1.6];
        assert_eq!(samples.len(), expected_real.len());

        for (&(real, imag), expected) in samples.iter().zip(expected_real) {
            // The horizontal spacing of 0.8 has no exact binary representation.
            assert!(
                (real - expected).abs() <= f64::EPSILON,
                "expected real coordinate {expected}, got ({real}, {imag}) in {samples:?}"
            );
            assert_eq!(imag, 3.0);
        }
    }

    /// A symmetric 3 × 3 image samples the origin at its middle pixel.
    /// Checking all nine positions also catches a horizontal or vertical flip,
    /// either of which would leave that middle sample unchanged.
    #[test]
    fn cartesian_pixel_centres_run_left_to_right_and_top_to_bottom() {
        let domain = Domain::new((-1.5, 1.5), (-1.5, 1.5)).unwrap();
        let grid = Grid::new(domain, (3, 3)).unwrap();
        let samples = image_coordinates(&grid, 0..3);

        let expected = [
            [(-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)],
            [(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0)],
            [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0)],
        ];

        assert_eq!(samples, expected.as_flattened());
    }

    /// In this symmetric 4 × 4 image the origin is a shared corner of four
    /// pixels. Their centres lie half a unit from each axis. Endpoint sampling
    /// also skips the origin but places those samples two thirds of a unit away.
    /// Checking the distances matters because a small circle around the origin
    /// can pass through all four pixels while enclosing none of their centres.
    #[test]
    fn origin_lies_between_four_pixel_centres_on_a_symmetric_even_grid() {
        let domain = Domain::new((-2.0, 2.0), (-2.0, 2.0)).unwrap();
        let grid = Grid::new(domain, (4, 4)).unwrap();
        let samples = image_coordinates(&grid, 0..4);

        let expected = [
            [(-1.5, 1.5), (-0.5, 1.5), (0.5, 1.5), (1.5, 1.5)],
            [(-1.5, 0.5), (-0.5, 0.5), (0.5, 0.5), (1.5, 0.5)],
            [(-1.5, -0.5), (-0.5, -0.5), (0.5, -0.5), (1.5, -0.5)],
            [(-1.5, -1.5), (-0.5, -1.5), (0.5, -1.5), (1.5, -1.5)],
        ];

        assert_eq!(samples, expected.as_flattened());
    }

    /// Four columns span eight units and three rows span three units. The
    /// resulting 2 × 1 cells catch swapped dimensions or a shared step size.
    /// With these shifted bounds, `x = 0` runs through the second column's
    /// centre and `y = 0` falls between the first two rows.
    #[test]
    fn rectangular_image_uses_independent_horizontal_and_vertical_spacing() {
        let domain = Domain::new((-3.0, 5.0), (-2.0, 1.0)).unwrap();
        let grid = Grid::new(domain, (4, 3)).unwrap();
        let samples = image_coordinates(&grid, 0..3);

        let expected = [
            [(-2.0, 0.5), (0.0, 0.5), (2.0, 0.5), (4.0, 0.5)],
            [(-2.0, -0.5), (0.0, -0.5), (2.0, -0.5), (4.0, -0.5)],
            [(-2.0, -1.5), (0.0, -1.5), (2.0, -1.5), (4.0, -1.5)],
        ];

        assert_eq!(samples, expected.as_flattened());
    }

    /// A single pixel covers the entire domain, so its sample lies halfway
    /// along both axes. These bounds give a centre of `4 - 3i`, distinct from
    /// both the origin and the numerical grid's lower bounds at `2 - 4i`.
    #[test]
    fn single_pixel_samples_the_centre_of_the_domain() {
        let domain = Domain::new((2.0, 6.0), (-4.0, -2.0)).unwrap();
        let grid = Grid::new(domain, (1, 1)).unwrap();
        let samples = image_coordinates(&grid, 0..1);

        assert_eq!(samples, [(4.0, -3.0)]);
    }

    /// A polar pixel is centred in radius and angle before conversion to
    /// Cartesian coordinates. The single column spans radii 1 to 2, so both
    /// samples must have radius 1.5. Checking the angle alone would miss a
    /// wrong radius because the identity function has the same hue along a ray.
    ///
    /// The top row covers 45° to 90° and the bottom row covers 0° to 45°.
    /// Their midpoints must arrive in descending order, 67.5° then 22.5°.
    #[test]
    fn polar_pixels_sample_midpoints_in_radius_and_descending_angle() {
        use std::f64::consts::{FRAC_PI_2, FRAC_PI_8};

        use crate::sampling::PolarDomain;

        let domain = PolarDomain::new((1.0, 2.0), (0.0, FRAC_PI_2)).unwrap();
        let grid = Grid::new(domain, (1, 2)).unwrap();
        let samples = image_coordinates(&grid, 0..2);

        let expected_angles = [3.0 * FRAC_PI_8, FRAC_PI_8];
        assert_eq!(samples.len(), expected_angles.len());

        // Allow for rounding in the conversion to Cartesian coordinates and back.
        let tolerance = 4.0 * f64::EPSILON;
        for ((real, imag), expected_angle) in samples.into_iter().zip(expected_angles) {
            let radius = real.hypot(imag);
            let angle = imag.atan2(real);

            approx::assert_abs_diff_eq!(radius, 1.5, epsilon = tolerance);
            approx::assert_abs_diff_eq!(angle, expected_angle, epsilon = tolerance);
        }
    }

    /// Only the last row needs to fit in memory. With height H and imaginary
    /// bounds `[0, 2]`, that row spans `[0, 2/H]` and its centre lies at `1/H`.
    /// Measuring from zero keeps this tiny offset visible even when converting
    /// the last row index and the height to `f64` would give the same value.
    #[test]
    fn last_row_of_a_maximally_tall_image_preserves_the_half_pixel_offset() {
        let height = usize::MAX;
        let domain = Domain::new((0.0, 1.0), (0.0, 2.0)).unwrap();
        let grid = Grid::new(domain, (1, height)).unwrap();
        let samples = image_coordinates(&grid, height - 1..height);

        // On a 64-bit target an absolute tolerance of f64::EPSILON would accept zero.
        let expected_imag = 1.0 / height as f64;
        assert_eq!(samples, [(0.5, expected_imag)]);
    }
}
