# OpenDPN Platform Icons

Готовые иконки для всех платформ на основе концепта **P2P Node Mesh**.

## Структура

```
opendpn_icons/
├── android/
│   ├── drawable/
│   │   ├── ic_launcher_foreground.svg    # Adaptive icon foreground (108x108)
│   │   └── ic_launcher_background.svg    # Adaptive icon background
│   └── mipmap-anydpi-v26/
│       ├── ic_launcher.xml               # Adaptive icon XML
│       └── ic_launcher_round.xml
├── ios/
│   └── AppIcon.appiconset/
│       ├── icon.svg                        # 1024x1024 base
│       └── Contents.json                   # Все размеры для Xcode
├── macos/
│   └── AppIcon.appiconset/
│       ├── icon.svg                        # 1024x1024 с прозрачностью
│       └── Contents.json
├── windows/
│   └── icon.svg                            # 256x256 base
├── web/
│   ├── favicon.svg                         # 32x32
│   └── apple-touch-icon.svg                # 180x180
└── generate_icons.py                       # Генератор PNG
```

## Быстрый старт

### 1. Сгенерировать все PNG

```bash
cd opendpn_icons
pip install cairosvg pillow
python generate_icons.py
```

Результат появится в `generated/`:
- `generated/android/` — mipmap-mdpi..xxxhdpi + play store
- `generated/ios/AppIcon.appiconset/` — все 18 размеров + Contents.json
- `generated/macos/AppIcon.appiconset/` — 10 размеров + Contents.json
- `generated/windows/` — 16 размеров
- `generated/web/` — favicon, apple-touch-icon, android-chrome
- `generated/flutter_assets/` — logo.svg + 512/1024 PNG

### 2. Использование в проектах

**Flutter:**
```bash
cp generated/flutter_assets/logo.svg ../flutter_app/assets/
# Добавьте в pubspec.yaml:
# flutter:
#   assets:
#     - assets/logo.svg
```

**Android:**
```bash
cp -r android/drawable ../flutter_app/android/app/src/main/res/
cp -r android/mipmap-anydpi-v26 ../flutter_app/android/app/src/main/res/
# Или скопируйте generated/android/mipmap-* в res/
```

**iOS:**
```bash
cp -r generated/ios/AppIcon.appiconset ../flutter_app/ios/Runner/Assets.xcassets/
```

**macOS:**
```bash
cp -r generated/macos/AppIcon.appiconset ../flutter_app/macos/Runner/Assets.xcassets/
```

**Windows:**
```bash
cp generated/windows/icon_256x256.png ../flutter_app/windows/runner/resources/app_icon.ico
# Или конвертируйте в .ico через icotool
```

**Web:**
```bash
cp generated/web/* ../docs/
```

## Концепт

**P2P Node Mesh** — сеть связанных узлов с замком в центре.
- Синий градиент (#06b6d4 → #3b82f6)
- Тёмный фон (#0f172a)
- Масштабируется от 16×16 до 1024×1024
