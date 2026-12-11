//! Typst plugin exports for numerical sampling and RGB8 phase portraits.

use phase_core::{
    evaluation::{EvaluationError, Evaluator, build_evaluator, evaluate_coordinates},
    execution::evaluate_rows,
    expressions::{ExpressionError, parse},
    rendering::render_phase_rgb,
    sampling::GridDomain,
};
use thiserror::Error;

#[cfg(target_arch = "wasm32")]
use wasm_minimal_protocol::{initiate_protocol, wasm_func};

#[cfg(target_arch = "wasm32")]
initiate_protocol!();

mod codec;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod random;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Codec(#[from] codec::CodecError),
    #[error(transparent)]
    Evaluation(#[from] EvaluationError),
    #[error(transparent)]
    Expression(#[from] ExpressionError),
}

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
) -> Result<Vec<u8>, Error> {
    let domain: GridDomain = codec::decode(domain)?;
    let resolution: (usize, usize) = codec::decode(resolution)?;
    let mut evaluator = decode_evaluator(func, params)?;

    // The outer array has a known length. Encode each row as soon as it is ready.
    let mut encoder = codec::Encoder::array(resolution.1)?;
    evaluate_rows(&mut evaluator, domain, resolution, |row| {
        encoder.push(row).map_err(Error::from)
    })?;
    Ok(encoder.into_bytes())
}

/// Render a phase portrait with the same CBOR inputs as [`eval`].
/// Returns exactly `width * height * 3` raw RGB8 bytes in image row order.
#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn phase_rgb(
    func: &[u8],
    params: &[u8],
    domain: &[u8],
    resolution: &[u8],
) -> Result<Vec<u8>, Error> {
    let domain: GridDomain = codec::decode(domain)?;
    let resolution = codec::decode(resolution)?;
    let mut evaluator = decode_evaluator(func, params)?;
    Ok(render_phase_rgb(&mut evaluator, domain, resolution)?)
}

/// Evaluate an expression at explicitly supplied complex coordinates.
///
/// All arguments are CBOR. `func` and `params` are strings as in [`eval`].
/// `points` is an array of `[real, imag]` pairs. The result is a flat array
/// of complex `{re, im}` values in input order.
#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn eval_points(func: &[u8], params: &[u8], points: &[u8]) -> Result<Vec<u8>, Error> {
    let points: Vec<(f64, f64)> = codec::decode(points)?;
    let mut evaluator = decode_evaluator(func, params)?;
    let values = evaluate_coordinates(&mut evaluator, &points)?;
    Ok(codec::encode(&values)?)
}

fn decode_evaluator(func: &[u8], param: &[u8]) -> Result<Evaluator, Error> {
    let expression = parse(&codec::decode::<String>(func)?)?;
    let parameter = parse(&codec::decode::<String>(param)?)?;
    Ok(build_evaluator(expression, &[parameter], &[], &[])?)
}

#[cfg(test)]
mod tests;
