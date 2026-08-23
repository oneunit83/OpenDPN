use chacha20poly1305::{XChaCha20Poly1305, XNonce, Key, aead::{Aead, NewAead}};
use x25519_dalek::{PublicKey as XPublicKey, StaticSecret as XSecretKey};
use rand::rngs::OsRng;
use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};
use anyhow::{Result, anyhow};

// Структура, представляющая узел в пути
#[derive(Clone)]
pub struct OnionNode {
    pub peer_id: String,
    pub x25519_public: [u8; 32],
}

// Построение onion-пакета для отправки через первый узел
pub fn build_onion_packet(
    target: &str,
    path: &[OnionNode],
) -> Result<(String, Vec<u8>)> {
    if path.is_empty() { return Err(anyhow!("Path cannot be empty")); }

    let mut csprng = rand::rngs::OsRng;
    let mut payload = target.as_bytes().to_vec();

    // Идём от последнего узла к первому
    for node in path.iter().rev() {
        let ephemeral_secret = XSecretKey::new(&mut csprng);
        let ephemeral_public = XPublicKey::from(&ephemeral_secret);

        let node_public = XPublicKey::from(node.x25519_public);
        let shared_secret = ephemeral_secret.diffie_hellman(&node_public);

        let key = Key::from_slice(&shared_secret.as_bytes()[..32]);
        let cipher = XChaCha20Poly1305::new(key);
        let nonce = XNonce::from_slice(&[0u8; 24]); // В реальности нужен случайный nonce

        // Определяем следующий хоп для текущего узла
        let next_hop = if let Some(next_node) = path.iter().position(|n| n.peer_id == node.peer_id).and_then(|i| path.get(i+1)) {
            next_node.peer_id.clone()
        } else {
            target.to_string()
        };

        let mut plaintext = Vec::new();
        plaintext.extend_from_slice(next_hop.as_bytes());
        plaintext.push(0); // разделитель
        plaintext.extend_from_slice(&payload);

        let ciphertext = cipher.encrypt(nonce, plaintext.as_slice())?;

        // Формируем внешний слой: ephemeral_public + ciphertext
        let mut outer = Vec::with_capacity(32 + ciphertext.len());
        outer.extend_from_slice(ephemeral_public.as_bytes());
        outer.extend_from_slice(&ciphertext);

        payload = outer;
    }

    let first_peer = path[0].peer_id.clone();
    Ok((first_peer, payload))
}

// Обработка одного слоя на узле
pub fn process_onion_layer(
    private_key: &XSecretKey,
    packet: &[u8],
) -> Result<(String, Vec<u8>)> {
    if packet.len() < 32 { return Err(anyhow!("Packet too short")); }
    let (ephemeral_public_bytes, ciphertext) = packet.split_at(32);
    let ephemeral_public = XPublicKey::from(*arrayref::array_ref!(ephemeral_public_bytes, 0, 32));
    let shared_secret = private_key.diffie_hellman(&ephemeral_public);

    let key = Key::from_slice(&shared_secret.as_bytes()[..32]);
    let cipher = XChaCha20Poly1305::new(key);
    let nonce = XNonce::from_slice(&[0u8; 24]);

    let plaintext = cipher.decrypt(nonce, ciphertext)?;

    let separator_pos = plaintext.iter().position(|&b| b == 0).ok_or(anyhow!("Invalid format"))?;
    let next_hop = String::from_utf8(plaintext[..separator_pos].to_vec())?;
    let remaining_payload = plaintext[separator_pos+1..].to_vec();

    Ok((next_hop, remaining_payload))
}

pub fn process_onion_layer(
    private_key: &XSecretKey,
    packet: &[u8],
) -> Result<(String, Vec<u8>)> {
    if packet.len() < 32 { return Err(anyhow!("Packet too short")); }
    let (ephemeral_public_bytes, ciphertext) = packet.split_at(32);
    let ephemeral_public = XPublicKey::from(*array_ref!(ephemeral_public_bytes, 0, 32));
    let shared_secret = private_key.diffie_hellman(&ephemeral_public);

    let key = Key::from_slice(&shared_secret.as_bytes()[..32]);
    let cipher = XChaCha20Poly1305::new(key);
    let nonce = XNonce::from_slice(&[0u8; 24]);

    let plaintext = cipher.decrypt(nonce, ciphertext)?;

    // Разделяем next_hop и payload
    let separator_pos = plaintext.iter().position(|&b| b == 0).ok_or(anyhow!("Invalid format"))?;
    let next_hop = String::from_utf8(plaintext[..separator_pos].to_vec())?;
    let remaining_payload = plaintext[separator_pos+1..].to_vec();

    Ok((next_hop, remaining_payload))
}



#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OnionNode {
    pub peer_id: String,
    pub x25519_public: [u8; 32],
}

pub fn build_onion_packet(target: &str, path: &[OnionNode]) -> Result<(String, Vec<u8>)> {
    if path.is_empty() { return Err(anyhow!("Path cannot be empty")); }
    let mut csprng = OsRng;
    let mut payload = target.as_bytes().to_vec();

    for node in path.iter().rev() {
        let ephemeral_secret = XSecretKey::new(&mut csprng);
        let ephemeral_public = XPublicKey::from(&ephemeral_secret);
        let node_public = XPublicKey::from(node.x25519_public);
        let shared_secret = ephemeral_secret.diffie_hellman(&node_public);

        let key = Key::from_slice(&shared_secret.as_bytes()[..32]);
        let cipher = XChaCha20Poly1305::new(key);
        let nonce = XNonce::from_slice(&[0u8; 24]); // в реальном коде случайный nonce

        let next_hop = if let Some(pos) = path.iter().position(|n| n.peer_id == node.peer_id) {
            if let Some(next) = path.get(pos + 1) {
                next.peer_id.clone()
            } else {
                target.to_string()
            }
        } else {
            target.to_string()
        };

        let mut plaintext = Vec::new();
        plaintext.extend_from_slice(next_hop.as_bytes());
        plaintext.push(0);
        plaintext.extend_from_slice(&payload);

        let ciphertext = cipher.encrypt(nonce, plaintext.as_slice())?;
        let mut outer = Vec::with_capacity(32 + ciphertext.len());
        outer.extend_from_slice(ephemeral_public.as_bytes());
        outer.extend_from_slice(&ciphertext);
        payload = outer;
    }

    let first_peer = path[0].peer_id.clone();
    Ok((first_peer, payload))
}

pub fn process_onion_layer(private_key: &XSecretKey, packet: &[u8]) -> Result<(String, Vec<u8>)> {
    if packet.len() < 32 { return Err(anyhow!("Packet too short")); }
    let (ephemeral_public_bytes, ciphertext) = packet.split_at(32);
    let ephemeral_public = XPublicKey::from(*arrayref::array_ref!(ephemeral_public_bytes, 0, 32));
    let shared_secret = private_key.diffie_hellman(&ephemeral_public);

    let key = Key::from_slice(&shared_secret.as_bytes()[..32]);
    let cipher = XChaCha20Poly1305::new(key);
    let nonce = XNonce::from_slice(&[0u8; 24]);

    let plaintext = cipher.decrypt(nonce, ciphertext)?;
    let separator_pos = plaintext.iter().position(|&b| b == 0).ok_or(anyhow!("Invalid format"))?;
    let next_hop = String::from_utf8(plaintext[..separator_pos].to_vec())?;
    let remaining_payload = plaintext[separator_pos+1..].to_vec();

    Ok((next_hop, remaining_payload))
}
