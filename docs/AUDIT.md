# Audit Nexora

## Cakupan

Audit dilakukan pada kode desktop, bridge mobile, aset, dokumentasi, dan workflow rilis. Pengujian interaksi dilakukan pada Windows dengan profil sementara dan situs lokal. Data profil pengguna tidak digunakan dalam pengujian.

## Temuan dan perbaikan

| Area | Perubahan |
| --- | --- |
| Sesi | Jendela baru meneruskan ID profil yang dipilih. Pemilihan profil untuk satu jendela tidak mengubah sesi jendela lain. URL autentikasi dan URL bertanda tangan dipertahankan. |
| Cookie | Dua cookie sintetis bertahan setelah aplikasi ditutup dan dibuka kembali pada profil yang sama. |
| Memori | WebView yang kembali ke halaman internal dilepas jika tidak sedang mengunduh. Tab latar yang memenuhi syarat dapat ditangguhkan melalui WebView2. Statistik blokir ditulis dalam transaksi berkelompok untuk mengurangi operasi disk. |
| Keamanan | Filter tidak memblokir sumber dari host halaman yang sama. Pemeriksaan URL kandidat dilakukan sebelum membaca status WebView. SmartScreen daring memerlukan pilihan pengguna. |
| Dependensi | SQLite bawaan diperbarui melalui `rusqlite` 0.41. `serde_json`, `url`, dan `cookie` juga diperbarui untuk menutup advisori yang teridentifikasi. |
| Antarmuka | Halaman tab baru memiliki pemandangan lokal. Menu ekstensi Windows membaca daftar dari WebView2 dan menyediakan pengelolaan folder ekstensi lokal. |
| Rilis | Workflow menulis checksum ke catatan rilis dan tidak menerbitkan ZIP simulator sebagai installer. Paket platform memakai format distribusi masing-masing. |

## Batasan

Login Google nyata belum diuji. Google dapat menolak OAuth dari WebView tertanam atau meminta verifikasi tambahan. [Kebijakan Google](https://developers.google.com/identity/protocols/oauth2/policies) menjelaskan persyaratan OAuth. Popup yang dibuka sebagai tab belum mempertahankan hubungan `window.opener`.

WebView2 memakai beberapa proses. Jumlah dan penggunaan memorinya bergantung pada situs, runtime, dan fitur yang aktif. Pengukuran terkontrol untuk 1, 10, dan 30 tab masih diperlukan. [Dokumentasi proses WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model) menjelaskan model prosesnya.

Pengelola ekstensi Windows mendukung folder lokal. Instalasi dari Chrome Web Store dan popup ekstensi belum tersedia. Pengujian visual mencakup daftar ekstensi. Instalasi, pengubahan, dan penghapusan ekstensi belum diuji melalui UI.

Build dan pemasangan pada Linux, macOS, Android, serta iOS memerlukan runner atau perangkat masing-masing. IPA iOS tanpa tanda tangan memerlukan signing dan provisioning Apple. Dukungan aksesibilitas, IME, dan beberapa monitor masih memerlukan pengujian.

Pemeriksaan versi di tiga berkas lock terhadap basis [RustSec](https://github.com/RustSec/advisory-db) tidak menemukan advisori kerentanan yang cocok setelah pembaruan. Pemberitahuan informasional masih ada, termasuk [Tao pada Linux dan BSD](https://rustsec.org/advisories/RUSTSEC-2026-0717.html), [glib](https://rustsec.org/advisories/RUSTSEC-2024-0429.html), dan [Chrono yang tidak lagi dipelihara](https://rustsec.org/advisories/RUSTSEC-2026-0543.html). Pemeriksaan mencakup pencocokan versi dan belum menggantikan pengujian eksploitasi pada setiap platform.

## Verifikasi

Pada Windows, `cargo fmt --all --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, dan `cargo build --release --locked` berhasil. Sebanyak 45 tes desktop lulus. Tes bridge Rust Android dan iOS pada host Windows masing-masing meluluskan 3 dan 2 tes. Smoke test desktop berhasil pada ukuran 360 × 640 dan 1280 × 800.

Perintah pengembangan tersedia di [README](../README.md). Matriks kemampuan per platform tersedia di [status fitur](PARITY.md).
