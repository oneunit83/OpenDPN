#cd ~/GitHub/OpenDPN_v2

# 1. Flutter SDK на хосте (скачали?)
ls flutter/bin/flutter && echo "✅ Flutter OK" || echo "❌ Скачайте Flutter"

# 2. Ваш Rust-код на месте?
ls core/src/lib.rs && echo "✅ core OK" || echo "❌ Нет core/src/lib.rs"
ls mobile/src/lib.rs && echo "✅ mobile OK" || echo "❌ Нет mobile/src/lib.rs"
ls app/src/main.rs && echo "✅ app OK" || echo "❌ Нет app/src/main.rs"

# 3. Cargo.toml цел?
cargo check && echo "✅ Rust компилируется" || echo "❌ Ошибка в Cargo.toml"
