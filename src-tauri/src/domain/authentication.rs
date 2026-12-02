use crate::domain::error::ApplicationError;
use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier},
    Argon2,
};

pub fn hash_pin_code(pin_code: &str) -> Result<String, ApplicationError> {
    let hasher = Argon2::default();
    let hash = hasher
        .hash_password(pin_code.as_bytes())
        .map_err(|_| ApplicationError::AuthenticationFailed)?;
    Ok(hash.to_string())
}

pub fn verify_pin_code(pin_code: &str, stored_hash: &str) -> Result<bool, ApplicationError> {
    let parsed_hash =
        PasswordHash::new(stored_hash).map_err(|_| ApplicationError::AuthenticationFailed)?;
    Ok(Argon2::default()
        .verify_password(pin_code.as_bytes(), &parsed_hash)
        .is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_valid_and_invalid_pin_hashes() {
        let hashed = hash_pin_code("1405").expect("hashing valid PIN must succeed");
        assert_ne!(hashed, "1405");
        assert_eq!(verify_pin_code("1405", &hashed).ok(), Some(true));
        assert_eq!(verify_pin_code("9999", &hashed).ok(), Some(false));
    }
}
