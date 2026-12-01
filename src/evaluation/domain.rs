use serde::{Deserialize, Deserializer, Serialize, de};

use super::EvaluationError;

/// A rectangular domain with finite, strictly increasing real and imaginary bounds.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Domain {
    real: (f64, f64),
    imag: (f64, f64),
}

impl Domain {
    pub fn new(real: (f64, f64), imag: (f64, f64)) -> Result<Self, EvaluationError> {
        validate_bounds("real", real)?;
        validate_bounds("imaginary", imag)?;

        Ok(Self { real, imag })
    }

    pub fn real(&self) -> (f64, f64) {
        self.real
    }

    pub fn imag(&self) -> (f64, f64) {
        self.imag
    }
}

impl<'de> Deserialize<'de> for Domain {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bounds = CartesianBounds::deserialize(deserializer)?;
        Self::new(bounds.real, bounds.imag).map_err(de::Error::custom)
    }
}

/// A polar sector with nonnegative radii and increasing angles in radians.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PolarDomain {
    radius: (f64, f64),
    angle: (f64, f64),
}

impl PolarDomain {
    pub fn new(radius: (f64, f64), angle: (f64, f64)) -> Result<Self, EvaluationError> {
        validate_bounds("radius", radius)?;
        validate_bounds("angle", angle)?;

        if radius.0 < 0.0 {
            return Err(EvaluationError::InvalidDomain(
                "radius bounds must be nonnegative".to_owned(),
            ));
        }

        Ok(Self { radius, angle })
    }

    pub fn radius(&self) -> (f64, f64) {
        self.radius
    }

    pub fn angle(&self) -> (f64, f64) {
        self.angle
    }
}

impl<'de> Deserialize<'de> for PolarDomain {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bounds = PolarBounds::deserialize(deserializer)?;
        Self::new(bounds.radius, bounds.angle).map_err(de::Error::custom)
    }
}

/// A Cartesian or polar grid. Serialized domains use `real` and `imag` or
/// `radius` and `angle` fields, respectively.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GridDomain {
    Cartesian(Domain),
    Polar(PolarDomain),
}

impl From<Domain> for GridDomain {
    fn from(domain: Domain) -> Self {
        Self::Cartesian(domain)
    }
}

impl From<PolarDomain> for GridDomain {
    fn from(domain: PolarDomain) -> Self {
        Self::Polar(domain)
    }
}

impl<'de> Deserialize<'de> for GridDomain {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Select the coordinate fields first so invalid bounds retain their specific error.
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum GridBounds {
            Cartesian(CartesianBounds),
            Polar(PolarBounds),
        }

        match GridBounds::deserialize(deserializer)? {
            GridBounds::Cartesian(bounds) => Domain::new(bounds.real, bounds.imag).map(Self::from),
            GridBounds::Polar(bounds) => {
                PolarDomain::new(bounds.radius, bounds.angle).map(Self::from)
            }
        }
        .map_err(de::Error::custom)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CartesianBounds {
    real: (f64, f64),
    imag: (f64, f64),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PolarBounds {
    radius: (f64, f64),
    angle: (f64, f64),
}

fn validate_bounds(name: &str, (min, max): (f64, f64)) -> Result<(), EvaluationError> {
    if !min.is_finite() || !max.is_finite() || min >= max || !(max - min).is_finite() {
        return Err(EvaluationError::InvalidDomain(format!(
            "{name} bounds must be finite, increasing, and have a finite span"
        )));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::codec;

    #[test]
    fn decoding_cbor_enforces_domain_invariants() {
        let cartesian = codec::encode(&json!({ "real": [2.0, 1.0], "imag": [0.0, 1.0] })).unwrap();
        let polar = codec::encode(&json!({ "radius": [-1.0, 2.0], "angle": [0.0, 1.0] })).unwrap();

        assert!(codec::decode::<Domain>(&cartesian).is_err());
        assert!(codec::decode::<PolarDomain>(&polar).is_err());
        assert!(codec::decode::<GridDomain>(&cartesian).is_err());
        assert!(codec::decode::<GridDomain>(&polar).is_err());
    }
}
