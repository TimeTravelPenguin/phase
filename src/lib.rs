use thiserror::Error;

pub mod codec;
pub mod expressions;

#[cfg(target_arch = "wasm32")]
use wasm_minimal_protocol::initiate_protocol;

#[cfg(target_arch = "wasm32")]
initiate_protocol!();

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Codec(#[from] codec::CodecError),
}
