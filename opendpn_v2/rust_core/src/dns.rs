use reqwest;
use serde_json::Value;

pub async fn resolve_doh(hostname: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;

    let url = format!(
        "https://cloudflare-dns.com/dns-query?name={}&type=A",
        hostname
    );

    let resp = client
        .get(&url)
        .header("Accept", "application/dns-json")
        .send()
        .await?;

    let data: Value = resp.json().await?;
    let answers = data.get("Answer")
        .and_then(|a| a.as_array())
        .unwrap_or(&vec![])
        .iter()
        .filter_map(|a| a.get("data").and_then(|d| d.as_str()))
        .map(|s| s.to_string())
        .collect();

    Ok(answers)
}
