//.....rs

use std::fs;
use ed25519_dalek::Keypair;
use rand::rngs::OsRng;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: generate_keys <output_file>");
        std::process::exit(1);
    }
    let path = Path::new(&args[1]);
    let mut csprng = OsRng;
    let keypair = Keypair::generate(&mut csprng);
    fs::write(path, keypair.secret.to_bytes()).expect("Failed to write key");
    let public_key = keypair.public;
    println!("Public key (hex): {}", hex::encode(public_key.to_bytes()));
}