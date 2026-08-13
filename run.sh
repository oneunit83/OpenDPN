cd ~/GitHub/OpenDPN_v2

# 1. Починить папку app/src (переименовать src\r в src)
mv app/src$'\r' app/src  || mv app/src\\r app/src  || true

# 2. Создать app/src/main.rs (или lib.rs)
mkdir -p app/src
cat > app/src/main.rs << 'EOF'
fn main() {
    println!("OpenDPN App");
}
EOF

# 3. Починить app/Cargo.toml
cat > app/Cargo.toml << 'EOF'
[package]
name = "opendpn_app"
version = "0.2.0"
edition = "2021"

[[bin]]
name = "opendpn_app"
path = "src/main.rs"
EOF

# 4. Проверить структуру
echo "=== Структура app/ ==="
ls -la app/
ls -la app/src/

# 5. Проверить cargo локально
cargo check

# 6. Пересобрать в Docker
docker buildx build \
    --no-cache \
    --platform linux/amd64 \
    -f docker/Dockerfile.flutter-linux \
    -t opendpn:linux-x64 \
    --output type=local,dest=./build \
    .
