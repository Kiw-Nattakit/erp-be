//! Password hashing shared by the API and the `hash-password` helper binary.
//!
//! Algorithm: PBKDF2-HMAC-SHA256 (via `ring`), 210_000 iterations, 16-byte random
//! salt, 32-byte output - the iteration count recommended by OWASP for
//! PBKDF2-HMAC-SHA256.
//!
//! Stored format (single `TEXT` column, self-describing so iterations/salt can be
//! upgraded later without breaking old rows):
//!
//! ```text
//! pbkdf2-sha256$210000$<salt-hex>$<hash-hex>
//! ```

use ring::pbkdf2;
use ring::rand::{SecureRandom, SystemRandom};
use std::num::NonZeroU32;

/// Number of PBKDF2 iterations used for new hashes.
pub const ITERATIONS: u32 = 210_000;

const SALT_LEN: usize = 16;
const HASH_LEN: usize = 32;
const ALGORITHM: &str = "pbkdf2-sha256";

fn derive(password: &str, salt: &[u8], iterations: u32, out: &mut [u8]) {
    let iterations = NonZeroU32::new(iterations).unwrap_or(NonZeroU32::MIN);
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iterations,
        salt,
        password.as_bytes(),
        out,
    );
}

/// Minimum password length enforced for new/real deployments.
pub const MIN_PASSWORD_LEN: usize = 8;

/// Hash a password for storage (enforces [`MIN_PASSWORD_LEN`]).
pub fn hash_password(password: &str) -> Result<String, String> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(format!(
            "Password must be at least {MIN_PASSWORD_LEN} characters"
        ));
    }

    hash_password_allow_weak(password)
}

/// Hash any non-empty password.
///
/// Only for development seeding/CLI use - the demo accounts in
/// `scripts/seed_demo.sql` are shorter than [`MIN_PASSWORD_LEN`].
pub fn hash_password_allow_weak(password: &str) -> Result<String, String> {
    if password.is_empty() {
        return Err("Password must not be empty".to_string());
    }

    let mut salt = [0u8; SALT_LEN];
    SystemRandom::new()
        .fill(&mut salt)
        .map_err(|_| "Failed to generate a random salt".to_string())?;

    let mut hash = [0u8; HASH_LEN];
    derive(password, &salt, ITERATIONS, &mut hash);

    Ok(format!(
        "{}${}${}${}",
        ALGORITHM,
        ITERATIONS,
        hex::encode(salt),
        hex::encode(hash)
    ))
}

/// Verify a password against a stored hash.
///
/// Returns `false` for malformed hashes instead of erroring, so a corrupted row
/// can never be used to bypass authentication.
pub fn verify_password(password: &str, stored: &str) -> bool {
    let parts: Vec<&str> = stored.split('$').collect();
    if parts.len() != 4 || parts[0] != ALGORITHM {
        return false;
    }

    let Ok(iterations) = parts[1].parse::<u32>() else {
        return false;
    };
    let Ok(salt) = hex::decode(parts[2]) else {
        return false;
    };
    let Ok(expected) = hex::decode(parts[3]) else {
        return false;
    };

    let mut actual = vec![0u8; expected.len()];
    derive(password, &salt, iterations, &mut actual);

    use subtle::ConstantTimeEq;
    actual.ct_eq(&expected).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_then_verify_succeeds() {
        let hash = hash_password("admin123").unwrap();
        assert!(hash.starts_with("pbkdf2-sha256$"));
        assert!(verify_password("admin123", &hash));
    }

    #[test]
    fn wrong_password_is_rejected() {
        let hash = hash_password("admin123").unwrap();
        assert!(!verify_password("admin124", &hash));
    }

    #[test]
    fn malformed_hash_is_rejected() {
        assert!(!verify_password("admin123", ""));
        assert!(!verify_password("admin123", "plaintext"));
        assert!(!verify_password("admin123", "pbkdf2-sha256$abc$00$00"));
    }

    #[test]
    fn short_password_is_rejected() {
        assert!(hash_password("short").is_err());
    }
}
