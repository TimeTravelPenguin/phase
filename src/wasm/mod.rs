use hashbrown::HashMap;
use symbolica::{function, parse};
use wasm_minimal_protocol::wasm_func;

use crate::{
    codec,
    evaluation::{Domain, build_evaluator, evaluate_expression},
};

#[cfg(target_arch = "wasm32")]
use wasm_minimal_protocol::initiate_protocol;

#[cfg(target_arch = "wasm32")]
initiate_protocol!();

#[cfg_attr(target_arch = "wasm32", wasm_func)]
pub fn eval(
    func: &[u8],
    params: &[u8],
    domain: &[u8],
    resolution: &[u8],
) -> Result<Vec<u8>, crate::Error> {
    let func: String = codec::decode(func)?;
    let params: String = codec::decode(params)?;
    let domain: Domain = codec::decode(domain)?;
    let resolution: (usize, usize) = codec::decode(resolution)?;

    let mut evaluator = build_evaluator(parse!(func), &[parse!(params)], HashMap::new(), &[])?;
    let result = evaluate_expression(&mut evaluator, domain, resolution)?;

    Ok(codec::encode(&result)?)
}
