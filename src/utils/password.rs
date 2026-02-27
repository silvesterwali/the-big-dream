use argon2::{
    Argon2,
    password_hash::{
        PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
        rand_core::OsRng,
    },
};
pub fn password_hashing(password: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .unwrap()
        .to_string();
    password_hash
}

pub fn password_verification(password: &str, hash: &str) -> bool {
    let Ok(parsed_hash) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}

pub fn token_generation() {
    println!("This is a placeholder for token generation logic.");
}

pub fn token_verification() {
    println!("This is a placeholder for token verification logic.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hashing() {
        let password = "secret123";
        let hash = password_hashing(password);

        assert!(!hash.is_empty());
        assert_ne!(hash, password);
    }

    #[test]
    fn test_password_verification_correct() {
        let password = "secret123";
        let hash = password_hashing(password);

        assert!(password_verification(password, &hash));
    }

    #[test]
    fn test_password_verification_incorrect() {
        let hash = password_hashing("secret123");

        assert!(!password_verification("wrong_password", &hash));
    }
}
