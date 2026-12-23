# Nexora untuk iPhone dan iPad

Aplikasi memakai SwiftUI dan WKWebView untuk antarmuka serta situs. Bridge Rust menangani navigasi dan penyimpanan lokal. Target minimum iOS dan iPadOS 17.

## Memasang dari GitHub

[GitHub Releases](https://github.com/Dardcor/Nexora/releases) dapat menyediakan IPA pengembangan tanpa tanda tangan. IPA tersebut memerlukan signing dan provisioning Apple yang sesuai sebelum dapat dipasang pada perangkat. Gunakan Xcode atau metode distribusi Apple yang sesuai dengan profil perangkat. Build simulator hanya berjalan pada simulator Xcode.

## Build simulator

Pasang Xcode, XcodeGen, dan Rust stabil pada macOS. Jalankan dari direktori `ios`.

```sh
bash build-rust.sh simulator
xcodegen generate
xcodebuild -project Nexora.xcodeproj -scheme Nexora -configuration Release \
  -sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
  ARCHS="$(uname -m)" ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO -derivedDataPath build build
```

Hasilnya berada di `build/Build/Products/Release-iphonesimulator/Nexora.app`.

## Build perangkat

Jalankan `bash build-rust.sh device`, buat proyek dengan `xcodegen generate`, lalu pilih tim dan profil signing yang sesuai di Xcode. Untuk distribusi melalui TestFlight, buat arsip bertanda tangan dengan akun Apple Developer yang memiliki akses ke aplikasi.

Jika aplikasi telah terbit di App Store, set variabel repositori `NEXORA_APP_STORE_URL` agar [GitHub Releases](https://github.com/Dardcor/Nexora/releases) menampilkan tautannya. IPA unsigned dari workflow pengembangan memerlukan signing sebelum dipasang pada perangkat.

## Bridge Rust

Permintaan bridge harus berupa UTF-8 dengan terminator NUL dan tetap valid sepanjang pemanggilan. Setiap respons non-null harus dilepas tepat sekali dengan `nexora_ios_release`. Situs di WKWebView tidak memiliki akses ke bridge.
