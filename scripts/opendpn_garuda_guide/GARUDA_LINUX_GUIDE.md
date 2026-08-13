# OpenDPN на Garuda Linux — Полный Гайд

> Garuda Linux = Arch-based, поэтому используем `pacman` + `yay`/`paru`

---

## 📋 Что вы получите

| Платформа | Формат | Как запустить |
|-----------|--------|---------------|
| **Linux (Garuda)** | `tar.gz` bundle | Распаковать → `./opendpn` |
| **Android** | `.apk` + `.aab` | `flutter install` или ADB |
| **Windows** | `.dll` (cross) | Интеграция в Flutter Windows |
| **GitHub Release** | Все артефакты | Скачать с Releases страницы |

---

## 🚀 Быстрый старт (3 команды)

```bash
# 1. Установка зависимостей (один раз)
chmod +x setup_garuda.sh && ./setup_garuda.sh

# 2. Перезагрузите терминал или:
source ~/.bashrc

# 3. Сборка + пуш на GitHub
./push_github.sh YOUR_GITHUB_USERNAME v0.1.0
```

---

## 🔧 Пошаговая установка

### Шаг 1: Зависимости

```bash
sudo pacman -Syu --noconfirm
sudo pacman -S --needed base-devel git cmake ninja clang gtk3 python python-pip

# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Android SDK (если нужен Android)
mkdir -p ~/Android/cmdline-tools
cd /tmp
wget https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip
unzip commandlinetools-linux-*.zip
mv cmdline-tools ~/Android/cmdline-tools/latest
export ANDROID_HOME=$HOME/Android
export PATH=$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH
yes | sdkmanager --licenses
sdkmanager "platform-tools" "platforms;android-34" "ndk;26.1.10909125"

# cargo-ndk
cargo install cargo-ndk

# Flutter
sudo pacman -S flutter
flutter doctor

# MinGW (для Windows cross-compile)
sudo pacman -S mingw-w64-gcc

# GitHub CLI
sudo pacman -S github-cli
gh auth login
```

### Шаг 2: Клонирование / распаковка проекта

```bash
# Если скачали ZIP:
cd ~/Downloads
unzip opendpn_v2.zip
cd opendpn_v2

# Или git clone:
git clone https://github.com/YOUR_USERNAME/opendpn.git
cd opendpn
```

### Шаг 3: Сборка

```bash
# Полная сборка (Linux + Android + Windows DLL)
./scripts/build_garuda.sh

# Или по частям:
cd rust_core
cargo build --release                                    # Linux
cargo ndk -t arm64-v8a -o ../flutter_app/android/app/src/main/jniLibs build --release  # Android
cargo build --release --target x86_64-pc-windows-gnu     # Windows

cd ../flutter_app
flutter gen-l10n
flutter build linux --release                            # Linux Desktop
flutter build apk --release                              # Android APK
```

### Шаг 4: Запуск

```bash
# Linux Desktop
cd build/flutter-linux
./opendpn

# Android
flutter install
# или
adb install build/app/outputs/flutter-apk/app-release.apk
```

---

## 📤 Публикация на GitHub

### Вариант A: Автоматический (рекомендуется)

```bash
# Создайте пустой репозиторий на https://github.com/new
# НЕ добавляйте README, .gitignore, license

./scripts/push_github.sh YOUR_GITHUB_USERNAME v0.1.0
```

Скрипт автоматически:
1. Инициализирует git
2. Закоммитит весь код
3. Запушит на GitHub
4. Соберёт бинарники
5. Создаст Release с артефактами

### Вариант B: Ручной

```bash
# 1. Создайте репозиторий на GitHub (пустой)

# 2. Локально
git init
git add .
git commit -m "Initial OpenDPN release"
git branch -M main
git remote add origin https://github.com/YOUR_USERNAME/opendpn.git
git push -u origin main

# 3. Создайте tag для автосборки
git tag v0.1.0
git push origin v0.1.0

# 4. GitHub Actions автоматически соберёт все платформы!
#    Смотрите вкладку Actions → CI workflow
```

### Вариант C: GitHub CLI

```bash
gh repo create opendpn --public --source=. --remote=origin --push
gh release create v0.1.0 --title "OpenDPN v0.1.0" --notes "First release"
```

---

## 🏗 Структура после сборки

```
opendpn/
├── rust_core/              # Исходный код Rust
├── flutter_app/            # Исходный код Flutter
├── scripts/
│   ├── setup_garuda.sh     # Установка зависимостей
│   ├── build_garuda.sh     # Полная сборка
│   └── push_github.sh      # Пуш + релиз
├── build/                  # Готовые бинарники
│   ├── flutter-linux/      # Linux bundle
│   ├── flutter-android/      # APK + AAB
│   ├── windows/              # DLL
│   ├── opendpn-linux-x64.tar.gz
│   ├── opendpn-android.zip
│   └── opendpn-windows-dll.zip
└── .github/workflows/
    ├── ci.yml                # Автосборка на PR/push
    └── release.yml           # Авторелиз на tag
```

---

## 🐛 Типичные проблемы на Garuda

### `flutter doctor` не видит Android SDK
```bash
export ANDROID_HOME=$HOME/Android
export PATH=$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH
# Добавьте в ~/.bashrc
```

### `cargo-ndk` не найден NDK
```bash
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/26.1.10909125
# Или укажите в build.gradle:
# android { ndkVersion "26.1.10909125" }
```

### MinGW не найден при cross-compile Windows
```bash
sudo pacman -S mingw-w64-gcc
rustup target add x86_64-pc-windows-gnu
```

### Flutter build linux ошибка `libblkid`
```bash
sudo pacman -S lib32-gcc-libs lib32-glibc libepoxy
```

### Git push требует пароль
```bash
# Используйте SSH или GitHub CLI:
gh auth login
# Или настройте SSH ключ:
ssh-keygen -t ed25519 -C "your@email.com"
cat ~/.ssh/id_ed25519.pub  # Добавьте на GitHub → Settings → SSH Keys
```

---

## 🔄 Обновление после изменений

```bash
# После правки кода:
git add .
git commit -m "feat: ваши изменения"
git push

# Для нового релиза:
git tag v0.1.1
git push origin v0.1.1
# GitHub Actions автоматически соберёт и выложит новый Release!
```

---

## 📦 Что попадёт в GitHub Release

При создании tag `v*` автоматически собирается:

| Артефакт | Платформа | Размер ~ |
|----------|-----------|----------|
| `opendpn-linux-x64.tar.gz` | Linux x86_64 | 30-50 MB |
| `opendpn-android.apk` | Android universal | 20-40 MB |
| `opendpn-android.aab` | Android Play Store | 20-40 MB |
| `opendpn-windows-dll.zip` | Windows DLL | 5 MB |

---

## 🎉 Готово!

Ваш OpenDPN теперь:
- ✅ Собирается на Garuda Linux
- ✅ Работает локально
- ✅ Опубликован на GitHub
- ✅ Автособирается через GitHub Actions
- ✅ Доступен пользователям через Releases
