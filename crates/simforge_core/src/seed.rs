//! Deterministic seed identity and hashing.

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

#[allow(clippy::cast_possible_truncation)] // Supported Rust targets have usize no wider than u64.
pub(crate) fn versioned_hash(domain: &[u8], version: u32, bytes: &[u8]) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"simforge\0");
    hasher.update(&(domain.len() as u64).to_le_bytes());
    hasher.update(domain);
    hasher.update(&version.to_le_bytes());
    hasher.update(&(bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
    hasher.finalize().to_hex().to_string()
}

/// Unsigned deterministic random seed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Seed(
    /// Raw unsigned seed value.
    pub u64,
);

impl Seed {
    /// Derive a deterministic seed from this seed, a domain string, and an index.
    #[must_use]
    pub fn derive(self, domain: &str, index: u64) -> Self {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"simforge.seed\0v1\0");
        hasher.update(&self.0.to_le_bytes());
        hasher.update(&(domain.len() as u64).to_le_bytes());
        hasher.update(domain.as_bytes());
        hasher.update(&index.to_le_bytes());
        let mut bytes = [0; 8];
        bytes.copy_from_slice(&hasher.finalize().as_bytes()[..8]);
        Self(u64::from_le_bytes(bytes))
    }

    /// Return a deterministic sample in `[0, 1)` with 53 bits of precision.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // The shifted value has at most 53 significant bits.
    pub fn unit_f64(self, domain: &str, index: u64) -> f64 {
        let derived = self.derive(domain, index);
        ((derived.0 >> 11) as f64) * (1.0 / ((1_u64 << 53) as f64))
    }

    /// Add a variant offset, returning [`Error::InvalidRecipe`] on overflow.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] when the addition overflows `u64`.
    pub fn checked_add(self, offset: u64) -> Result<Self> {
        self.0
            .checked_add(offset)
            .map(Self)
            .ok_or_else(|| Error::InvalidRecipe("seed range overflows u64".into()))
    }
}
