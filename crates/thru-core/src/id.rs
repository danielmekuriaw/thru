//! ID generation and hashing utilities.

use sha2::{Digest, Sha256};

/// Compute SHA256 hex digest of bytes.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

/// Generate a short unique ID from a prefix and timestamp.
pub fn gen_id(prefix: &str) -> String {
    let now = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let hash = sha256_hex(format!("{}:{}", prefix, now).as_bytes());
    format!("{}_{}", prefix, &hash[..12])
}
