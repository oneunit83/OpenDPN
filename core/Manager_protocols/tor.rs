pub async fn start_tor(config: &TorConfig) -> Result<(), Box<dyn std::error::Error>> {
    let tor_path = "/data/data/com.opendpn.app/tor/tor"; // путь к бинарнику
    let mut cmd = tokio::process::Command::new(tor_path);
    cmd.arg("-f").arg(config.torrc_path);
    cmd.arg("--SocksPort").arg("9050");
    // добавьте опции для obfs4/snowflake
    let child = cmd.spawn()?;
    // сохранить child для управления
    Ok(())
}