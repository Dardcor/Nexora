# Nexora

Nexora adalah browser lokal berbasis Rust. Antarmuka desktop dirender dengan widget Rust, jendela Tao, dan Wry untuk menampilkan situs web. Data profil disimpan di perangkat. Nexora tidak menyediakan akun cloud atau telemetri sendiri.

## Unduhan

Paket yang tersedia tercantum di [GitHub Releases](https://github.com/Dardcor/Nexora/releases). Pilih paket sesuai sistem operasi dan arsitektur perangkat. Ketersediaan paket bergantung pada tag dan hasil workflow rilis.

| Platform | Format dan persyaratan |
| --- | --- |
| Windows | EXE atau installer, bergantung pada rilis. Memerlukan WebView2 Runtime. |
| Linux | DEB atau RPM untuk arsitektur yang tercantum. Desktop memerlukan GTK 3, WebKitGTK 4.1, dan sesi X11. |
| macOS | DMG untuk Intel dan Apple Silicon, bergantung pada rilis. Minimum macOS 14. |
| Android | APK untuk ABI yang disertakan. Minimum Android 8. |
| iPhone dan iPad | Tautan App Store tersedia jika dikonfigurasi. IPA pengembangan memerlukan signing dan provisioning Apple. |

Checksum SHA-256 dan asal build dicantumkan di catatan rilis. Paket unsigned atau ad hoc memiliki batasan instalasi dari sistem operasi.

## Menjalankan desktop

Pasang Rust stabil. Windows memerlukan Visual Studio Build Tools dengan MSVC dan Windows SDK. Linux memerlukan paket pengembangan GTK 3 dan WebKitGTK 4.1. macOS memerlukan Xcode Command Line Tools.

```sh
cargo run --locked
```

Untuk memakai profil uji terpisah, set `NEXORA_DATA_DIR` ke direktori absolut sebelum menjalankan aplikasi. Mode privat dibuka dengan `--incognito`.

```sh
cargo run --locked -- --incognito
```

## Pengembangan

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

Pembangunan Android dijelaskan di [android/README.md](android/README.md). Pembangunan iPhone dan iPad dijelaskan di [ios/README.md](ios/README.md).

## Data dan keamanan

Riwayat, bookmark, pengaturan, sesi, dan catatan unduhan disimpan di SQLite per profil. Cookie dan penyimpanan situs dikelola oleh engine web. Mode privat memakai database memori dan penyimpanan engine sementara sesuai dukungan platform. Berkas yang diunduh tetap berada di disk.

Pada Windows, data Nexora disimpan di `%LOCALAPPDATA%\Dardcor\Nexora\data`. Data WebView2 persisten dipisahkan per profil di bawah direktori tersebut. Mode privat memakai direktori sementara Windows, terpisah dari lokasi EXE portable maupun installer. Berkas unduhan tetap masuk ke folder unduhan pengguna atau folder yang dipilih di Settings.

Di Windows, password lokal dienkripsi menggunakan kunci yang dilindungi DPAPI. Dukungan penyimpanan rahasia pada platform lain masih perlu diimplementasikan. Situs yang dibuka dapat mengirim permintaan jaringan melalui engine web.

Profil Nexora memisahkan penyimpanan situs. Akun Google di dalam situs mengikuti cookie dan kebijakan Google. Google dapat menolak OAuth dari WebView tertanam atau menampilkan verifikasi tambahan. Nexora tidak menyinkronkan akun Chrome. [Kebijakan OAuth Google](https://developers.google.com/identity/protocols/oauth2/policies) menjelaskan batasan tersebut.

Di Windows, menu Extensions mengelola ekstensi WebView2 dari folder lokal yang memuat `manifest.json`. Instalasi dari Chrome Web Store dan popup ekstensi belum tersedia. Folder ekstensi harus tetap tersedia setelah instalasi. Gunakan hanya ekstensi yang tepercaya.

SmartScreen dapat diaktifkan di Settings. Pemeriksaan reputasi daring dapat mengirim informasi situs dan unduhan ke Microsoft. Pengaturan ini mengikuti kebijakan Windows dan kemampuan WebView2. Latar halaman baru dibuat lokal dan dapat dimatikan di Settings.

## Rilis

Workflow [packages.yml](.github/workflows/packages.yml) membangun paket utama. [supplemental-packages.yml](.github/workflows/supplemental-packages.yml) menambahkan paket arsitektur dan format lain pada rilis yang sudah ada. Peta paket yang sudah terbit, paket tambahan, dan batas dukungan ada di [RELEASE_PLATFORMS.md](docs/RELEASE_PLATFORMS.md). Signing Android, distribusi iOS, dan notarization macOS memerlukan kredensial Apple atau Android pemilik yang dikonfigurasi di GitHub.

Paket Windows dan Linux tersedia menurut arsitektur yang dibangun CI. IPA iOS tanpa tanda tangan memerlukan provisioning Apple sebelum pemasangan. Build simulator digunakan untuk pengujian CI dan tidak dipublikasikan sebagai installer.

## Status

Fitur dan format paket bergantung pada platform, versi engine web bawaan sistem, dan hasil workflow rilis. Keterbatasan platform dicantumkan di bagian yang sesuai pada README ini.

## Lisensi

Lihat [LICENSE-MIT](LICENSE-MIT) dan metadata paket di [Cargo.toml](Cargo.toml).
