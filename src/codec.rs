use ciborium::{de::from_reader, ser::into_writer};
use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CodecError {
    #[error("CBOR error: {0}")]
    Cbor(String),
}

/// Decodes a CBOR byte buffer into a value of type `T`.
///
/// # Errors
///
/// Returns [`SymbolicEvalError::Cbor`] if `bytes` is not valid CBOR or does not
/// match the shape of `T`.
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, CodecError> {
    from_reader(bytes).map_err(|err| CodecError::Cbor(err.to_string()))
}

/// Encodes a value as a CBOR byte buffer.
///
/// # Errors
///
/// Returns [`SymbolicEvalError::Cbor`] if `value` cannot be serialized.
pub fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, CodecError> {
    let mut out = Vec::new();
    into_writer(value, &mut out).map_err(|err| CodecError::Cbor(err.to_string()))?;

    Ok(out)
}
