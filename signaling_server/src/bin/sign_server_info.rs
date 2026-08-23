//.....rs

use ed25519_dalek::{Keypair, Signer};
use serde_json::json;
use std::fs;
use std::path::Path;

fn main() {
    // Парсим аргументы (упрощённо)
    let args: Vec<String> = std::env::args().collect();
    let mut key_file = "";
    let mut url = "";
    let mut country = "";
    let mut city = "";
    let mut lat = 0.0;
    let mut lon = 0.0;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--key" => { key_file = &args[i+1]; i += 2; }
            "--url" => { url = &args[i+1]; i += 2; }
            "--country" => { country = &args[i+1]; i += 2; }
            "--city" => { city = &args[i+1]; i += 2; }
            "--lat" => { lat = args[i+1].parse().unwrap(); i += 2; }
            "--lon" => { lon = args[i+1].parse().unwrap(); i += 2; }
            _ => { eprintln!("Unknown arg: {}", args[i]); i += 1; }
        }
    }

    let secret_bytes = fs::read(key_file).expect("Failed to read key");
    let secret = ed25519_dalek::SecretKey::from_bytes(&secret_bytes).unwrap();
    let public = ed25519_dalek::PublicKey::from(&secret);
    let keypair = Keypair { secret, public };

    let server_id = hex::encode(public.to_bytes());
    let info = json!({
        "server_id": server_id,
        "url": url,
        "public_key": hex::encode(public.to_bytes()),
        "country": country,
        "city": city,
        "latitude": lat,
        "longitude": lon,
    });

    let data_str = serde_json::to_string(&info).unwrap();
    let signature = keypair.sign(data_str.as_bytes());
    let mut info_with_sig = info.clone();
    info_with_sig["signature"] = json!(hex::encode(signature.to_bytes()));
    println!("{}", serde_json::to_string_pretty(&info_with_sig).unwrap());
}