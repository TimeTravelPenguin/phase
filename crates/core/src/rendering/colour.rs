use symbolica::prelude::Complex;

/// Map the argument of a complex number to a fully saturated RGB8 colour.
pub fn phase_color(value: Complex<f64>) -> [u8; 3] {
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

    /// Wrapping the negative angle leaves blue just below 67.5. For the
    /// second point, Typst's `f32` hue rounds to 90°, putting red at 127.5.
    /// Keeping the angle in `f64` throughout would give a red byte of 127.
    #[test]
    fn phase_color_matches_typst_at_rounding_boundaries() {
        let below_real_axis = Complex::new(1.1551157831390042, -0.3286584907477327);
        let left_of_imaginary_axis = Complex::new(-1e-8, 1.0);

        assert_eq!(phase_color(below_real_axis), [255, 0, 67]);
        assert_eq!(phase_color(left_of_imaginary_axis), [128, 255, 0]);
    }

    /// Equal positive components give a 45° hue even when the squared
    /// modulus would underflow to zero or overflow to infinity.
    #[test]
    fn phase_color_preserves_hue_at_finite_extremes() {
        for component in [f64::from_bits(1), f64::MAX] {
            let value = Complex::new(component, component);

            assert_eq!(
                phase_color(value),
                [255, 191, 0],
                "component = {component:e}"
            );
        }
    }

    /// Record how the current angle calculation colours signed zero, NaN
    /// and infinity separately from the finite hues we want to preserve.
    #[test]
    fn phase_color_records_current_exceptional_colours() {
        for (value, expected) in [
            (Complex::new(0.0, 0.0), [255, 0, 0]),
            (Complex::new(-0.0, 0.0), [0, 255, 255]),
            (Complex::new(f64::NAN, 1.0), [255, 0, 0]),
            (Complex::new(f64::INFINITY, f64::INFINITY), [255, 191, 0]),
        ] {
            assert_eq!(phase_color(value), expected, "value = {value:?}");
        }
    }
}
