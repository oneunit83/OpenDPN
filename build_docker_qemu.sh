# build_docker_qemu.sh


# Установите QEMU user-mode + binfmt
sudo pacman -S qemu-user-static qemu-user-static-binfmt

# Запустите сборку в ARM64-окружении через chroot/контейнер
# Проще через Docker:
docker run --rm --platform linux/arm64 -v $(pwd):/app -w /app \
  ghcr.io/cirruslabs/flutter:3.19.0 \
  sh -c "cd rust_core && cargo build --release && cd ../flutter_app && flutter build linux --release"
  