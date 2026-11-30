//! Single-use upgrade checkpoints for host-governed Auth allocations.
//!
//! The host supplies a different named allocation for each Auth owner. It must
//! trap on failure in either upgrade hook. A successful reopen consumes its
//! checkpoint before serving calls, fencing recovery from an outdated image.
use ic_storage::{
    Memory, RuntimeMemory,
    adapter::{Bound, StableCell, Storable},
};
#[cfg(feature = "issuer-stable")]
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{borrow::Cow, error::Error, fmt};

// Use one Wasm function for slices and fixed-width checkpoint fields alike.
#[inline(never)]
pub(crate) fn hash_part(hash: &mut Sha256, bytes: &[u8]) {
    hash.update(bytes);
}

pub(crate) const DIGEST_BYTES: usize = 32;

pub(crate) const ISSUER_MAX_PAYLOAD: usize = 8 * 1024 * 1024;
///
/// UpgradeError
///
/// Failure to create, commit or reopen a bounded Auth upgrade checkpoint.
///

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum UpgradeError {
    /// Allocation is already occupied, missing, or has an incompatible cell header.
    Allocation,
    /// No sealed checkpoint exists or its format, digest or payload is invalid.
    InvalidCheckpoint,
    /// Encoding exceeds an upgrade resource allowance.
    Capacity,
    /// The host configuration is invalid or differs from retained configuration.
    Configuration,
    /// State is closed, time regressed, or restart fencing cannot advance.
    Lifecycle,
}

impl fmt::Display for UpgradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Auth upgrade checkpoint refused: {self:?}")
    }
}

impl Error for UpgradeError {}

/// Check extension lengths before allocating their owned representation.
pub(crate) mod extension {
    use ic_auth_protocol_types::MAX_TOKEN_EXT_BYTES;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(crate) fn serialize<S: Serializer>(
        value: &Option<Vec<u8>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        if value
            .as_ref()
            .is_some_and(|bytes| bytes.len() > MAX_TOKEN_EXT_BYTES)
        {
            return Err(serde::ser::Error::custom("oversize Auth extension"));
        }
        value
            .as_deref()
            .map(serde_bytes::Bytes::new)
            .serialize(serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        de: D,
    ) -> Result<Option<Vec<u8>>, D::Error> {
        Option::<&[u8]>::deserialize(de)?
            .map(|bytes| {
                if bytes.len() > MAX_TOKEN_EXT_BYTES {
                    return Err(serde::de::Error::custom("oversize Auth extension"));
                }
                Ok(bytes.to_vec())
            })
            .transpose()
    }
}

pub(crate) fn decode_exact<T: serde::de::DeserializeOwned>(
    bytes: &[u8],
) -> Result<T, UpgradeError> {
    let (value, rest) =
        postcard::take_from_bytes(bytes).map_err(|_| UpgradeError::InvalidCheckpoint)?;
    if !rest.is_empty() {
        return Err(UpgradeError::InvalidCheckpoint);
    }
    Ok(value)
}

///
/// Image
///
/// Bounded bytes held in the stable checkpoint cell.
///

struct Image<const MAX_PAYLOAD: usize>(Vec<u8>);

impl<const MAX_PAYLOAD: usize> Storable for Image<MAX_PAYLOAD> {
    const BOUND: Bound = Bound::Bounded {
        max_size: (DIGEST_BYTES + MAX_PAYLOAD) as u32,
        is_fixed_size: false,
    };
    fn to_bytes(&self) -> Cow<'_, [u8]> {
        Cow::Borrowed(&self.0)
    }
    fn into_bytes(self) -> Vec<u8> {
        self.0
    }
    fn from_bytes(bytes: Cow<'_, [u8]>) -> Self {
        Self(bytes.into_owned())
    }
}

///
/// Checkpoint
///
/// Creates, seals and consumes the stable image for one Auth owner.
///

pub(crate) struct Checkpoint<M: Memory, const MAX_PAYLOAD: usize = ISSUER_MAX_PAYLOAD>(
    StableCell<Image<MAX_PAYLOAD>, M>,
);

impl<M: Memory, const MAX_PAYLOAD: usize> Checkpoint<M, MAX_PAYLOAD> {
    pub(crate) fn create(memory: RuntimeMemory<M>) -> Result<Self, UpgradeError> {
        if memory.size() != 0 {
            return Err(UpgradeError::Allocation);
        }

        Ok(Self(StableCell::create(memory, Image(Vec::new()))))
    }

    pub(crate) fn load(memory: RuntimeMemory<M>) -> Result<Self, UpgradeError> {
        StableCell::load(memory)
            .map(Self)
            .map_err(|_| UpgradeError::Allocation)
    }

    #[cfg(feature = "issuer-stable")]
    pub(crate) fn save<T: Serialize>(
        &mut self,
        domain: &[u8],
        canister_version: u64,
        value: &T,
    ) -> Result<(), UpgradeError> {
        let payload_len =
            postcard::experimental::serialized_size(value).map_err(|_| UpgradeError::Capacity)?;
        if payload_len > MAX_PAYLOAD {
            return Err(UpgradeError::Capacity);
        }
        let mut image = vec![0; DIGEST_BYTES + payload_len];
        let encoded = postcard::to_slice(value, &mut image[DIGEST_BYTES..])
            .map_err(|_| UpgradeError::Capacity)?;
        if encoded.len() != payload_len {
            return Err(UpgradeError::Capacity);
        }
        self.save_image(domain, canister_version, image)
    }

    pub(crate) fn save_image(
        &mut self,
        domain: &[u8],
        canister_version: u64,
        mut image: Vec<u8>,
    ) -> Result<(), UpgradeError> {
        if !(DIGEST_BYTES..=DIGEST_BYTES + MAX_PAYLOAD).contains(&image.len()) {
            return Err(UpgradeError::Capacity);
        }
        let successor = canister_version
            .checked_add(1)
            .ok_or(UpgradeError::Lifecycle)?;
        let digest = checkpoint_digest(domain, successor, &image[DIGEST_BYTES..]);
        image[..DIGEST_BYTES].copy_from_slice(&digest);
        self.0.set(Image(image));

        Ok(())
    }

    pub(crate) fn payload(
        &self,
        domain: &[u8],
        canister_version: u64,
    ) -> Result<&[u8], UpgradeError> {
        let (expected, payload) = self
            .0
            .get()
            .0
            .split_first_chunk::<DIGEST_BYTES>()
            .ok_or(UpgradeError::InvalidCheckpoint)?;

        if payload.len() > MAX_PAYLOAD {
            return Err(UpgradeError::InvalidCheckpoint);
        }
        let digest = checkpoint_digest(domain, canister_version, payload);
        if digest != *expected {
            return Err(UpgradeError::InvalidCheckpoint);
        }

        Ok(payload)
    }

    pub(crate) fn consume(&mut self) {
        self.0.set(Image(Vec::new()));
    }
}

#[inline(never)]
fn checkpoint_digest(domain: &[u8], version: u64, payload: &[u8]) -> [u8; 32] {
    Sha256::new()
        .chain_update(domain)
        .chain_update(version.to_le_bytes())
        .chain_update(payload)
        .finalize()
        .into()
}

#[cfg(test)]
mod tests {
    use super::{Checkpoint, ISSUER_MAX_PAYLOAD, Image, UpgradeError};
    use ic_storage::{StableKey, VectorMemory, adapter::StableCell, testing::fixture_runtime};
    use sha2::{Digest, Sha256};

    #[test]
    fn storage_079_cell_refuses_reopen_and_fresh_initialization() {
        let name = "auth.checkpoint.v1";
        let runtime = fixture_runtime(
            VectorMemory::default(),
            "auth",
            "auth.",
            &[name],
            Default::default(),
        )
        .unwrap();
        let key = StableKey::parse(name).unwrap();
        let lease = || runtime.open_memory(&key).unwrap();
        // Storage 0.79 Cell framing for an empty (consumed) checkpoint.
        let previous = *b"SCL\x01\0\0\0\0";
        let memory = lease();
        assert_eq!(memory.grow(1).unwrap(), 0);
        memory.write(0, &previous);
        drop(memory);
        assert!(matches!(
            Checkpoint::<_>::load(lease()),
            Err(UpgradeError::Allocation)
        ));
        assert!(matches!(
            Checkpoint::<_>::create(lease()),
            Err(UpgradeError::Allocation)
        ));
        let mut retained = [0; 8];
        lease().read(0, &mut retained);
        assert_eq!(retained, previous);
    }

    #[test]
    fn prior_format_digests_are_refused_before_payload_decoding() {
        let key = "auth.checkpoint.v1";
        const ISSUER: &str = "ic-auth.issuer.checkpoint.postcard.claims.v1";
        const RECEIVER: &str = "ic-auth.checkpoint.receiver.postcard.claims.v1";
        for (legacy, current, version_bound) in [
            ("ic-auth.issuer.checkpoint.postcard.v1", ISSUER, true),
            ("ic-auth.checkpoint.receiver.postcard.v1", RECEIVER, true),
            ("ic-auth.issuer.checkpoint.sparse.v1", ISSUER, true),
            ("ic-auth.checkpoint.receiver.sparse.v1", RECEIVER, true),
            ("ic-auth.issuer.checkpoint.v1", ISSUER, true),
            ("ic-auth.checkpoint.receiver.v1", RECEIVER, true),
            ("ic-auth.issuer.v1", ISSUER, false),
            ("ic-auth.issuer.v2", ISSUER, false),
            ("ic-auth.issuer.v3", ISSUER, true),
            ("ic-auth.receiver.v1", RECEIVER, false),
            ("ic-auth.receiver.v2", RECEIVER, false),
            ("ic-auth.receiver.v3", RECEIVER, true),
            ("ic-auth.receiver.v4", RECEIVER, true),
            ("ic-auth.receiver.checkpoint.v1", RECEIVER, true),
        ] {
            let backing = VectorMemory::default();
            let runtime =
                fixture_runtime(backing, "auth", "auth.", &[key], Default::default()).unwrap();
            let key = StableKey::parse(key).unwrap();
            let lease = || runtime.open_memory(&key).unwrap();
            let payload = [0x5a; 64];
            let mut digest = Sha256::new().chain_update(legacy);
            if version_bound {
                digest.update(1u64.to_le_bytes());
            }
            let mut image = digest.chain_update(payload).finalize().to_vec();
            image.extend_from_slice(&payload);
            drop(StableCell::create(
                lease(),
                Image::<ISSUER_MAX_PAYLOAD>(image),
            ));
            let checkpoint = Checkpoint::<_>::load(lease()).unwrap();
            assert_eq!(
                checkpoint.payload(current.as_bytes(), 1),
                Err(UpgradeError::InvalidCheckpoint)
            );
        }
    }
}
