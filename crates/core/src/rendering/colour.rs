use symbolica::prelude::Complex;

/// Map a complex output to its portrait colour. An infinite component gives
/// white, otherwise a NaN gives grey and complex zero gives black. Finite
/// nonzero outputs use their argument as a fully saturated hue.
pub fn phase_color(value: Complex<f64>) -> [u8; 3] {
    SampleValue::classify(value).colour().to_rgb8()
}

/// An evaluated output classified before computing an angle or modulus.
/// Only ordinary samples can supply values for contour interpolation.
#[derive(Clone, Copy, Debug)]
enum SampleValue {
    /// A finite, nonzero output with its original magnitude and direction.
    Ordinary(Complex<f64>),
    /// Both components are zero, with either sign.
    Zero,
    /// At least one component is infinite, even if the other is NaN.
    Infinite,
    /// At least one component is NaN and neither is infinite.
    Undefined,
}

impl SampleValue {
    /// Inspect the components directly. Squaring them to test the modulus
    /// could turn a finite, nonzero output into zero or infinity.
    fn classify(value: Complex<f64>) -> Self {
        if value.re.is_infinite() || value.im.is_infinite() {
            Self::Infinite
        } else if value.re.is_nan() || value.im.is_nan() {
            Self::Undefined
        } else if value.re == 0.0 && value.im == 0.0 {
            Self::Zero
        } else {
            Self::Ordinary(value)
        }
    }

    /// Only ordinary samples use the phase hue. Exceptional samples have
    /// fixed colours regardless of their position in the image.
    fn colour(self) -> Rgb {
        match self {
            Self::Ordinary(value) => Rgb::from_phase(value),
            Self::Zero => Rgb::BLACK,
            Self::Infinite => Rgb::WHITE,
            Self::Undefined => Rgb::GREY,
        }
    }
}

/// A colour before byte rounding. Each channel is a finite fraction in
/// `[0, 1]`. Keep running sums separate until the samples have been averaged.
#[derive(Clone, Copy, Debug)]
struct Rgb {
    red: f64,
    green: f64,
    blue: f64,
}

impl Rgb {
    const BLACK: Self = Self::from_grey8(0);
    const WHITE: Self = Self::from_grey8(255);

    /// Preserve 128/255 for averaging. Half intensity only matches it
    /// after rounding an isolated sample to bytes.
    const GREY: Self = Self::from_grey8(128);

    /// A byte divided by 255 always gives a finite channel in `[0, 1]`.
    const fn from_grey8(level: u8) -> Self {
        let channel = level as f64 / 255.0;

        Self {
            red: channel,
            green: channel,
            blue: channel,
        }
    }

    /// Check the channel range in debug builds to catch mistakes in the
    /// colour calculation without silently clipping the result.
    fn new(red: f64, green: f64, blue: f64) -> Self {
        debug_assert!((0.0..=1.0).contains(&red));
        debug_assert!((0.0..=1.0).contains(&green));
        debug_assert!((0.0..=1.0).contains(&blue));

        Self { red, green, blue }
    }

    /// Map a finite, nonzero output to a hue at full saturation and value.
    /// Match Typst by computing the HSV sectors in `f32` before widening
    /// the RGB fractions.
    fn from_phase(value: Complex<f64>) -> Self {
        let degrees = value.im.atan2(value.re).to_degrees() as f32;

        let hue = if degrees < 0.0 {
            degrees + 360.0
        } else {
            degrees
        };

        // The varying channel rises from zero to one in even sectors
        // and falls back to zero in odd sectors.
        let sector = hue / 60.0;
        let position = sector - 2.0 * (sector * 0.5).floor();
        let channel = f64::from(1.0 - (position - 1.0).abs());

        // Adding 360° to a tiny negative angle can round to exactly 360°.
        // Sector six then has the same red hue as sector zero.
        match sector as u8 {
            0 | 6 => Self::new(1.0, channel, 0.0),
            1 => Self::new(channel, 1.0, 0.0),
            2 => Self::new(0.0, 1.0, channel),
            3 => Self::new(0.0, channel, 1.0),
            4 => Self::new(channel, 0.0, 1.0),
            _ => Self::new(1.0, 0.0, channel),
        }
    }

    /// Round each channel once, after the pixel colour is complete.
    fn to_rgb8(self) -> [u8; 3] {
        [self.red, self.green, self.blue].map(|channel| (channel * 255.0).round() as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At 90°, red is exactly halfway between zero and one. Converting
    /// to bytes and back too early would give 128/255 instead of 0.5.
    #[test]
    fn phase_keeps_fractional_channels_until_rgb8_conversion() {
        let colour = Rgb::from_phase(Complex::new(0.0, 1.0));

        assert_eq!(colour.red, 0.5);
        assert_eq!(colour.green, 1.0);
        assert_eq!(colour.blue, 0.0);
    }

    /// Half a byte rounds up to one. This distinguishes our rounding rule
    /// from ties to even, which would also round 127.5 up to 128.
    #[test]
    fn rgb8_conversion_rounds_half_steps_up_in_channel_order() {
        let colour = Rgb::new(0.5 / 255.0, 0.5, 0.75);

        assert_eq!(colour.to_rgb8(), [1, 128, 191]);
    }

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

    /// All four signed representations of complex zero have the same
    /// colour, even though `atan2` gives them different angles.
    #[test]
    fn signed_complex_zeros_are_black() {
        for real in [0.0, -0.0] {
            for imaginary in [0.0, -0.0] {
                let value = Complex::new(real, imaginary);

                assert_eq!(phase_color(value), [0, 0, 0], "value = {value:?}");
            }
        }
    }

    /// An infinite component takes precedence even when the other component
    /// is NaN, as can happen when evaluating a reciprocal at zero.
    #[test]
    fn either_infinite_component_makes_the_sample_white() {
        for infinity in [f64::INFINITY, f64::NEG_INFINITY] {
            for other in [f64::NAN, 0.0, 1.0, f64::INFINITY, f64::NEG_INFINITY] {
                let real_infinite = Complex::new(infinity, other);
                let imaginary_infinite = Complex::new(other, infinity);

                assert_eq!(phase_color(real_infinite), [255; 3], "{real_infinite:?}");
                assert_eq!(
                    phase_color(imaginary_infinite),
                    [255; 3],
                    "{imaginary_infinite:?}"
                );
            }
        }
    }

    /// With no infinity, NaN in either or both components has no usable hue.
    #[test]
    fn nan_without_infinity_is_neutral_grey() {
        for value in [
            Complex::new(f64::NAN, 1.0),
            Complex::new(0.0, f64::NAN),
            Complex::new(f64::NAN, f64::NAN),
        ] {
            assert_eq!(phase_color(value), [128; 3], "value = {value:?}");
        }
    }

    /// A rounded byte alone cannot distinguish 128/255 from 0.5. Check
    /// the fractions that would participate in a weighted average.
    #[test]
    fn undefined_grey_preserves_the_fraction_before_rounding() {
        let colour = SampleValue::Undefined.colour();

        assert_eq!([colour.red, colour.green, colour.blue], [128.0 / 255.0; 3]);
    }

    #[cfg(not(target_arch = "wasm32"))]
    proptest::proptest! {
        /// Preserve the values needed for phase and modulus contours. Bitwise
        /// comparison also catches a changed zero sign on either axis.
        #[test]
        fn ordinary_samples_keep_both_components(
            real in proptest::num::f64::ANY,
            imaginary in proptest::num::f64::ANY,
        ) {
            proptest::prop_assume!(real.is_finite() && imaginary.is_finite());
            proptest::prop_assume!(real != 0.0 || imaginary != 0.0);

            let sample = SampleValue::classify(Complex::new(real, imaginary));

            proptest::prop_assert!(matches!(
                sample,
                SampleValue::Ordinary(value)
                    if value.re.to_bits() == real.to_bits()
                    && value.im.to_bits() == imaginary.to_bits()
            ));
        }
    }
}
