#cd ~/GitHub/OpenDPN_v2

# Создать структуру workspace
#mkdir -p core/src mobile/src app/src

# core — основная библиотека
cat > core/Cargo.toml << 'EOF'
[package]
name = "opendpn_core"
version = "0.1.0"
edition = "2021"

[lib]
name = "opendpn_core"
crate-type = ["cdylib", "staticlib", "rlib"]
EOF

cat > core/src/lib.rs << 'EOF'
pub fn init() { println!("OpenDPN Core"); }
EOF

# mobile — для Android
cat > mobile/Cargo.toml << 'EOF'
[package]
name = "opendpn_mobile"
version = "0.1.0"
edition = "2021"

[lib]
name = "opendpn_mobile"
crate-type = ["cdylib"]
EOF

cat > mobile/src/lib.rs << 'EOF'
pub fn init() { println!("OpenDPN Mobile"); }
EOF

# app — бинарник (опционально)
cat > app/Cargo.toml << 'EOF'
[package]
name = "opendpn_app"
version = "0.1.0"
edition = "2021"
EOF

cat > app/src/main.rs << 'EOF'
fn main() { println!("OpenDPN App"); }
EOF
