//.......rs

use anyhow::{Result, anyhow};
use std::process::Stdio;
use tokio::process::{Child, Command};
use crate::config::I2pConfig;

pub struct I2pManager {
    child: Option<Child>,
}

impl I2pManager {
    pub fn new() -> Self {
        Self { child: None }
    }

    /// Запускает i2pd с SOCKS-прокси на указанном порту
    pub async fn start(&mut self, config: &I2pConfig, i2pd_binary: &str) -> Result<()> {
        if self.child.is_some() {
            return Err(anyhow!("I2P already running"));
        }

        let mut cmd = Command::new(i2pd_binary);
        // Включаем SOCKS-прокси
        cmd.arg("--socksproxy.enabled=true");
        cmd.arg("--socksproxy.address=127.0.0.1");
        cmd.arg("--socksproxy.port").arg(config.socks_port.to_string());
        // Указываем каталог данных (можно изменить для Android)
        cmd.arg("--datadir").arg("/tmp/i2pd-data");
        // Отключаем лишние сервисы (опционально)
        cmd.arg("--sam.enabled=false");
        cmd.arg("--bob.enabled=false");
        cmd.arg("--i2cp.enabled=false");
        // Логирование в stderr (можно отключить)
        cmd.arg("--log=stdout");
        cmd.stdout(Stdio::null());
        cmd.stderr(Stdio::null());

        let child = cmd.spawn()?;
        self.child = Some(child);
        Ok(())
    }

    /// Останавливает i2pd
    pub async fn stop(&mut self) -> Result<()> {
        if let Some(mut child) = self.child.take() {
            child.kill().await?;
            child.wait().await?;
        }
        Ok(())
    }

    /// Проверяет, работает ли процесс
    pub fn is_running(&self) -> bool {
        self.child.as_ref().map(|c| c.id().is_some()).unwrap_or(false)
    }
}