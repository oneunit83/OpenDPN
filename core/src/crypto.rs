use ed25519_dalek::{Keypair, PublicKey, Signature, Signer, Verifier};
use x25519_dalek::{PublicKey as XPublicKey, StaticSecret as XSecretKey};
use rand::rngs::OsRng;
use anyhow::{Result, anyhow};
use serde::{Serialize, Deserialize};
use crate::key_storage; // если используется защищённое хранилище

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeKeys {
    pub ed25519_secret: Vec<u8>, // сериализованный SecretKey
    pub ed25519_public: [u8; 32],
    pub x25519_secret: Vec<u8>, // сериализованный StaticSecret
    pub x25519_public: [u8; 32],
}

impl NodeKeys {
    pub fn generate() -> Self {
        let mut csprng = OsRng;
        let ed25519_keypair = Keypair::generate(&mut csprng);
        let x25519_secret = XSecretKey::new(&mut csprng);
        let x25519_public = XPublicKey::from(&x25519_secret);

        Self {
            ed25519_secret: ed25519_keypair.secret.to_bytes().to_vec(),
            ed25519_public: ed25519_keypair.public.to_bytes(),
            x25519_secret: x25519_secret.to_bytes().to_vec(),
            x25519_public: *x25519_public.as_bytes(),
        }
    }

    pub fn get_ed25519_keypair(&self) -> Result<Keypair> {
        let secret = ed25519_dalek::SecretKey::from_bytes(&self.ed25519_secret)?;
        let public = PublicKey::from(&secret);
        Ok(Keypair { secret, public })
    }

    pub fn get_x25519_secret(&self) -> Result<XSecretKey> {
        let bytes: [u8; 32] = self.x25519_secret.as_slice().try_into()
            .map_err(|_| anyhow!("Invalid x25519 secret length"))?;
        Ok(XSecretKey::from(bytes))
    }

    pub fn sign(&self, data: &[u8]) -> Result<Signature> {
        let keypair = self.get_ed25519_keypair()?;
        Ok(keypair.sign(data))
    }

    pub fn verify(&self, data: &[u8], signature: &Signature) -> Result<()> {
        let public = PublicKey::from_bytes(&self.ed25519_public)?;
        public.verify(data, signature)?;
        Ok(())
    }
}

/// Получение секретного X25519 ключа из защищённого хранилища (если используется)
/// В противном случае загружается из глобального состояния, см. key_storage.rs.
pub fn get_my_x25519_secret() -> Result<XSecretKey> {
    // Здесь должна быть реализация загрузки из Keystore или из памяти.
    // Для простоты будем использовать глобальную переменную, которая устанавливается при старте.
    // В реальном коде нужно использовать OnceCell или Mutex.
    use once_cell::sync::Lazy;
    static GLOBAL_XSECRET: Lazy<tokio::sync::Mutex<Option<XSecretKey>>> = Lazy::new(|| tokio::sync::Mutex::new(None));
    let guard = GLOBAL_XSECRET.blocking_lock();
    match guard.as_ref() {
        Some(secret) => Ok(secret.clone()),
        None => Err(anyhow!("X25519 secret not initialised")),
    }
}

/// Устанавливает глобальный X25519 секрет (вызывается при загрузке ключей)
pub fn set_my_x25519_secret(secret: XSecretKey) {
    use once_cell::sync::Lazy;
    static GLOBAL_XSECRET: Lazy<tokio::sync::Mutex<Option<XSecretKey>>> = Lazy::new(|| tokio::sync::Mutex::new(None));
    let mut guard = GLOBAL_XSECRET.blocking_lock();
    *guard = Some(secret);
}




