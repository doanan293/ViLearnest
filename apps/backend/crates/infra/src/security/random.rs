//! Codes and tokens from the operating system's secure generator.

use backend_domain::accounts::ports::SecretGenerator;
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};

const CODES: u32 = 1_000_000;
const TOKEN_BYTES: usize = 32;

/// Makes codes and tokens, and stores them as SHA-256.
#[derive(Clone, Copy, Debug)]
pub struct RandomSecrets;

impl SecretGenerator for RandomSecrets {
    fn new_code(&self) -> SecretString {
        format!("{:06}", rand::random_range(0..CODES)).into()
    }

    fn new_token(&self) -> SecretString {
        hex::encode(rand::random::<[u8; TOKEN_BYTES]>()).into()
    }

    fn digest(&self, secret: &SecretString) -> String {
        hex::encode(Sha256::digest(secret.expose_secret()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_have_six_digits_and_tokens_differ() {
        for _ in 0..1000 {
            let code = RandomSecrets.new_code();
            assert_eq!(code.expose_secret().len(), 6);
            assert!(
                code.expose_secret()
                    .chars()
                    .all(|digit| digit.is_ascii_digit())
            );
        }
        let (first, second) = (RandomSecrets.new_token(), RandomSecrets.new_token());
        assert_eq!(first.expose_secret().len(), 64);
        assert_ne!(first.expose_secret(), second.expose_secret());
        assert_ne!(RandomSecrets.digest(&first), first.expose_secret());
    }
}
