//! Typst plugin exports for numerical sampling and RGB8 phase portraits.
//!
//! Encode each argument separately with `cbor.encode`. Decode the results of
//! [`eval`] and [`eval_points`] with `cbor`. Pass [`phase_rgb`] bytes directly
//! to Typst's RGB8 image decoder.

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

/// Errors reported to Typst by the plugin exports.
#[derive(Debug, Error)]
pub enum Error {
    /// An argument could not be decoded or a numerical result could not be encoded.
    #[error(transparent)]
    Codec(#[from] codec::CodecError),
    /// Compilation, evaluation or rendering failed.
    #[error(transparent)]
    Evaluation(#[from] EvaluationError),
    /// The expression or parameter name could not be parsed.
    #[error(transparent)]
    Expression(#[from] ExpressionError),
}

/// Evaluate an expression on a Cartesian or polar grid.
///
/// Encode each argument separately as CBOR.
///
/// - `func` and `params` are strings containing the expression and its
///   single parameter name.
/// - `domain` maps `real` and `imag`, or `radius` and `angle`, to increasing
///   `[min, max]` pairs with finite bounds and spans. Radii are nonnegative
///   and angles are in radians.
/// - `resolution` is `[width, height]` in positive integers.
///
/// Each axis includes both endpoints when it has at least two samples.
/// A single sample uses the lower bound. Rows increase in imaginary
/// coordinate or angle, and columns increase in real coordinate or radius.
///
/// Returns a CBOR array of `height` rows, each containing `width` complex
/// values with `re` and `im` fields.
///
/// # Errors
///
/// [`Error::Codec`] covers decoding, domain validation and result encoding.
/// Parsing failures produce [`Error::Expression`]. Compilation failures, zero
/// dimensions, oversized grids and evaluation failures produce [`Error::Evaluation`].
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

/// Render a phase portrait from the same four CBOR arguments as [`eval`].
///
/// The bounds are image edges. Each pixel samples its centre. A single row
/// or column samples the midpoint of its axis. Polar centres use midpoints
/// in radius and angle.
///
/// Returns `width * height * 3` raw RGB8 bytes, with red, green and blue
/// consecutive for each pixel. Rows run from the highest imaginary
/// coordinate or angle downwards. Columns run left to right in increasing
/// real coordinate or radius.
///
/// # Errors
///
/// Decoding and domain validation can return [`Error::Codec`]. Parsing can
/// return [`Error::Expression`]. Zero dimensions, image allocation failures
/// and errors compiling or evaluating the expression return [`Error::Evaluation`].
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
/// Encode `func` and `params` as in [`eval`]. Encode `points` as a separate
/// CBOR array of floating-point `[real, imag]` pairs. For integer coordinates
/// in Typst, use `points.map(pair => pair.map(float))` before encoding.
///
/// Returns a flat CBOR array of complex values with `re` and `im` fields,
/// one per input point in the supplied order, including repeated points.
///
/// # Errors
///
/// Returns [`Error::Codec`] if an argument cannot be decoded or the result
/// cannot be encoded. Parsing can return [`Error::Expression`]. Compilation,
/// result allocation or evaluation can return [`Error::Evaluation`].
#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn eval_points(func: &[u8], params: &[u8], points: &[u8]) -> Result<Vec<u8>, Error> {
    let points: Vec<(f64, f64)> = codec::decode(points)?;
    let mut evaluator = decode_evaluator(func, params)?;
    let values = evaluate_coordinates(&mut evaluator, &points)?;
    Ok(codec::encode(&values)?)
}

/// Decode the two CBOR strings shared by all exports and compile a
/// single-parameter evaluator for this call.
fn decode_evaluator(func: &[u8], param: &[u8]) -> Result<Evaluator, Error> {
    let expression = parse(&codec::decode::<String>(func)?)?;
    let parameter = parse(&codec::decode::<String>(param)?)?;
    Ok(build_evaluator(expression, &[parameter], &[], &[])?)
}

#[cfg(test)]
mod tests;
