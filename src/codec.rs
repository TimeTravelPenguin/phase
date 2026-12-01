use std::io::{self, Write};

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
/// Returns [`CodecError::Cbor`] if `bytes` is not valid CBOR or does not
/// match the shape of `T`.
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, CodecError> {
    ciborium::from_reader(bytes).map_err(|err| CodecError::Cbor(err.to_string()))
}

/// Encodes a value as a CBOR byte buffer.
///
/// # Errors
///
/// Returns [`CodecError::Cbor`] if `value` cannot be serialized.
pub fn encode<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, CodecError> {
    let mut encoder = Encoder::default();
    encoder.push(value)?;
    Ok(encoder.into_bytes())
}

/// Encodes into a growable byte buffer, propagating allocation failures.
#[derive(Default)]
pub(crate) struct Encoder(Vec<u8>);

impl Encoder {
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn array(length: usize) -> Result<Self, CodecError> {
        let mut encoder = Self::default();
        ciborium_ll::Encoder::from(&mut encoder)
            .push(ciborium_ll::Header::Array(Some(length)))
            .map_err(|err| CodecError::Cbor(err.to_string()))?;
        Ok(encoder)
    }

    pub(crate) fn push<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), CodecError> {
        ciborium::into_writer(value, self).map_err(|err| CodecError::Cbor(err.to_string()))
    }

    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

impl Write for Encoder {
    #[inline]
    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.0
            .try_reserve(bytes.len())
            .map_err(|_| io::ErrorKind::OutOfMemory)?;
        self.0.extend_from_slice(bytes);
        Ok(())
    }

    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
