use super::*;
use symbolica::{
    parse,
    prelude::{AtomCore, Replacement},
    symbol,
};

use crate::expressions::Function;

fn evaluator(expr: &str) -> Evaluator {
    build_evaluator(parse!(expr), &[parse!("z")], &[], &[]).unwrap()
}

fn scalar_evaluator(expr: &str) -> ExpressionEvaluator<Complex<f64>> {
    parse!(expr)
        .evaluator(&[parse!("z")])
        .build()
        .unwrap()
        .map_coeff(&|c| Complex::new(c.re.to_f64(), c.im.to_f64()))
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
        &[Replacement::new(parse!("a"), parse!("3 + 𝑖"))],
        &functions,
    )
    .unwrap();

    let value = evaluate_point(&mut evaluator, &[Complex::new(1.0, 2.0)]).unwrap();
    assert_eq!(value, Complex::new(0.0, 7.0));
}

#[test]
fn substitutions_apply_simultaneously_in_either_order() {
    let a_to_b = Replacement::new(parse!("a"), parse!("b"));
    let b_to_one = Replacement::new(parse!("b"), 1);

    for rules in [[a_to_b.clone(), b_to_one.clone()], [b_to_one, a_to_b]] {
        let mut evaluator = build_evaluator(parse!("a + b"), &[parse!("b")], &rules, &[]).unwrap();
        let value = evaluate_point(&mut evaluator, &[Complex::new(7.0, 0.0)]).unwrap();
        assert_eq!(value, Complex::new(8.0, 0.0));
    }
}

#[test]
fn overlapping_substitutions_prefer_the_first_match() {
    let exact = Replacement::new(parse!("f(1)"), 3);
    let wildcard = Replacement::new(parse!("f(x_)"), 5);

    for (rules, expected) in [
        ([exact.clone(), wildcard.clone()], 3.0),
        ([wildcard, exact], 5.0),
    ] {
        let mut evaluator = build_evaluator(parse!("f(1)"), &[], &rules, &[]).unwrap();
        let value = evaluate_point(&mut evaluator, &[]).unwrap();
        assert_eq!(value, Complex::new(expected, 0.0));
    }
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
fn streaming_stops_when_the_row_consumer_fails() {
    let mut visited = 0;
    let result = evaluate_rows(&mut evaluator("z"), domain(), (3, 3), |row| {
        assert_eq!(row.len(), 3);
        visited += 1;
        if visited == 2 {
            return Err(EvaluationError::NumericalOutputTooLarge);
        }
        Ok(())
    });
    assert!(matches!(
        result,
        Err(EvaluationError::NumericalOutputTooLarge)
    ));
    assert_eq!(visited, 2);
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

#[cfg(not(target_arch = "wasm32"))]
proptest::proptest! {
    #[test]
    fn polar_rotation_preserves_radius_across_scales(
        exponent in -900i32..=900,
        angle in -8.0f64..8.0,
    ) {
        let radius = 2.0_f64.powi(exponent);
        let domain = PolarDomain::new((radius, 2.0 * radius), (angle, angle + 1.0)).unwrap();
        let samples = evaluate_expression(&mut evaluator("z"), domain, (1, 1)).unwrap();
        let point = samples[0][0];

        // An absolute tolerance could accept a collapsed radius near zero.
        approx::assert_relative_eq!(
            point.re.hypot(point.im),
            radius,
            epsilon = 0.0,
            max_relative = 4.0 * f64::EPSILON
        );
    }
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
        Complex::new(1.0, 0.0),
        Complex::new(0.0, 0.0),
        Complex::new(0.0, -2.0),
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
            Complex::new(1.0, 0.0),
            Complex::new(0.0, 0.0),
            Complex::new(-4.0, 0.0),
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
    for resolution in [(usize::MAX, 1), (1, usize::MAX), (usize::MAX / 2, 3)] {
        assert!(matches!(
            evaluate_expression(&mut evaluator, domain(), resolution),
            Err(EvaluationError::NumericalOutputTooLarge)
        ));
    }

    assert!(evaluate_point(&mut evaluator, &[]).is_err());
    let mut multiple =
        build_evaluator(parse!("z + w"), &[parse!("z"), parse!("w")], &[], &[]).unwrap();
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
    assert!(build_evaluator(parse!("z + missing"), &[parse!("z")], &[], &[]).is_err());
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
fn batches_match_scalar_on_polar_rows_with_tails() {
    let domain = PolarDomain::new((0.0, 2.0), (-1.0, 1.0)).unwrap();
    let expr = "exp(z) + (z^3 + 1) / (z^3 - 1)";
    let mut batched = evaluator(expr);
    assert!(matches!(batched, Evaluator::Batched(_)));
    let mut scalar = Evaluator::Scalar(scalar_evaluator(expr));
    for width in [
        1,
        2,
        BATCH_SIZE - 1,
        BATCH_SIZE,
        BATCH_SIZE + 1,
        2 * BATCH_SIZE,
        2 * BATCH_SIZE + 1,
    ] {
        let expected = evaluate_expression(&mut scalar, domain.clone(), (width, 3)).unwrap();
        let actual = evaluate_expression(&mut batched, domain.clone(), (width, 3)).unwrap();
        assert_eq!(actual.len(), expected.len());
        for (actual_row, expected_row) in actual.iter().zip(&expected) {
            assert_eq!(actual_row.len(), expected_row.len());
            for (&a, &b) in actual_row.iter().zip(expected_row) {
                assert_complex_close(a, b);
            }
        }
    }
}

#[test]
fn batches_match_scalar_complex_evaluation() {
    let points = [
        Complex::new(-2.0, -0.5),
        Complex::new(-0.2, 0.3),
        Complex::new(0.7, -1.2),
        Complex::new(2.0, 0.0),
        Complex::new(0.0, 0.5),
        Complex::new(1.1, -0.01),
        Complex::new(-0.9, 1.25),
        Complex::new(-2.0, -0.5),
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
        let mut scalar = scalar_evaluator(expr);
        let actual = evaluate_batch(&mut evaluator, &[ComplexBatch::from_array(points)])
            .unwrap()
            .to_array();

        for (point, actual) in points.into_iter().zip(actual) {
            assert_complex_close(actual, scalar.evaluate_single(&[point]));
        }
    }
}

#[test]
fn grid_handles_full_batches_tails_and_endpoints() {
    let mut evaluator = evaluator("z^2 + 𝑖");

    for width in 1..=2 * BATCH_SIZE + 1 {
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
fn branch_cuts_and_poles_are_independent_across_samples() {
    let points = [
        Complex::new(-2.0, 0.0),
        Complex::new(-2.0, -0.0),
        Complex::new(0.0, 0.0),
        Complex::new(1.0, 2.0),
        Complex::new(-1.0, -0.0),
        Complex::new(2.0, -1.0),
        Complex::new(0.0, -0.0),
        Complex::new(-2.0, 0.5),
    ];

    for expr in ["1/z", "sqrt(z)", "log(z)"] {
        let mut evaluator = evaluator(expr);
        let mut scalar = scalar_evaluator(expr);
        let actual = evaluate_batch(&mut evaluator, &[ComplexBatch::from_array(points)])
            .unwrap()
            .to_array();

        for (point, actual) in points.into_iter().zip(actual) {
            assert_complex_close(actual, scalar.evaluate_single(&[point]));
        }
    }
}

#[test]
fn division_handles_extreme_ratios_alongside_ordinary_samples() {
    let numerators = [
        Complex::new(1e300, 1e300),
        Complex::new(1e-300, -1e-300),
        Complex::new(1.0, 2.0),
        Complex::new(1e308, 1e308),
        Complex::new(2.0, -1.0),
        Complex::new(-1.0, -3.0),
        Complex::new(0.0, 0.0),
        Complex::new(0.0, 1.0),
    ];
    let denominators = [
        Complex::new(1e300, -1e300),
        Complex::new(1e-300, 1e-300),
        Complex::new(0.0, 0.0),
        Complex::new(2.0, 2.0),
        Complex::new(1.0, 3.0),
        Complex::new(-1.0, 0.0),
        Complex::new(0.0, 1.0),
        Complex::new(0.5, -0.5),
    ];
    let actual =
        (ComplexBatch::from_array(numerators) / ComplexBatch::from_array(denominators)).to_array();

    for idx in 0..BATCH_SIZE {
        assert_complex_close(actual[idx], numerators[idx] / denominators[idx]);
    }
}

#[test]
fn batch_supports_multiple_parameters() {
    let mut evaluator =
        build_evaluator(parse!("z + 𝑖*w"), &[parse!("z"), parse!("w")], &[], &[]).unwrap();
    let values = [
        Complex::new(1.0, 2.0),
        Complex::new(3.0, -4.0),
        Complex::new(-2.0, 0.0),
        Complex::new(0.0, 0.5),
        Complex::new(0.0, 0.0),
        Complex::new(2.0, 3.0),
        Complex::new(0.0, -2.0),
        Complex::new(8.0, 0.0),
    ];
    let actual = evaluate_batch(
        &mut evaluator,
        &[
            ComplexBatch::from_array(values),
            ComplexBatch::splat(Complex::new(2.0, 3.0)),
        ],
    )
    .unwrap()
    .to_array();

    for (actual, value) in actual.into_iter().zip(values) {
        assert_complex_close(actual, value + Complex::new(-3.0, 2.0));
    }
}

#[test]
fn conditional_in_a_function_selects_a_branch_for_each_input_pair() {
    let functions = [Function {
        name: symbol!("pick"),
        args: vec![symbol!("u"), symbol!("v")],
        body: parse!("if(u, v, -v)"),
    }];
    let mut evaluator = build_evaluator(
        parse!("pick(z, w)"),
        &[parse!("z"), parse!("w")],
        &[],
        &functions,
    )
    .unwrap();
    let choose = std::array::from_fn(|i| Complex::new(0.0, (i % 2) as f64));
    let values = std::array::from_fn(|i| Complex::new(i as f64, 1.0));
    let actual = evaluate_batch(
        &mut evaluator,
        &[
            ComplexBatch::from_array(choose),
            ComplexBatch::from_array(values),
        ],
    )
    .unwrap();
    let expected = std::array::from_fn(|i| if i % 2 == 0 { -values[i] } else { values[i] });
    assert_eq!(actual.to_array(), expected);
}

#[test]
fn conditional_in_a_substitution_selects_a_branch_for_each_point() {
    let mut evaluator = build_evaluator(
        parse!("a"),
        &[parse!("z")],
        &[Replacement::new(parse!("a"), parse!("if(z, 1, -1)"))],
        &[],
    )
    .unwrap();
    let points = [Complex::new(0.0, 0.0), Complex::new(0.0, 1.0)];
    assert_eq!(
        evaluate_points(&mut evaluator, &points).unwrap(),
        [Complex::new(-1.0, 0.0), Complex::new(1.0, 0.0)]
    );
}
