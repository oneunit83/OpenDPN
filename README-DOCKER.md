# OpenDPN v2 — Универсальная Docker сборка

## Что делает этот архив

Этот архив содержит **только инфраструктуру**:
- Docker сборку для Linux x64, ARM64, Android
- GitHub Actions CI/CD
- Keenetic Ultra Lua-скрипты

**В архиве НЕТ исходного кода** (core, mobile, app, lib) — это ваш проект!

## Универсальные Dockerfile'ы

Теперь Dockerfile'ы **автоматически адаптируются** к вашей структуре:

| Если у вас... | Dockerfile сделает |
|---------------|-------------------|
| Workspace с `opendpn_core` | `cargo build --release -p opendpn_core` |
| Обычный `Cargo.toml` | `cargo build --release` |
| Нет `Cargo.toml` | Пропустит Rust, соберёт только Flutter |
| Нет `pubspec.yaml` | Пропустит Flutter, соберёт только Rust |

Также автоматически ищет `.so` файлы в `target/` и копирует их.

## Быстрый старт

```bash
cd ~/GitHub/OpenDPN_v2

# Удалить старое
rm -rf docker/ .github/ keenetic-ultra/
rm -f .dockerignore Dockerfile.* docker-compose.yml build_*.sh

# Распаковать
unzip -o ~/Downloads/opendpn_v2_universal.zip

# Права
chmod +x docker/build_docker.sh

# Очистить Docker-кэш
docker system prune -f

# Собрать
./docker/build_docker.sh linux
```

## Структура вашего проекта

Минимальная структура для сборки:

```
OpenDPN_v2/
├── Cargo.toml          # Rust (lib или bin)
├── src/
│   └── lib.rs          # или main.rs
├── pubspec.yaml        # Flutter
├── lib/
│   └── main.dart
├── android/            # для Android сборки
└── docker/             # из этого архива
```

Или workspace:

```
OpenDPN_v2/
├── Cargo.toml          # [workspace]
├── core/
│   └── Cargo.toml      # [lib] name = "opendpn_core"
├── mobile/
│   └── Cargo.toml      # [lib] name = "opendpn_mobile"
├── pubspec.yaml
├── lib/
└── docker/
```
