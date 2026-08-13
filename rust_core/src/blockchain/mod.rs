use sha3::{Sha3_256, Digest};
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Serialize, Deserialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Identity {
    pub node_id: String,
    #[serde(with = "hex")]
    pub ed25519_public: [u8; 32],
    #[serde(skip)]
    pub ed25519_secret: [u8; 32],
    pub created_at: u64,
}

impl Identity {
    pub fn generate() -> Self {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let public_key = signing_key.verifying_key();

        let mut secret = [0u8; 32];
        secret.copy_from_slice(&signing_key.to_bytes());

        let mut public = [0u8; 32];
        public.copy_from_slice(&public_key.to_bytes());

        Identity {
            node_id: hex::encode(&public),
            ed25519_public: public,
            ed25519_secret: secret,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }

    pub fn sign(&self, data: &[u8]) -> [u8; 64] {
        let signing_key = SigningKey::from_bytes(&self.ed25519_secret.into());
        signing_key.sign(data).to_bytes()
    }

    pub fn verify(&self, data: &[u8], signature: &[u8; 64]) -> bool {
        let verifying_key = VerifyingKey::from_bytes(&self.ed25519_public).unwrap();
        let sig = ed25519_dalek::Signature::from_bytes(signature);
        verifying_key.verify(data, &sig).is_ok()
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Block {
    pub index: u64,
    pub timestamp: u64,
    #[serde(with = "hex")]
    pub prev_hash: [u8; 32],
    pub data: BlockData,
    #[serde(with = "hex")]
    pub hash: [u8; 32],
    pub nonce: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum BlockData {
    Genesis,
    NodeRegister {
        node_id: String,
        endpoint: String,
        protocols: Vec<String>,
        stake: u64,
    },
    Heartbeat {
        node_id: String,
        latency_ms: u32,
    },
}

impl Block {
    pub fn genesis() -> Self {
        let mut block = Block {
            index: 0,
            timestamp: 1700000000,
            prev_hash: [0u8; 32],
            data: BlockData::Genesis,
            hash: [0u8; 32],
            nonce: 0,
        };
        block.hash = block.compute_hash();
        block
    }

    pub fn compute_hash(&self) -> [u8; 32] {
        let mut hasher = Sha3_256::new();
        hasher.update(&self.index.to_be_bytes());
        hasher.update(&self.timestamp.to_be_bytes());
        hasher.update(&self.prev_hash);
        hasher.update(&bincode::serialize(&self.data).unwrap_or_default());
        hasher.update(&self.nonce.to_be_bytes());
        hasher.finalize().into()
    }

    pub fn seal(&mut self, difficulty: usize) {
        let target = vec![0u8; difficulty];
        while !self.hash.starts_with(&target) {
            self.nonce += 1;
            self.hash = self.compute_hash();
        }
    }
}

pub struct Blockchain {
    chain: Vec<Block>,
    difficulty: usize,
}

impl Blockchain {
    pub fn new() -> Self {
        Self {
            chain: vec![Block::genesis()],
            difficulty: 2,
        }
    }

    pub fn append(&mut self, mut block: Block) -> Result<(), String> {
        let last = self.chain.last().ok_or("Empty chain")?;
        if block.prev_hash != last.hash {
            return Err("Invalid prev_hash".into());
        }
        block.seal(self.difficulty);
        self.chain.push(block);
        Ok(())
    }

    pub fn last(&self) -> Option<&Block> {
        self.chain.last()
    }
}
