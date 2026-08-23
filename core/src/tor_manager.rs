use anyhow::{Result, anyhow};
use std::process::Stdio;
use tokio::process::{Child, Command};
use crate::config::TorConfig;

pub struct TorManager { child: Option<Child> }

impl TorManager {
    pub fn new() -> Self { Self { child: None } }

    pub async fn start(&mut self, config: &TorConfig, tor_binary: &str) -> Result<()> {
        if self.child.is_some() {
            return Err(anyhow!("Tor already running"));
        }
        let mut cmd = Command::new(tor_binary);
        cmd.arg("--SocksPort").arg(config.socks_port.to_string());
        cmd.arg("--DataDirectory").arg("/tmp/tor-data");
        cmd.arg("--Log").arg("notice stderr");
        if config.use_bridges {
            cmd.arg("--UseBridges").arg("1");
            match config.bridge_type.as_str() {
                "obfs4" => {
                    cmd.arg("--ClientTransportPlugin").arg("obfs4 exec /path/to/obfs4proxy");
                }
                "snowflake" => {
                    cmd.arg("--ClientTransportPlugin").arg("snowflake exec /path/to/snowflake-client");
                }
                _ => {}
            }
            for line in &config.bridge_lines {
                cmd.arg("--Bridge").arg(line);
            }
        }
        cmd.stdout(Stdio::null());
        cmd.stderr(Stdio::null());
        let child = cmd.spawn()?;
        self.child = Some(child);
        Ok(())
    }

    pub async fn stop(&mut self) -> Result<()> {
        if let Some(mut child) = self.child.take() {
            child.kill().await?;
            child.wait().await?;
        }
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.child.as_ref().map(|c| c.id().is_some()).unwrap_or(false)
    }
}