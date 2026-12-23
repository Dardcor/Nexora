# Riwayat penghapusan

Catatan ini mencakup perubahan terdahulu. Antarmuka desktop kini menggunakan widget Rust native. Lihat [audit](AUDIT.md) untuk status terkini.

- `assets/favicon.ico`, `assets/logo.png`, `assets/logo_base64.txt`, `assets/icon-{16,32,48,64,128}.png` tidak dirujuk oleh kode, build, CI, packaging, maupun manifest. Ikon yang dipakai tetap tersedia di `assets/icon.ico`, `assets/icon-32.rgba`, `assets/icon-256.png`, dan `assets/icon-512.png`.
- `src/ui/assets/toolbar.js` dipecah menjadi modul toolbar per komponen yang dimuat oleh `src/ui/mod.rs`.
- Menu tab Win32 yang tidak dipanggil dihapus. Menu tab yang tampil berada di toolbar.
- Tombol login Google dihapus dari pemilih profil.
- `src/config.rs` berisi konfigurasi yang tidak dipakai UI atau navigasi. Pengaturan aktif disimpan di SQLite.
- `src/engine/tab.rs` adalah model tab lama dengan estimasi memori tetap. Model tab aktif berada di `src/engine/tabs.rs`; kebijakan penangguhan memakai `src/engine/tab_freezer.rs`.
- Trait `WebEngineBackend` yang tidak memiliki implementasi dihapus. Integrasi memakai Wry.
