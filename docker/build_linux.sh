#!/bin/bash
set -e
cd /app/flutter
flutter pub get
flutter build linux --release
cd build/linux/x64/release/bundle
tar czf /app/build/opendpn-linux-x64.tar.gz .
