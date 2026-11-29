//! Four independent complex lanes for Symbolica's evaluator.
//!
//! Arithmetic uses `wide`, which selects instructions for the compilation target
//! and provides a portable fallback. Transcendentals use scalar complex lanes:
//! Symbolica's real SIMD domain leaves hyperbolic functions unimplemented, and
//! its generic complex formulas contain scalar branch decisions.

use std::fmt::{self, Display, Formatter, LowerExp};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use symbolica::atom::EvaluationInfo;
use symbolica::evaluate::{EvaluationDomain, ExternalFunction};
use symbolica::prelude::*;
use wide::f64x4;

/// Four complex values stored as separate SIMD real and imaginary components.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ComplexSimd {
    pub re: f64x4,
    pub im: f64x4,
}

impl ComplexSimd {
    pub fn new(re: f64x4, im: f64x4) -> Self {
        Self { re, im }
    }

    pub fn splat(value: Complex<f64>) -> Self {
        Self::new(f64x4::splat(value.re), f64x4::splat(value.im))
    }

    pub fn from_array(values: [Complex<f64>; 4]) -> Self {
        Self::new(
            f64x4::new(values.map(|value| value.re)),
            f64x4::new(values.map(|value| value.im)),
        )
    }

    pub fn to_array(self) -> [Complex<f64>; 4] {
        let real = self.re.to_array();
        let imag = self.im.to_array();
        std::array::from_fn(|idx| Complex::new(real[idx], imag[idx]))
    }

    fn map(self, operation: impl Fn(Complex<f64>) -> Complex<f64>) -> Self {
        Self::from_array(self.to_array().map(operation))
    }

    fn zip(
        self,
        other: Self,
        operation: impl Fn(Complex<f64>, Complex<f64>) -> Complex<f64>,
    ) -> Self {
        let left = self.to_array();
        let right = other.to_array();
        Self::from_array(std::array::from_fn(|idx| operation(left[idx], right[idx])))
    }
}

impl Display for ComplexSimd {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?}", self.to_array())
    }
}

impl LowerExp for ComplexSimd {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:e}", Complex::new(self.re, self.im))
    }
}

macro_rules! arithmetic {
    ($trait:ident, $method:ident, $assign_trait:ident, $assign_method:ident, $operation:expr) => {
        impl $trait for ComplexSimd {
            type Output = Self;

            #[inline]
            fn $method(self, rhs: Self) -> Self {
                ($operation)(self, rhs)
            }
        }

        impl $trait<&Self> for ComplexSimd {
            type Output = Self;

            #[inline]
            fn $method(self, rhs: &Self) -> Self {
                self.$method(*rhs)
            }
        }

        impl $assign_trait for ComplexSimd {
            #[inline]
            fn $assign_method(&mut self, rhs: Self) {
                *self = self.$method(rhs);
            }
        }

        impl $assign_trait<&Self> for ComplexSimd {
            #[inline]
            fn $assign_method(&mut self, rhs: &Self) {
                *self = self.$method(*rhs);
            }
        }
    };
}

arithmetic!(
    Add,
    add,
    AddAssign,
    add_assign,
    |left: ComplexSimd, right: ComplexSimd| {
        ComplexSimd::new(left.re + right.re, left.im + right.im)
    }
);

arithmetic!(
    Sub,
    sub,
    SubAssign,
    sub_assign,
    |left: ComplexSimd, right: ComplexSimd| {
        ComplexSimd::new(left.re - right.re, left.im - right.im)
    }
);

arithmetic!(
    Mul,
    mul,
    MulAssign,
    mul_assign,
    |left: ComplexSimd, right: ComplexSimd| {
        ComplexSimd::new(
            left.re * right.re - left.im * right.im,
            left.re * right.im + left.im * right.re,
        )
    }
);

arithmetic!(
    Div,
    div,
    DivAssign,
    div_assign,
    |left: ComplexSimd, right: ComplexSimd| {
        let norm = right.re * right.re + right.im * right.im;
        let result = ComplexSimd::new(
            (left.re * right.re + left.im * right.im) / norm,
            (left.im * right.re - left.re * right.im) / norm,
        );

        // Restore scalar range handling only for exceptional lanes, keeping an
        // overflowing/underflowing denominator from corrupting a finite ratio.
        let norms = norm.to_array();
        let mut values = result.to_array();
        let regular: [bool; 4] = std::array::from_fn(|idx| {
            norms[idx].is_normal() && values[idx].re.is_finite() && values[idx].im.is_finite()
        });

        if regular.iter().all(|regular| *regular) {
            return result;
        }

        let numerators = left.to_array();
        let denominators = right.to_array();

        for idx in 0..4 {
            if !regular[idx] {
                values[idx] = numerators[idx] / denominators[idx];
            }
        }

        ComplexSimd::from_array(values)
    }
);

impl Neg for ComplexSimd {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

impl FloatLike for ComplexSimd {
    fn set_from(&mut self, other: &Self) {
        *self = *other;
    }

    fn mul_add(&self, multiplier: &Self, addend: &Self) -> Self {
        *self * multiplier + addend
    }

    fn neg(&self) -> Self {
        -*self
    }

    fn zero(&self) -> Self {
        Self::new_zero()
    }

    fn nan(&self) -> Option<Self> {
        Some(Self::splat(Complex::new(f64::NAN, f64::NAN)))
    }

    fn new_zero() -> Self {
        Self::default()
    }

    fn one(&self) -> Self {
        Self::splat(Complex::new(1.0, 0.0))
    }

    fn pow(&self, mut exponent: u64) -> Self {
        if exponent == 0 {
            return self.one();
        }

        // Start from the value rather than multiplying by an identity, which
        // would change signed zeros and can introduce NaNs for infinite lanes.
        let mut result = *self;
        let mut base = *self;
        exponent -= 1;

        while exponent != 0 {
            if exponent & 1 != 0 {
                result *= base;
            }

            exponent >>= 1;

            if exponent != 0 {
                base *= base;
            }
        }

        result
    }

    fn inv(&self) -> Self {
        self.one() / self
    }

    fn from_usize(&self, value: usize) -> Self {
        Self::splat(Complex::new(value as f64, 0.0))
    }

    fn from_i64(&self, value: i64) -> Self {
        Self::splat(Complex::new(value as f64, 0.0))
    }

    fn get_precision(&self) -> u32 {
        53
    }

    fn set_precision(&mut self, _precision: u32) {}

    fn get_epsilon(&self) -> f64 {
        f64::EPSILON / 2.0
    }

    fn fixed_precision(&self) -> bool {
        true
    }

    fn sample_unit<R: symbolica::rand::Rng + ?Sized>(&self, rng: &mut R) -> Self {
        Self::from_array(std::array::from_fn(|_| Complex::new(rng.random(), 0.0)))
    }

    fn is_fully_zero(&self) -> bool {
        self.re == f64x4::ZERO && self.im == f64x4::ZERO
    }
}

macro_rules! scalar_unary {
    ($($method:ident),* $(,)?) => {
        $(
            fn $method(&self) -> Self {
                self.map(|value| Real::$method(&value))
            }
        )*
    };
}

impl Real for ComplexSimd {
    scalar_unary!(
        pi, e, euler, phi, norm, sqrt, log, exp, sin, cos, tan, asin, acos, sinh, cosh, tanh,
        asinh, acosh, atanh
    );

    fn i(&self) -> Option<Self> {
        Some(Self::splat(Complex::new(0.0, 1.0)))
    }

    fn conj(&self) -> Self {
        Self::new(self.re, -self.im)
    }

    fn atan2(&self, other: &Self) -> Self {
        self.zip(*other, |left, right| left.atan2(&right))
    }

    fn powf(&self, exponent: &Self) -> Self {
        self.zip(*exponent, |base, exponent| base.powf(&exponent))
    }
}

impl EvaluationDomain for ComplexSimd {
    const FIXED_PRECISION: Option<u32> = Some(53);

    fn try_from_complex_float(value: Complex<Float>) -> Result<Self, String> {
        Ok(Self::splat(Complex::new(
            value.re.to_f64(),
            value.im.to_f64(),
        )))
    }

    fn resolve_function(
        tags: &[AtomView],
        info: &EvaluationInfo,
    ) -> Option<Box<dyn ExternalFunction<Self>>> {
        if let Some(function) = info.get_evaluator::<Self>(tags) {
            return Some(function);
        }

        let function = Complex::<f64>::resolve_function(tags, info)?;
        Some(Box::new(move |args: &[Self]| {
            let mut params = vec![Complex::new(0.0, 0.0); args.len()];
            Self::from_array(std::array::from_fn(|idx| {
                for (param, arg) in params.iter_mut().zip(args) {
                    *param = arg.to_array()[idx];
                }

                function(&params)
            }))
        }))
    }
}
