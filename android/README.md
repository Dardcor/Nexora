# Nexora for Android

The Android application uses Android WebView for websites and a Rust native library for navigation and SQLite-backed browser records. Android's WebView owns cookies and site storage. Nexora does not provide Chrome account sync or use a Nexora cloud account.

The minimum supported Android version is Android 8.0 (API 26). Android stores Nexora's SQLite database in the application's private no-backup files directory. Downloaded files use Android's download and document storage APIs.

## Install a release APK

Download an APK from [GitHub Releases](https://github.com/Dardcor/Nexora/releases). The `v0.1.0` release contains `nexora-android.apk` for ARM64 and x86_64, and `nexora-android-universal.apk` for ARM64, ARMv7, x86_64, and x86. Check the release notes for later versions because their assets can differ.

Android may require permission to install apps from the source you used to download the APK. An update must use the same Android signing key as the installed version. Nexora's public release workflow needs the project's signing secrets to produce a signed stable APK.

## Build prerequisites

- Current stable Rust toolchain
- JDK 27, as used by CI
- Gradle 9.9.4
- Android SDK Platform 36
- Android Build Tools 37.0.0
- Android NDK 30.0.16248370
- `ANDROID_HOME` and `ANDROID_NDK_HOME` set to the installed SDK and NDK
- `cargo-ndk` 4.1.2

## Build a debug APK

Run these commands from the repository root. The command builds the ARM64 and x86_64 native libraries used by the default app configuration.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install --locked --version 4.1.2 cargo-ndk
cd android/native
cargo ndk -t arm64-v8a -t x86_64 -P 26 -o ../app/src/main/jniLibs build --locked --release
cd ..
gradle --no-daemon :app:assembleDebug
```

The APK is written to `android/app/build/outputs/apk/debug/app-debug.apk`. Install it on an Android 8.0 or newer device or emulator with a supported ABI.

To include ARMv7 and x86, add the Rust targets `armv7-linux-androideabi` and `i686-linux-android`. Run this from the repository root:

```sh
cd android/native
rustup target add armv7-linux-androideabi i686-linux-android
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -t x86 -P 26 -o ../app/src/main/jniLibs build --locked --release
cd ..
gradle --no-daemon -PuniversalAbis :app:assembleDebug
```

## Build a signed release APK

Set `ANDROID_KEYSTORE_PATH`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, and `ANDROID_KEY_PASSWORD`, then run this from `android` after building the native libraries:

```sh
gradle --no-daemon :app:assembleRelease
```

The APK is written to `app/build/outputs/apk/release/app-release.apk`. Keep the signing key secure and use the same key for future updates. Increase `NEXORA_VERSION_CODE` for each published version.

GitHub Actions reads `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, and `ANDROID_KEY_PASSWORD` from repository secrets for stable releases. Without those credentials, the stable package workflow stops instead of publishing an unsigned release APK.
