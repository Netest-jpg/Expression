const FNV_OFFSET: u64 = 14695981039346656037;
const FNV_PRIME: u64 = 1099511628211;

pub const EMPTY: u64 = FNV_OFFSET;

/// Computes hash for one byte using the FNV-1a algorithm.
///
/// **FNV-1a algorithm:**
///
/// `hash = (hash ^ byte).wrapping_mul(FNV_PRIME)`
///
/// # Returns
/// The hash of a byte.
#[inline]
pub fn update(hash: u64, byte: u8) -> u64 {
    (hash ^ byte as u64).wrapping_mul(FNV_PRIME)
}

/// Computes hash for a byte slice using the FNV-1a algorithm at compile time.
///
/// **FNV-1a algorithm:**
///
/// `hash = (hash ^ byte).wrapping_mul(FNV_PRIME)`
///
/// `FNV_OFFSET` is used as the initial hash value.
/// # Returns
/// The hash of the bytes.
pub const fn keyword_hash(bytes: &[u8]) -> u64 {
    let mut hash = FNV_OFFSET;
    let mut i = 0;
    while i < bytes.len() {
        hash = (hash ^ bytes[i] as u64).wrapping_mul(FNV_PRIME);
        i += 1;
    }
    hash
}
