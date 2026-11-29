use hashbrown::HashMap;
use symbolica::prelude::*;
use thiserror::Error;

use crate::expressions::Function;

mod domain;
mod simd;
pub use domain::{Domain, GridDomain, PolarDomain};
pub use simd::ComplexSimd;

#[derive(Debug, Error)]
pub enum EvaluationError {
    /// Numerical evaluation of a compiled expression failed.
    #[error("Evaluation error: {0}")]
    Evaluation(#[from] symbolica::evaluate::EvaluationError),
    /// The domain is invalid (e.g., the real or imaginary range is empty).
    #[error("Invalid domain: {0}")]
    InvalidDomain(String),
    #[error("Invalid resolution: both dimensions must be nonzero")]
    InvalidResolution,
}

/// Compile an expression with substitutions and user-defined functions.
///
/// Coefficients are broadcast to four complex lanes. `ComplexSimd` supplies
/// the local evaluation domain missing from Symbolica for `Complex<f64x4>`.
pub fn build_evaluator(
    expr: Atom,
    params: &[Atom],
    substitutions: HashMap<Atom, Atom>,
    functions: &[Function],
) -> Result<ExpressionEvaluator<ComplexSimd>, EvaluationError> {
    let mut expr = expr;

    for (param, substitution) in substitutions {
        expr = expr.replace(param).with(substitution);
    }

    let mut evaluator = expr.evaluator(params);

    for func in functions {
        evaluator = evaluator.add_function(func.name, func.args.clone(), func.body.clone())?;
    }

    Ok(evaluator
        .build()?
        .map_coeff(&|coeff| ComplexSimd::splat(Complex::new(coeff.re.to_f64(), coeff.im.to_f64()))))
}

/// Evaluate one point, with values in the order supplied to `build_evaluator`.
///
/// Symbolica mutates its reusable evaluation workspace on each call.
pub fn evaluate_point(
    evaluator: &mut ExpressionEvaluator<ComplexSimd>,
    params: &[Complex<f64>],
) -> Result<Complex<f64>, EvaluationError> {
    let params: Vec<_> = params.iter().copied().map(ComplexSimd::splat).collect();
    Ok(evaluate_batch(evaluator, &params)?.to_array()[0])
}

/// Evaluate four independent points, with each parameter stored in four lanes.
pub fn evaluate_batch(
    evaluator: &mut ExpressionEvaluator<ComplexSimd>,
    params: &[ComplexSimd],
) -> Result<ComplexSimd, EvaluationError> {
    let mut output = [ComplexSimd::default()];
    evaluator.try_evaluate(params, &mut output)?;
    Ok(output[0])
}

/// Evaluate an expression with one complex parameter at the supplied points.
/// Results preserve the order of the input, including repeated points.
pub fn evaluate_points(
    evaluator: &mut ExpressionEvaluator<ComplexSimd>,
    points: &[Complex<f64>],
) -> Result<Vec<Complex<f64>>, EvaluationError> {
    validate_single_parameter(evaluator)?;
    evaluate_samples(evaluator, points.len(), |idx| points[idx])
}

/// Sample a single complex parameter over a closed Cartesian or polar domain.
///
/// Cartesian resolution is `(real_count, imag_count)` with one row per imaginary
/// coordinate. Polar resolution is `(radius_count, angle_count)` with one row
/// per angle, in radians. Both endpoints are included when an axis has at least
/// two samples. A single sample uses the lower bound.
/// Non-finite expression results (for example at poles) are preserved.
pub fn evaluate_expression(
    evaluator: &mut ExpressionEvaluator<ComplexSimd>,
    domain: impl Into<GridDomain>,
    resolution: (usize, usize),
) -> Result<Vec<Vec<Complex<f64>>>, EvaluationError> {
    let (width, height) = resolution;

    if width == 0 || height == 0 {
        return Err(EvaluationError::InvalidResolution);
    }

    validate_single_parameter(evaluator)?;

    match domain.into() {
        GridDomain::Cartesian(domain) => evaluate_grid(
            evaluator,
            (domain.real(), domain.imag()),
            resolution,
            |imag| move |real| Complex::new(real, imag),
        ),
        GridDomain::Polar(domain) => evaluate_grid(
            evaluator,
            (domain.radius(), domain.angle()),
            resolution,
            |angle| {
                let (sin, cos) = angle.sin_cos();
                move |radius| Complex::new(radius * cos, radius * sin)
            },
        ),
    }
}

fn validate_single_parameter(
    evaluator: &ExpressionEvaluator<ComplexSimd>,
) -> Result<(), EvaluationError> {
    if evaluator.get_input_len() != 1 {
        return Err(
            symbolica::evaluate::EvaluationError::InvalidParameterCount {
                expected: evaluator.get_input_len(),
                actual: 1,
            }
            .into(),
        );
    }

    if evaluator.get_output_len() != 1 {
        return Err(symbolica::evaluate::EvaluationError::InvalidOutputCount {
            expected: evaluator.get_output_len(),
            actual: 1,
        }
        .into());
    }

    Ok(())
}

fn evaluate_grid<Row>(
    evaluator: &mut ExpressionEvaluator<ComplexSimd>,
    (column_bounds, row_bounds): ((f64, f64), (f64, f64)),
    (width, height): (usize, usize),
    row_at: impl Fn(f64) -> Row,
) -> Result<Vec<Vec<Complex<f64>>>, EvaluationError>
where
    Row: Fn(f64) -> Complex<f64>,
{
    let column_at = axis_samples(column_bounds, width);
    let row_coordinate = axis_samples(row_bounds, height);
    let mut results = Vec::with_capacity(height);

    for row_idx in 0..height {
        let point_at = row_at(row_coordinate(row_idx));
        let row = evaluate_samples(evaluator, width, |column_idx| {
            point_at(column_at(column_idx))
        })?;
        results.push(row);
    }

    Ok(results)
}

fn axis_samples((min, max): (f64, f64), count: usize) -> impl Fn(usize) -> f64 {
    let step = (max - min) / (count - 1).max(1) as f64;
    move |idx| {
        if idx == 0 {
            min
        } else if idx == count - 1 {
            max
        } else {
            min + idx as f64 * step
        }
    }
}

fn evaluate_samples(
    evaluator: &mut ExpressionEvaluator<ComplexSimd>,
    count: usize,
    point_at: impl Fn(usize) -> Complex<f64>,
) -> Result<Vec<Complex<f64>>, EvaluationError> {
    let mut results = Vec::with_capacity(count);

    for batch_start in (0..count).step_by(4) {
        let lane_count = (count - batch_start).min(4);
        let points = std::array::from_fn(|lane_idx| {
            // Repeat the last valid point in unused lanes of the final batch.
            point_at(batch_start + lane_idx.min(lane_count - 1))
        });

        let values = evaluate_batch(evaluator, &[ComplexSimd::from_array(points)])?;
        results.extend_from_slice(&values.to_array()[..lane_count]);
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evaluator(expr: &str) -> ExpressionEvaluator<ComplexSimd> {
        build_evaluator(parse!(expr), &[parse!("z")], HashMap::new(), &[]).unwrap()
    }

    fn domain() -> Domain {
        Domain::new((-1.0, 2.0), (-2.0, 2.0)).unwrap()
    }

    #[test]
    fn complex_coefficients_functions_and_substitutions() {
        let functions = [Function {
            name: symbol!("f"),
            args: vec![symbol!("u")],
            body: parse!("u^2 + 2*𝑖"),
        }];

        let mut evaluator = build_evaluator(
            parse!("f(z) + a"),
            &[parse!("z")],
            HashMap::from([(parse!("a"), parse!("3 + 𝑖"))]),
            &functions,
        )
        .unwrap();

        let value = evaluate_point(&mut evaluator, &[Complex::new(1.0, 2.0)]).unwrap();
        assert_eq!(value, Complex::new(0.0, 7.0));
    }

    #[test]
    fn rectangular_grid_preserves_complex_values_and_can_be_reused() {
        let mut evaluator = evaluator("z");
        let results = evaluate_expression(&mut evaluator, domain(), (3, 2)).unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(
            results[0],
            vec![
                Complex::new(-1.0, -2.0),
                Complex::new(0.5, -2.0),
                Complex::new(2.0, -2.0)
            ]
        );
        assert_eq!(results[1][2], Complex::new(2.0, 2.0));
        assert_eq!(
            evaluate_expression(&mut evaluator, domain(), (1, 1)).unwrap(),
            vec![vec![Complex::new(-1.0, -2.0)]]
        );
    }

    #[test]
    fn polar_grid_samples_radii_per_angle() {
        use std::f64::consts::{FRAC_PI_2, PI};

        let mut evaluator = evaluator("z + 1i");
        let domain = PolarDomain::new((0.0, 2.0), (0.0, PI)).unwrap();
        let results = evaluate_expression(&mut evaluator, domain, (5, 3)).unwrap();
        assert_eq!(results.len(), 3);

        for (row, (cos, sin)) in results.iter().zip([(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)]) {
            assert_eq!(row.len(), 5);

            for (actual, radius) in row.iter().zip([0.0, 0.5, 1.0, 1.5, 2.0]) {
                assert_complex_close(*actual, Complex::new(radius * cos, 1.0 + radius * sin));
            }
        }

        let domain = PolarDomain::new((2.0, 3.0), (-FRAC_PI_2, FRAC_PI_2)).unwrap();
        let single = evaluate_expression(&mut evaluator, domain, (1, 1)).unwrap();
        assert_complex_close(single[0][0], Complex::new(0.0, -1.0));
    }

    #[test]
    fn explicit_points_preserve_order_and_repeats_across_batches() {
        let mut evaluator = evaluator("z^2");
        let points = [
            Complex::new(2.0, 1.0),
            Complex::new(0.0, 1.0),
            Complex::new(-3.0, 0.0),
            Complex::new(1.0, -1.0),
            Complex::new(2.0, 1.0),
        ];
        assert_eq!(
            evaluate_points(&mut evaluator, &points).unwrap(),
            [
                Complex::new(3.0, 4.0),
                Complex::new(-1.0, 0.0),
                Complex::new(9.0, 0.0),
                Complex::new(0.0, -2.0),
                Complex::new(3.0, 4.0),
            ]
        );
        assert!(evaluate_points(&mut evaluator, &[]).unwrap().is_empty());
    }

    #[test]
    fn domain_preserves_valid_bounds() {
        let domain = domain();
        assert_eq!(domain.real(), (-1.0, 2.0));
        assert_eq!(domain.imag(), (-2.0, 2.0));
    }

    #[test]
    fn domain_rejects_invalid_bounds() {
        let valid = domain();

        for bounds in [
            (0.0, 0.0),
            (1.0, -1.0),
            (f64::NAN, 1.0),
            (0.0, f64::NAN),
            (f64::NEG_INFINITY, 1.0),
            (0.0, f64::INFINITY),
            (-f64::MAX, f64::MAX),
        ] {
            for result in [
                Domain::new(bounds, valid.imag()),
                Domain::new(valid.real(), bounds),
            ] {
                assert!(matches!(result, Err(EvaluationError::InvalidDomain(_))));
            }
        }
    }

    #[test]
    fn polar_domain_rejects_invalid_radii_and_angles() {
        for (radius, angle) in [
            ((-1.0, 2.0), (0.0, 1.0)),
            ((2.0, 1.0), (0.0, 1.0)),
            ((0.0, 1.0), (2.0, 1.0)),
            ((0.0, 1.0), (0.0, f64::INFINITY)),
        ] {
            assert!(matches!(
                PolarDomain::new(radius, angle),
                Err(EvaluationError::InvalidDomain(_))
            ));
        }
    }

    #[test]
    fn invalid_grid_inputs_return_errors() {
        let mut evaluator = evaluator("z");

        for resolution in [(0, 2), (2, 0), (0, 0)] {
            assert!(matches!(
                evaluate_expression(&mut evaluator, domain(), resolution),
                Err(EvaluationError::InvalidResolution)
            ));
        }

        assert!(evaluate_point(&mut evaluator, &[]).is_err());
        let mut multiple = build_evaluator(
            parse!("z + w"),
            &[parse!("z"), parse!("w")],
            HashMap::new(),
            &[],
        )
        .unwrap();
        assert!(evaluate_expression(&mut multiple, domain(), (2, 2)).is_err());
        assert!(evaluate_points(&mut multiple, &[]).is_err());
        assert_eq!(
            evaluate_point(
                &mut multiple,
                &[Complex::new(1.0, 2.0), Complex::new(3.0, 4.0)]
            )
            .unwrap(),
            Complex::new(4.0, 6.0)
        );
    }

    #[test]
    fn unknown_variables_fail_compilation() {
        assert!(
            build_evaluator(parse!("z + missing"), &[parse!("z")], HashMap::new(), &[]).is_err()
        );
    }

    fn assert_complex_close(actual: Complex<f64>, expected: Complex<f64>) {
        for (actual, expected) in [(actual.re, expected.re), (actual.im, expected.im)] {
            if expected.is_nan() {
                assert!(actual.is_nan());
            } else if expected.is_infinite() {
                assert_eq!(actual, expected);
            } else {
                assert!(
                    (actual - expected).abs() <= 1e-12 * expected.abs().max(1.0),
                    "actual {actual}, expected {expected}"
                );
            }
        }
    }

    #[test]
    fn simd_batches_match_scalar_complex_evaluation() {
        let points = [
            Complex::new(-2.0, -0.5),
            Complex::new(-0.2, 0.3),
            Complex::new(0.7, -1.2),
            Complex::new(2.0, 0.0),
        ];

        for expr in [
            "z^5 + (2 + 3*𝑖)*z - 1",
            "1/z + z^(-3)",
            "exp(z) + sin(z) + cos(z) + tan(z)",
            "log(z) + sqrt(z) + z^(1/3)",
            "sinh(z) + cosh(z) + tanh(z)",
            "asin(z) + acos(z) + asinh(z) + acosh(z) + atanh(z)",
        ] {
            let mut evaluator = evaluator(expr);
            let mut scalar = evaluator.clone().map_coeff(&|coeff| coeff.to_array()[0]);
            let actual = evaluate_batch(&mut evaluator, &[ComplexSimd::from_array(points)])
                .unwrap()
                .to_array();

            for (point, actual) in points.into_iter().zip(actual) {
                assert_complex_close(actual, scalar.evaluate_single(&[point]));
            }
        }
    }

    #[test]
    fn simd_grid_handles_full_batches_tails_and_endpoints() {
        let mut evaluator = evaluator("z^2 + 𝑖");

        for width in 1..=9 {
            let results = evaluate_expression(&mut evaluator, domain(), (width, 3)).unwrap();
            assert_eq!(results.len(), 3);

            for (row_idx, row) in results.iter().enumerate() {
                assert_eq!(row.len(), width);

                for (col_idx, actual) in row.iter().enumerate() {
                    let real = -1.0 + 3.0 * col_idx as f64 / (width - 1).max(1) as f64;
                    let imag = -2.0 + 2.0 * row_idx as f64;
                    assert_complex_close(
                        *actual,
                        Complex::new(real * real - imag * imag, 2.0 * real * imag + 1.0),
                    );
                }
            }
        }

        let mut identity = self::evaluator("z");
        let domain = Domain::new((0.1, 0.9), (-0.7, 0.3)).unwrap();
        let results = evaluate_expression(&mut identity, domain.clone(), (7, 5)).unwrap();
        assert_eq!(
            results[0][0],
            Complex::new(domain.real().0, domain.imag().0)
        );
        assert_eq!(
            results[4][6],
            Complex::new(domain.real().1, domain.imag().1)
        );
    }

    #[test]
    fn simd_lanes_keep_branch_cuts_and_poles_independent() {
        let points = [
            Complex::new(-2.0, 0.0),
            Complex::new(-2.0, -0.0),
            Complex::new(0.0, 0.0),
            Complex::new(1.0, 2.0),
        ];

        for expr in ["1/z", "sqrt(z)", "log(z)"] {
            let mut evaluator = evaluator(expr);
            let mut scalar = evaluator.clone().map_coeff(&|coeff| coeff.to_array()[0]);
            let actual = evaluate_batch(&mut evaluator, &[ComplexSimd::from_array(points)])
                .unwrap()
                .to_array();

            for (point, actual) in points.into_iter().zip(actual) {
                assert_complex_close(actual, scalar.evaluate_single(&[point]));
            }
        }
    }

    #[test]
    fn simd_division_preserves_extreme_ratios_and_other_lanes() {
        let numerators = [
            Complex::new(1e300, 1e300),
            Complex::new(1e-300, -1e-300),
            Complex::new(1.0, 2.0),
            Complex::new(1e308, 1e308),
        ];
        let denominators = [
            Complex::new(1e300, -1e300),
            Complex::new(1e-300, 1e-300),
            Complex::new(0.0, 0.0),
            Complex::new(2.0, 2.0),
        ];
        let actual = (ComplexSimd::from_array(numerators) / ComplexSimd::from_array(denominators))
            .to_array();

        for idx in 0..4 {
            assert_complex_close(actual[idx], numerators[idx] / denominators[idx]);
        }
    }

    #[test]
    fn simd_batch_supports_multiple_parameters() {
        let mut evaluator = build_evaluator(
            parse!("z + 𝑖*w"),
            &[parse!("z"), parse!("w")],
            HashMap::new(),
            &[],
        )
        .unwrap();
        let values = [
            Complex::new(1.0, 2.0),
            Complex::new(3.0, -4.0),
            Complex::new(-2.0, 0.0),
            Complex::new(0.0, 0.5),
        ];
        let actual = evaluate_batch(
            &mut evaluator,
            &[
                ComplexSimd::from_array(values),
                ComplexSimd::splat(Complex::new(2.0, 3.0)),
            ],
        )
        .unwrap()
        .to_array();

        for (actual, value) in actual.into_iter().zip(values) {
            assert_complex_close(actual, value + Complex::new(-3.0, 2.0));
        }
    }
}
