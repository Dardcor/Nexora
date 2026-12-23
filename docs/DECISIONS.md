# Keputusan desain

- Windows menjadi target fitur native utama. Fitur yang memerlukan WebView2 disembunyikan pada platform yang belum mendukungnya.
- Penyimpanan profil tetap lokal. Migrasi SQLite harus transaksional dan mempertahankan data.
- WebView2 memakai versi 0.33 yang sudah terkunci oleh Wry 0.47.2. Dependensi langsung pada Windows membuka akses ke event riwayat dan kontrol native tanpa upgrade Wry.
- Antarmuka desktop menggunakan egui dan OpenGL agar toolbar serta halaman internal ditulis dalam Rust. Wry tetap merender situs web.
- Injeksi JavaScript lama dihapus untuk menjaga kode aplikasi desktop tetap Rust. Perlindungan spoofing audio dan baterai belum memiliki pengganti native yang setara.
- Saran pencarian daring memerlukan persetujuan di Settings dan dinonaktifkan di mode privat.
- `rusqlite` memakai seri 0.41 untuk memperoleh SQLite bawaan yang memperbaiki [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459.html). Perubahan versi pustaka tidak mengubah skema aplikasi.
