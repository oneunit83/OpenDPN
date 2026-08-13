# build_rust_android_arm64.sh


cd rust_core

# cargo-ndk автоматически использует правильный linker из NDK
cargo ndk -t arm64-v8a -o ../flutter_app/android/app/src/main/jniLibs build --release
cargo ndk -t armeabi-v7a -o ../flutter_app/android/app/src/main/jniLibs build --release
