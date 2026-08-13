# install_crosscompile.sh


# ARM64 (aarch64) - Raspberry Pi 4, ARM серверы, Apple Silicon Linux
sudo pacman -S aarch64-linux-gnu-gcc

# ARMv7 (armhf) - старые платы
sudo pacman -S arm-linux-gnueabihf-gcc

# Добавляем Rust targets
rustup target add aarch64-unknown-linux-gnu
rustup target add armv7-unknown-linux-gnueabihf
