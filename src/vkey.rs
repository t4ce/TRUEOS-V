//! Stable, provider-neutral key and record identity types shared between
//! `TRUEOS`, `TRUEOS-Blueprints`, and `TRUEOS-Buildins`.

pub const KEY_HANDLE_BYTES: usize = 32;
pub const PROVIDER_ID_BYTES: usize = 16;

/// Opaque key identifier meaningful only inside its owning provider.
///
/// Providers should generate handles from a cryptographically strong random
/// source. The all-zero value is reserved and rejected.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct KeyHandle([u8; KEY_HANDLE_BYTES]);

impl KeyHandle {
    #[inline]
    pub fn new(bytes: [u8; KEY_HANDLE_BYTES]) -> Option<Self> {
        if bytes.iter().all(|byte| *byte == 0) {
            None
        } else {
            Some(Self(bytes))
        }
    }

    #[inline]
    pub const fn as_bytes(&self) -> &[u8; KEY_HANDLE_BYTES] {
        &self.0
    }
}

/// Stable identifier for the provider that owns a key.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct ProviderId([u8; PROVIDER_ID_BYTES]);

impl ProviderId {
    #[inline]
    pub fn new(bytes: [u8; PROVIDER_ID_BYTES]) -> Option<Self> {
        if bytes.iter().all(|byte| *byte == 0) {
            None
        } else {
            Some(Self(bytes))
        }
    }

    #[inline]
    pub const fn as_bytes(&self) -> &[u8; PROVIDER_ID_BYTES] {
        &self.0
    }
}

/// Globally unambiguous reference to a provider-owned key.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct KeyRef {
    pub provider: ProviderId,
    pub handle: KeyHandle,
}

impl KeyRef {
    #[inline]
    pub const fn new(provider: ProviderId, handle: KeyHandle) -> Self {
        Self { provider, handle }
    }
}

/// Exactly one native access identity stored in each TRUEOSFS file header.
///
/// Many files may share this identity. `Ffa` is the legacy standard/default
/// identity, not an implicit grant. `KeyRef` has no private material.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RecordKey {
    #[default]
    Ffa,
    Key(KeyRef),
}
