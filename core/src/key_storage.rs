
use anyhow::Result;
use crate::crypto::NodeKeys;
use std::fs;
use std::path::Path;

const KEY_FILE: &str = "node_keys.enc";

pub fn load_or_generate_keys(
    encrypt_fn: fn(&[u8]) -> Result<String>,   // возвращает JSON с iv и ciphertext
    decrypt_fn: fn(&str) -> Result<Vec<u8>>,
) -> Result<NodeKeys> {
    let path = Path::new(KEY_FILE);
    if path.exists() {
        let json = fs::read_to_string(path)?;
        let plaintext = decrypt_fn(&json)?;
        let keys: NodeKeys = serde_json::from_slice(&plaintext)?;
        Ok(keys)
    } else {
        let keys = NodeKeys::generate();
        let serialized = serde_json::to_vec(&keys)?;
        let json = encrypt_fn(&serialized)?;
        fs::write(path, json)?;
        Ok(keys)
    }
}


