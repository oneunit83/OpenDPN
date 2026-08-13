# OpenDPN v2 — Полная установка с нуля

## Структура проекта (ваша)

```
opendpn_v2/
├── pubspec.yaml          ← Flutter (в корне!)
├── Cargo.toml            ← Rust (в корне!)
├── lib/                  ← Dart код
├── android/              ← Android конфиг
├── docker/               ← Docker сборка
│   ├── Dockerfile.flutter-linux
│   ├── Dockerfile.flutter-linux-arm64
│   ├── Dockerfile.flutter-android
│   ├── Dockerfile.rust-arm64
│   ├── build_docker.sh
│   └── docker-compose.yml
├── .github/
│   └── workflows/        ← GitHub Actions
│       ├── build.yml
│       ├── release.yml
│       └── pr-check.yml
├── keenetic-ultra/       ← Lua скрипты для роутера
│   ├── install.sh
│   ├── dpn-controller.lua
│   ├── dpn-api.lua
│   ├── dpn-genkey.lua
│   ├── peers.json
│   └── S99opendpn
└── README-SETUP.md       ← этот файл
```

## 1. Docker сборка на Garuda

```bash
# Установить Docker
sudo pacman -S docker docker-buildx qemu-user-static-binfmt
sudo systemctl enable --now docker
sudo usermod -aG docker $USER
# ПЕРЕЛОГИНЬТЕСЬ!

# Сборка
./docker/build_docker.sh all
```

| Команда | Платформа | Время |
|---------|-----------|-------|
| `./build_docker.sh linux` | Linux x64 | 2-3 мин |
| `./build_docker.sh android` | Android | 5-7 мин |
| `./build_docker.sh arm64` | Linux ARM64 (QEMU) | 15-25 мин |
| `./build_docker.sh all` | Всё | 30-40 мин |

## 2. GitHub Actions

```bash
# Запушить на GitHub
git add .
git commit -m "feat: initial OpenDPN v2"
git push origin main

# Создать релиз
git tag v0.1.0
git push origin v0.1.0
# GitHub автоматически соберёт все платформы и создаст Release
```

## 3. Keenetic Ultra

```bash
# На роутере по SSH
sh /opt/etc/opendpn/install.sh
/opt/bin/lua /opt/etc/opendpn/dpn-genkey.lua
# Скопируйте ключ в peers.json, настройте пиров
/opt/etc/init.d/S99opendpn start
```

## Исправленные баги (по сравнению с прошлыми версиями)

- ✅ Добавлен `wget` в Ubuntu (был не установлен)
- ✅ Flutter/Rust собираются из корня (`/app/`), не из `/app/flutter/`
- ✅ Правильные пути к `pubspec.yaml` и `Cargo.toml`
- ✅ QEMU автоматически включается для ARM64
- ✅ GitHub Actions с кэшированием
- ✅ Keenetic Ultra Lua-скрипты
