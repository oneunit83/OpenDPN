
// signaling_server/src/server_identity.rs
use ed25519_dalek::{Keypair, PublicKey, SecretKey, Signature, Signer};
use rand::rngs::OsRng;
use std::fs;
use std::path::Path;
use anyhow::Result;

pub struct ServerIdentity {
    pub keypair: Keypair,
    pub public_key: PublicKey,
    pub server_id: String, // hex-encoded public key
}

impl ServerIdentity {
    pub fn load_or_create(path: &Path) -> Result<Self> {
        if path.exists() {
            // Читаем приватный ключ (32 байта)
            let private_bytes = fs::read(path)?;
            let secret = SecretKey::from_bytes(&private_bytes)?;
            let public = PublicKey::from(&secret);
            let keypair = Keypair { secret, public };
            Ok(Self::from_keypair(keypair))
        } else {
            let mut csprng = OsRng;
            let keypair = Keypair::generate(&mut csprng);
            // Сохраняем только приватный ключ (32 байта)
            fs::write(path, keypair.secret.to_bytes())?;
            Ok(Self::from_keypair(keypair))
        }
    }

    fn from_keypair(keypair: Keypair) -> Self {
        let public_key = keypair.public;
        let server_id = hex::encode(public_key.to_bytes());
        Self { keypair, public_key, server_id }
    }

    pub fn sign(&self, data: &[u8]) -> Signature {
        self.keypair.sign(data)
    }
}




    fn from_keypair(keypair: Keypair) -> Self {
        let public_key = keypair.public;
        let server_id = hex::encode(public_key.to_bytes());
        Self { keypair, public_key, server_id }
    }

    pub fn sign(&self, data: &[u8]) -> Signature {
        self.keypair.sign(data)
    }
}
