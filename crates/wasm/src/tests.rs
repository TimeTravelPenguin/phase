use phase_core::{
    execution::evaluate_expression,
    sampling::{Domain, PolarDomain},
};
use serde_json::{Value, json};

use super::*;

#[test]
fn decoding_cbor_enforces_domain_invariants() {
    let cartesian = codec::encode(&json!({ "real": [2.0, 1.0], "imag": [0.0, 1.0] })).unwrap();
    let polar = codec::encode(&json!({ "radius": [-1.0, 2.0], "angle": [0.0, 1.0] })).unwrap();

    assert!(codec::decode::<Domain>(&cartesian).is_err());
    assert!(codec::decode::<PolarDomain>(&polar).is_err());
    assert!(codec::decode::<GridDomain>(&cartesian).is_err());
    assert!(codec::decode::<GridDomain>(&polar).is_err());
}

#[test]
fn streamed_grid_matches_the_nested_cbor_encoding() {
    let z = codec::encode("z").unwrap();
    for domain in [
        GridDomain::from(Domain::new((-1.0, 1.0), (-1.0, 1.0)).unwrap()),
        GridDomain::from(PolarDomain::new((0.0, 1.0), (-1.0, 1.0)).unwrap()),
    ] {
        let encoded_domain = codec::encode(&domain).unwrap();
        for expr in ["1/z", "if(z, z^2, -1)"] {
            let func = codec::encode(expr).unwrap();
            let mut evaluator =
                build_evaluator(parse(expr).unwrap(), &[parse("z").unwrap()], &[], &[]).unwrap();
            // Cross both an eight-point batch and CBOR's array-header size boundaries.
            for size in [(1, 1), (19, 24), (3, 256)] {
                let rows = evaluate_expression(&mut evaluator, domain.clone(), size).unwrap();
                let actual =
                    eval(&func, &z, &encoded_domain, &codec::encode(&size).unwrap()).unwrap();
                assert_eq!(actual, codec::encode(&rows).unwrap());
            }
        }
    }
}

#[test]
fn oversized_numeric_grid_returns_an_error_at_the_plugin_boundary() {
    let z = codec::encode("z").unwrap();
    let domain = codec::encode(&json!({"real": [0, 1], "imag": [0, 1]})).unwrap();
    let size = codec::encode(&(usize::MAX, 2)).unwrap();
    assert!(matches!(
        eval(&z, &z, &domain, &size),
        Err(Error::Evaluation(EvaluationError::NumericalOutputTooLarge))
    ));
}

#[test]
fn grid_binding_accepts_cartesian_and_polar_domains() {
    let func = codec::encode("z").unwrap();
    let param = codec::encode("z").unwrap();
    let resolution = codec::encode(&(2, 2)).unwrap();
    let cartesian = codec::encode(&json!({"real": [-1.0, 2.0], "imag": [-2.0, 1.0]})).unwrap();
    let polar = codec::encode(&json!({"radius": [1.0, 2.0], "angle": [0.0, 1.0]})).unwrap();

    let result: Value =
        codec::decode(&eval(&func, &param, &cartesian, &resolution).unwrap()).unwrap();
    assert_eq!(result[0][0], json!({"re": -1.0, "im": -2.0}));
    assert_eq!(result[1][1], json!({"re": 2.0, "im": 1.0}));

    let result: Value = codec::decode(&eval(&func, &param, &polar, &resolution).unwrap()).unwrap();
    assert_eq!(result[0][0], json!({"re": 1.0, "im": 0.0}));
    assert_eq!(result[0][1], json!({"re": 2.0, "im": 0.0}));
    assert!((result[1][1]["im"].as_f64().unwrap() - 2.0 * 1.0_f64.sin()).abs() < 1e-12);
}

#[test]
fn points_binding_decodes_pairs_and_returns_flat_complex_values() {
    let func = codec::encode("z + 1i").unwrap();
    let param = codec::encode("z").unwrap();
    let points = codec::encode(&[(2.0, -3.0), (-1.0, 4.0)]).unwrap();
    let result: Value = codec::decode(&eval_points(&func, &param, &points).unwrap()).unwrap();

    assert_eq!(
        result,
        json!([{"re": 2.0, "im": -2.0}, {"re": -1.0, "im": 5.0}])
    );
}

#[test]
fn conditional_selects_a_branch_for_each_sample() {
    let func = codec::encode("if(z, 1, -1)").unwrap();
    let z = codec::encode("z").unwrap();
    let points = codec::encode(&[(0.0, 0.0), (0.0, 1.0), (0.0, 0.0)]).unwrap();
    let result: Value = codec::decode(&eval_points(&func, &z, &points).unwrap()).unwrap();
    assert_eq!(
        result,
        json!([
            {"re": -1.0, "im": 0.0}, {"re": 1.0, "im": 0.0}, {"re": -1.0, "im": 0.0}
        ])
    );
}

/// Call the portrait binding with the separately encoded arguments Typst supplies.
/// The identity function uses the same string for the expression and its parameter.
fn render_identity(domain: &Value, size: (usize, usize)) -> Result<Vec<u8>, Error> {
    let z = codec::encode("z")?;
    let domain = codec::encode(domain)?;
    let resolution = codec::encode(&size)?;

    phase_rgb(&z, &z, &domain, &resolution)
}

/// The square spans −1 to 1 on both axes. The three column centres are
/// −2/3, 0 and 2/3. The outer columns distinguish centres from corners,
/// while the middle column stays on the imaginary axis.
#[test]
fn cartesian_portrait_returns_rgb_pixels_in_image_order() {
    let domain = json!({"real": [-1, 1], "imag": [-1, 1]});

    let bytes = render_identity(&domain, (3, 2)).unwrap();

    let expected = [
        [[0, 255, 98], [128, 255, 0], [255, 157, 0]], // Im = +1/2
        [[0, 98, 255], [128, 0, 255], [255, 0, 157]], // Im = −1/2
    ];

    let pixels = expected.as_flattened();
    assert_eq!(bytes, pixels.as_flattened());
}

/// Two rows divide the quarter turn into 45° cells. The identity function
/// preserves each centre angle as its hue, with the larger angle first.
#[test]
fn polar_portrait_returns_rgb_pixels_in_image_order() {
    let domain = json!({
        "radius": [1, 2],
        "angle": [0, std::f64::consts::FRAC_PI_2]
    });

    let bytes = render_identity(&domain, (1, 2)).unwrap();

    let expected = [
        [223, 255, 0], // 67.5°
        [255, 96, 0],  // 22.5°
    ];

    assert_eq!(bytes, expected.as_flattened());
}

/// A zero width fails grid validation. Two rows of maximum width instead
/// overflow the pixel count before the renderer can allocate the image.
#[test]
fn portrait_rejects_invalid_resolutions() {
    let domain = json!({"real": [-1, 1], "imag": [-1, 1]});

    assert!(matches!(
        render_identity(&domain, (0, 1)),
        Err(Error::Evaluation(EvaluationError::InvalidResolution))
    ));

    assert!(matches!(
        render_identity(&domain, (usize::MAX, 2)),
        Err(Error::Evaluation(EvaluationError::ImageTooLarge))
    ));
}

#[test]
fn malformed_expression_returns_an_error() {
    let malformed = codec::encode("z + (").unwrap();
    let param = codec::encode("z").unwrap();
    let points = codec::encode(&[(0.0, 0.0)]).unwrap();

    assert!(matches!(
        eval_points(&malformed, &param, &points),
        Err(Error::Expression(ExpressionError::Parse(_)))
    ));
}
