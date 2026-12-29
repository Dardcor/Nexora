# Nexora untuk Android

Nexora untuk Android memakai WebView sistem untuk menampilkan situs. Antarmuka Android terhubung ke core Rust untuk navigasi dan penyimpanan SQLite lokal. Minimum Android 8. Pencadangan aplikasi dinonaktifkan dalam manifest.

## Memasang APK

Unduh APK dari [GitHub Releases](https://github.com/Dardcor/Nexora/releases). Pilih APK universal jika tersedia. Paket pembaruan harus ditandatangani dengan kunci yang sama seperti versi yang sudah terpasang. Android dapat meminta izin pemasangan dari sumber yang dipilih.

## Persyaratan

Pasang Rust 1.101.0 atau lebih baru, JDK 27, Gradle 9.9.4, Android SDK Platform 36, Build Tools 37.0.0, dan NDK 30.0.16248370. Atur `ANDROID_HOME` dan `ANDROID_NDK_HOME` ke direktori SDK dan NDK.

## Build untuk pengujian

Jalankan dari root repositori.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install --locked --version 4.1.2 cargo-ndk
cd android/native
cargo ndk -t arm64-v8a -t x86_64 -P 26 -o ../app/src/main/jniLibs build --locked --release
cd ..
gradle --no-daemon :app:assembleDebug
```

APK pengujian berada di `app/build/outputs/apk/debug/app-debug.apk`. Pasang pada perangkat Android 8 atau lebih baru dengan ABI yang sesuai.

Untuk membangun semua ABI, tambahkan target `armv7-linux-androideabi` dan `i686-linux-android` melalui `rustup target add`. Jalankan `cargo ndk` dengan `-t arm64-v8a -t armeabi-v7a -t x86_64 -t x86`, lalu tambahkan `-PuniversalAbis` pada perintah Gradle.

## Build rilis

Atur `ANDROID_KEYSTORE_PATH`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, dan `ANDROID_KEY_PASSWORD`, lalu jalankan `gradle --no-daemon :app:assembleRelease` dari direktori `android`. Gunakan kunci yang sama untuk pembaruan aplikasi dan naikkan `NEXORA_VERSION_CODE` untuk setiap versi terbit. APK berada di `app/build/outputs/apk/release/`.

GitHub Actions memakai secret `ANDROID_KEYSTORE_BASE64` untuk keystore dan tiga secret signing lainnya. Simpan kunci di tempat aman agar pembaruan tetap dapat dipasang.
