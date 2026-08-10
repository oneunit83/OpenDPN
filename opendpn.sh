!#/bin/bash
cd ~/opendpn_v2
# 1. Rust-core
cd rust_core
cargo build --release
cp target/release/libopendpn_core.so ../flutter_app/linux/

# 2. Flutter GUI
cd ../flutter_app
flutter gen-l10n
flutter build linux --release

# 3. Run
./build/linux/x64/release/bundle/opendpn
