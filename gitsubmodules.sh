# 1. Создать/исправить .gitmodules
cat > .gitmodules << 'EOF'
[submodule "flutter"]
    path = flutter
    url = https://github.com/flutter/flutter.git
    branch = stable
EOF

# 2. Синхронизировать конфигурацию
git submodule sync

# 3. Инициализировать
git submodule update --init --recursive
