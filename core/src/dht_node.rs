

use libp2p::{
    kad::{Kademlia, KademliaConfig, KademliaEvent, store::MemoryStore},
    identity, noise,
    swarm::{Swarm, SwarmBuilder, SwarmEvent},
    PeerId, Transport,
};
use std::error::Error;
use std::time::Duration;
use tokio::sync::mpsc;
use anyhow::Result;

pub struct DhtNode {
    swarm: Swarm<Kademlia<MemoryStore>>,
    command_tx: mpsc::UnboundedSender<DhtCommand>,
}

pub enum DhtCommand {
    Bootstrap(String),
    PutRecord { key: Vec<u8>, value: Vec<u8> },
    GetRecord { key: Vec<u8>, respond_to: mpsc::UnboundedSender<Vec<u8>> },
}

impl DhtNode {
    pub async fn new(listen_addr: &str) -> Result<Self> {
        let local_key = identity::Keypair::generate_ed25519();
        let peer_id = PeerId::from(local_key.public());
        let noise_keys = noise::Keypair::<noise::X25519Spec>::new()
            .into_authentic(&local_key)?;

        let transport = libp2p::tcp::tokio::Transport::default()
            .upgrade(libp2p::core::upgrade::Version::V1)
            .authenticate(noise::NoiseAuthenticated::xx(noise_keys).unwrap())
            .multiplex(libp2p::mplex::MplexConfig::new())
            .boxed();

        let kad_config = KademliaConfig::default();
        let store = MemoryStore::new(peer_id);
        let kad = Kademlia::with_config(peer_id, store, kad_config);

        let swarm = SwarmBuilder::with_tokio_executor(transport, kad, peer_id).build();
        let (command_tx, mut command_rx) = mpsc::unbounded_channel::<DhtCommand>();

        let mut node = DhtNode { swarm, command_tx };
        node.spawn_command_handler(command_rx).await;
        Ok(node)
    }

    async fn spawn_command_handler(&mut self, mut rx: mpsc::UnboundedReceiver<DhtCommand>) {
        while let Some(cmd) = rx.recv().await {
            match cmd {
                DhtCommand::Bootstrap(addr_str) => {
                    if let Ok(addr) = addr_str.parse::<libp2p::Multiaddr>() {
                        let peer_id = PeerId::random();
                        self.swarm.behaviour_mut().add_address(&peer_id, addr);
                        self.swarm.behaviour_mut().bootstrap().unwrap();
                    }
                }
                DhtCommand::PutRecord { key, value } => {
                    self.swarm.behaviour_mut().put_record(
                        libp2p::kad::Record::new(key, value),
                        libp2p::kad::Quorum::One,
                    );
                }
                DhtCommand::GetRecord { key, respond_to } => {
                    self.swarm.behaviour_mut().get_record(&key);
                    // Ответ обрабатывается в событиях, здесь опущено для краткости
                }
            }
        }
    }

    pub async fn run(mut self) {
        loop {
            tokio::select! {
                event = self.swarm.select_next_some() => {
                    if let SwarmEvent::Behaviour(KademliaEvent::GetRecordResult(result)) = event {
                        // TODO: обработать результат
                    }
                }
                _ = tokio::time::sleep(Duration::from_secs(60)) => {
                    self.swarm.behaviour_mut().bootstrap().unwrap();
                }
            }
        }
    }

    pub fn command_sender(&self) -> mpsc::UnboundedSender<DhtCommand> {
        self.command_tx.clone()
    }
}
