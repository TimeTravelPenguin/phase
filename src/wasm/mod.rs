use hashbrown::HashMap;
use symbolica::{domains::float::Complex, evaluate::ExpressionEvaluator, try_parse};

use crate::{
    codec,
    evaluation::{ComplexSimd, GridDomain, build_evaluator, evaluate_expression, evaluate_points},
    expressions::ExpressionError,
};

#[cfg(target_arch = "wasm32")]
use wasm_minimal_protocol::{initiate_protocol, wasm_func};

#[cfg(target_arch = "wasm32")]
initiate_protocol!();

/// Evaluate an expression on a Cartesian or polar grid.
///
/// All arguments are CBOR. `func` and `params` are strings (an expression and
/// its single parameter name). `domain` is a map with either `real` and `imag`
/// bounds or `radius` and `angle` bounds, each encoded as `[min, max]`. Polar
/// angles are in radians. `resolution` specifies the column and row counts.
/// The result encodes rows of complex `{re, im}` values.
#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn eval(
    func: &[u8],
    params: &[u8],
    domain: &[u8],
    resolution: &[u8],
) -> Result<Vec<u8>, crate::Error> {
    let domain: GridDomain = codec::decode(domain)?;
    let resolution: (usize, usize) = codec::decode(resolution)?;

    let mut evaluator = decode_evaluator(func, params)?;
    let result = evaluate_expression(&mut evaluator, domain, resolution)?;

    Ok(codec::encode(&result)?)
}

/// Evaluate an expression at explicitly supplied complex coordinates.
///
/// All arguments are CBOR. `func` and `params` are strings as in [`eval`].
/// `points` is an array of `[real, imag]` pairs. The result is a flat array
/// of complex `{re, im}` values in input order.
#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn eval_points(func: &[u8], params: &[u8], points: &[u8]) -> Result<Vec<u8>, crate::Error> {
    let points: Vec<(f64, f64)> = codec::decode(points)?;
    let points: Vec<_> = points.into_iter().map(Complex::from).collect();

    let mut evaluator = decode_evaluator(func, params)?;
    let result = evaluate_points(&mut evaluator, &points)?;

    Ok(codec::encode(&result)?)
}

fn decode_evaluator(
    func: &[u8],
    params: &[u8],
) -> Result<ExpressionEvaluator<ComplexSimd>, crate::Error> {
    let func: String = codec::decode(func)?;
    let params: String = codec::decode(params)?;
    let func = try_parse!(func).map_err(|err| ExpressionError::Parse(err.to_string()))?;
    let param = try_parse!(params).map_err(|err| ExpressionError::Parse(err.to_string()))?;

    Ok(build_evaluator(func, &[param], HashMap::new(), &[])?)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn grid_binding_accepts_cartesian_and_polar_domains() {
        let func = codec::encode(&"z").unwrap();
        let param = codec::encode(&"z").unwrap();
        let resolution = codec::encode(&(2, 2)).unwrap();
        let cartesian = codec::encode(&json!({"real": [-1.0, 2.0], "imag": [-2.0, 1.0]})).unwrap();
        let polar = codec::encode(&json!({"radius": [1.0, 2.0], "angle": [0.0, 1.0]})).unwrap();

        let result: Value =
            codec::decode(&eval(&func, &param, &cartesian, &resolution).unwrap()).unwrap();
        assert_eq!(result[0][0], json!({"re": -1.0, "im": -2.0}));
        assert_eq!(result[1][1], json!({"re": 2.0, "im": 1.0}));

        let result: Value =
            codec::decode(&eval(&func, &param, &polar, &resolution).unwrap()).unwrap();
        assert_eq!(result[0][0], json!({"re": 1.0, "im": 0.0}));
        assert_eq!(result[0][1], json!({"re": 2.0, "im": 0.0}));
        assert!((result[1][1]["im"].as_f64().unwrap() - 2.0 * 1.0_f64.sin()).abs() < 1e-12);
    }

    #[test]
    fn points_binding_decodes_pairs_and_returns_flat_complex_values() {
        let func = codec::encode(&"z + 1i").unwrap();
        let param = codec::encode(&"z").unwrap();
        let points = codec::encode(&[(2.0, -3.0), (-1.0, 4.0)]).unwrap();
        let result: Value = codec::decode(&eval_points(&func, &param, &points).unwrap()).unwrap();

        assert_eq!(
            result,
            json!([{"re": 2.0, "im": -2.0}, {"re": -1.0, "im": 5.0}])
        );
    }

    #[test]
    fn malformed_expression_returns_an_error() {
        let malformed = codec::encode(&"z + (").unwrap();
        let param = codec::encode(&"z").unwrap();
        let points = codec::encode(&[(0.0, 0.0)]).unwrap();

        assert!(matches!(
            eval_points(&malformed, &param, &points),
            Err(crate::Error::Expression(ExpressionError::Parse(_)))
        ));
    }
}
