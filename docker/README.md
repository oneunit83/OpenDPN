# OpenDPN Docker Builder

Сборка всех платформ через Docker на Garuda Linux (x86_64) с эмуляцией ARM64.

## 🚀 Быстрый старт

```bash
# 1. Установите Docker на Garuda
sudo pacman -S docker docker-buildx
sudo systemctl enable --now docker
sudo usermod -aG docker $USER
# Выйдите и войдите заново!

# 2. Скопируйте файлы в проект
cp -r docker/* ~/opendpn_v2/docker/
cd ~/opendpn_v2

# 3. Соберите всё
./docker/build_docker.sh all
```

## 📋 Что собирается

| Команда | Цель | Артефакт |
|---------|------|----------|
| `./build_docker.sh linux` | Linux x86_64 Desktop | `build/opendpn-linux-x64.tar.gz` |
| `./build_docker.sh android` | Android APK + AAB | `build/docker-android/*.apk, *.aab` |
| `./build_docker.sh arm64` | Linux ARM64 + QEMU | `build/arm64/*.so`, `build/opendpn-linux-arm64.tar.gz` |
| `./build_docker.sh all` | Всё выше | Все артефакты |
| `./build_docker.sh clean` | Очистка | Удаляет образы и build/ |

## 🏗 Архитектура Docker

```
┌─────────────────────────────────────────────┐
│         Garuda Linux x86_64                 │
│  ┌───────────────────────────────────────┐  │
│  │  Docker + Buildx + QEMU               │  │
│  │  ┌─────────┐ ┌─────────┐ ┌────────┐ │  │
│  │  │ Linux   │ │ Android │ │ ARM64  │ │  │
│  │  │ x86_64  │ │ (multi) │ │ (QEMU) │ │  │
│  │  │ native  │ │ native  │ │ emul.  │ │  │
│  │  └─────────┘ └─────────┘ └────────┘ │  │
│  └───────────────────────────────────────┘  │
└─────────────────────────────────────────────┘
```

## 🐳 Dockerfile'ы

| Файл | Назначение | Базовый образ |
|------|-----------|---------------|
| `Dockerfile.rust-arm64` | Rust core для ARM64 | `rust:1.75-bookworm` (arm64) |
| `Dockerfile.flutter-linux` | Flutter Linux x64 | `ubuntu:22.04` (amd64) |
| `Dockerfile.flutter-linux-arm64` | Flutter Linux ARM64 | `ubuntu:22.04` (arm64) |
| `Dockerfile.flutter-android` | Flutter Android | `ubuntu:22.04` (amd64) + Android SDK |

## 🔧 Подробно: ARM64 через QEMU

### 1. Включите QEMU binfmt
```bash
docker run --rm --privileged multiarch/qemu-user-static --reset -p yes
```

### 2. Создайте buildx builder
```bash
docker buildx create --name opendpn-builder --driver docker-container --bootstrap --use
```

### 3. Соберите ARM64
```bash
# Только Rust .so (быстро)
docker buildx build --platform linux/arm64 -f docker/Dockerfile.rust-arm64 -t opendpn-rust-arm64 --load .
docker run --rm -v $(pwd)/build/arm64:/out opendpn-rust-arm64

# Полный Flutter bundle (медленно, эмуляция)
docker buildx build --platform linux/arm64 -f docker/Dockerfile.flutter-linux-arm64 -t opendpn-linux-arm64 --load .
```

## ⚡ Скорость сборки

| Таргет | Время на Ryzen 7 5800X |
|--------|------------------------|
| Linux x64 | 2-3 мин |
| Android | 5-7 мин |
| ARM64 .so | 3-5 мин |
| ARM64 full bundle | 15-25 мин (QEMU эмуляция) |

## 🐛 Типичные проблемы

### `permission denied` при docker run
```bash
sudo usermod -aG docker $USER
# Перелогиньтесь!
```

### QEMU не работает
```bash
# На Garuda нужен модуль ядра
sudo modprobe binfmt_misc
# Или:
sudo pacman -S qemu-user-static-binfmt
```

### Buildx не видит QEMU
```bash
docker run --rm --privileged multiarch/qemu-user-static --reset -p yes
docker buildx rm opendpn-builder 2>/dev/null || true
docker buildx create --name opendpn-builder --driver docker-container --bootstrap --use
```

### Out of memory при ARM64 сборке
```bash
# Увеличьте лимит памяти Docker
docker system prune -f
# Или добавьте swap:
sudo fallocate -l 8G /swapfile
sudo chmod 600 /swapfile
sudo mkswap /swapfile
sudo swapon /swapfile
```

## 📤 GitHub Actions + Docker

Можно комбинировать: GitHub Actions запускает Docker-сборку:

```yaml
# .github/workflows/docker-build.yml
jobs:
  docker-build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Set up QEMU
        uses: docker/setup-qemu-action@v3
      - name: Set up Docker Buildx
        uses: docker/setup-buildx-action@v3
      - name: Build all
        run: ./docker/build_docker.sh all
      - name: Upload artifacts
        uses: actions/upload-artifact@v4
        with:
          path: build/*
```

## 📦 Результат

После `./build_docker.sh all`:

```
build/
├── opendpn-linux-x64.tar.gz       ← Linux Desktop
├── opendpn-linux-arm64.tar.gz     ← Linux ARM64 (Pi, серверы)
├── docker-android/
│   ├── opendpn-android.apk        ← Android universal
│   └── opendpn-android.aab        ← Play Store
└── arm64/
    └── libopendpn_core.so         ← Rust ARM64 library
```

## 🎯 Итог

Docker на Garuda позволяет собрать **всё кроме iOS/macOS** (Apple требует macOS + Xcode).

| Платформа | Docker | Статус |
|-----------|--------|--------|
| Linux x64 | ✅ Нативно | Быстро |
| Linux ARM64 | ✅ QEMU | Медленно, но работает |
| Android | ✅ Нативно | Быстро |
| Windows | ✅ Cross (MinGW) | Средне |
| iOS | ❌ Невозможно | Только macOS |
| macOS | ❌ Невозможно | Только macOS |
