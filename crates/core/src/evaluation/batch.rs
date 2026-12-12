//! Eight independent complex samples per Symbolica evaluator instruction.
use std::array::from_fn;
use std::fmt::{self, Display, Formatter, LowerExp};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use symbolica::prelude::{
    AtomView, Complex, EvaluationDomain, EvaluationInfo, ExternalFunction, Float, FloatLike, Real,
};

/// Number of complex samples evaluated together.
pub const BATCH_SIZE: usize = 8;

/// A batch of complex numbers stored in separate real and imaginary arrays.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComplexBatch {
    pub re: [f64; BATCH_SIZE],
    pub im: [f64; BATCH_SIZE],
}

impl ComplexBatch {
    pub fn new(re: [f64; BATCH_SIZE], im: [f64; BATCH_SIZE]) -> Self {
        Self { re, im }
    }

    pub fn splat(value: Complex<f64>) -> Self {
        Self::new([value.re; BATCH_SIZE], [value.im; BATCH_SIZE])
    }

    pub fn from_array(values: [Complex<f64>; BATCH_SIZE]) -> Self {
        Self::new(values.map(|z| z.re), values.map(|z| z.im))
    }

    pub fn to_array(self) -> [Complex<f64>; BATCH_SIZE] {
        from_fn(|i| self.sample(i))
    }

    pub(super) fn sample(&self, i: usize) -> Complex<f64> {
        Complex::new(self.re[i], self.im[i])
    }

    fn map(self, op: impl Fn(Complex<f64>) -> Complex<f64>) -> Self {
        Self::from_array(from_fn(|i| op(self.sample(i))))
    }

    fn zip(self, other: Self, op: impl Fn(Complex<f64>, Complex<f64>) -> Complex<f64>) -> Self {
        Self::from_array(from_fn(|i| op(self.sample(i), other.sample(i))))
    }
}

impl Display for ComplexBatch {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.to_array())
    }
}

impl LowerExp for ComplexBatch {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;

        for (i, z) in self.to_array().iter().enumerate() {
            if i != 0 {
                f.write_str(", ")?;
            }

            write!(f, "{z:e}")?;
        }

        f.write_str("]")
    }
}

impl Add for ComplexBatch {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(
            from_fn(|i| self.re[i] + rhs.re[i]),
            from_fn(|i| self.im[i] + rhs.im[i]),
        )
    }
}

impl Sub for ComplexBatch {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(
            from_fn(|i| self.re[i] - rhs.re[i]),
            from_fn(|i| self.im[i] - rhs.im[i]),
        )
    }
}

impl Mul for ComplexBatch {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self::new(
            from_fn(|i| self.re[i] * rhs.re[i] - self.im[i] * rhs.im[i]),
            from_fn(|i| self.re[i] * rhs.im[i] + self.im[i] * rhs.re[i]),
        )
    }
}

impl Div for ComplexBatch {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Self) -> Self {
        let norm_sq: [f64; BATCH_SIZE] = from_fn(|i| rhs.re[i] * rhs.re[i] + rhs.im[i] * rhs.im[i]);
        let mut quotient = Self::new(
            from_fn(|i| (self.re[i] * rhs.re[i] + self.im[i] * rhs.im[i]) / norm_sq[i]),
            from_fn(|i| (self.im[i] * rhs.re[i] - self.re[i] * rhs.im[i]) / norm_sq[i]),
        );

        // Use scalar division when squaring the denominator loses its scale
        // or the fast quotient is non-finite.
        for (i, norm) in norm_sq.into_iter().enumerate() {
            if !norm.is_normal() || !quotient.re[i].is_finite() || !quotient.im[i].is_finite() {
                let value = self.sample(i) / rhs.sample(i);

                quotient.re[i] = value.re;
                quotient.im[i] = value.im;
            }
        }

        quotient
    }
}

// Symbolica uses both borrowed operands and assignment operators.
macro_rules! forward_operators {
    ($op:ident, $method:ident, $assign:ident, $assign_method:ident) => {
        impl $op<&Self> for ComplexBatch {
            type Output = Self;

            #[inline]
            fn $method(self, rhs: &Self) -> Self {
                self.$method(*rhs)
            }
        }

        impl $assign for ComplexBatch {
            #[inline]
            fn $assign_method(&mut self, rhs: Self) {
                *self = self.$method(rhs);
            }
        }

        impl $assign<&Self> for ComplexBatch {
            #[inline]
            fn $assign_method(&mut self, rhs: &Self) {
                self.$assign_method(*rhs);
            }
        }
    };
}

forward_operators!(Add, add, AddAssign, add_assign);
forward_operators!(Sub, sub, SubAssign, sub_assign);
forward_operators!(Mul, mul, MulAssign, mul_assign);
forward_operators!(Div, div, DivAssign, div_assign);

impl Neg for ComplexBatch {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self::new(self.re.map(|v| -v), self.im.map(|v| -v))
    }
}

impl FloatLike for ComplexBatch {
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

        // Starting at the base preserves signed zeros and infinities for z^1.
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
        Self::new(from_fn(|_| rng.random()), [0.0; BATCH_SIZE])
    }

    fn is_fully_zero(&self) -> bool {
        self.re == [0.0; BATCH_SIZE] && self.im == [0.0; BATCH_SIZE]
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

impl Real for ComplexBatch {
    scalar_unary!(
        pi, e, euler, phi, norm, sqrt, log, exp, sin, cos, tan, asin, acos, sinh, cosh, tanh,
        asinh, acosh, atanh
    );

    fn i(&self) -> Option<Self> {
        Some(Self::splat(Complex::new(0.0, 1.0)))
    }

    fn conj(&self) -> Self {
        Self::new(self.re, self.im.map(|v| -v))
    }

    fn atan2(&self, other: &Self) -> Self {
        self.zip(*other, |left, right| left.atan2(&right))
    }

    fn powf(&self, exponent: &Self) -> Self {
        self.zip(*exponent, |base, exponent| base.powf(&exponent))
    }
}

impl EvaluationDomain for ComplexBatch {
    const FIXED_PRECISION: Option<u32> = Some(53);

    fn try_from_complex_float(value: Complex<Float>) -> Result<Self, String> {
        Ok(Self::splat(value.to_f64()))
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
            Self::from_array(from_fn(|idx| {
                for (param, arg) in params.iter_mut().zip(args) {
                    *param = arg.sample(idx);
                }

                function(&params)
            }))
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_power_preserves_signed_zeros_and_infinities() {
        let points = [
            Complex::new(0.0, -0.0),
            Complex::new(-0.0, 0.0),
            Complex::new(-2.0, -0.0),
            Complex::new(2.0, 0.0),
            Complex::new(f64::INFINITY, 1.0),
            Complex::new(1.0, f64::NEG_INFINITY),
            Complex::new(1e-300, -1e-300),
            Complex::new(0.5, 3.0),
        ];
        let result = ComplexBatch::from_array(points).pow(1).to_array();
        for (actual, expected) in result.into_iter().zip(points) {
            assert_eq!(actual.re.to_bits(), expected.re.to_bits());
            assert_eq!(actual.im.to_bits(), expected.im.to_bits());
        }
    }
}
