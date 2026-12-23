# Inventaris berkas terdahulu

Inventaris ini mencatat struktur sebelum antarmuka Rust native. Nama dan nomor baris di bawah bersifat historis. Lihat [audit terbaru](AUDIT.md) untuk kondisi saat ini.

Path | Baris | Isi | Kekurangan yang teridentifikasi
--- | ---: | --- | ---
.github/workflows/packages.yml | 231 | CI build dan publikasi paket utama | L13 Hasil perlu diverifikasi pada runner CI
.github/workflows/supplemental-packages.yml | 456 | CI paket tambahan dan verifikasi rilis | L37 Hasil perlu diverifikasi pada runner CI
.gitignore | 24 | Pengecualian hasil build dan file lokal | Tidak ada kekurangan spesifik tercatat
Cargo.lock | 3618 | Versi dan checksum dependensi desktop | Tidak ada kekurangan spesifik tercatat
Cargo.toml | 52 | Manifest dan fitur Rust desktop | Tidak ada kekurangan spesifik tercatat
LICENSE-MIT | 21 | Lisensi MIT proyek | Tidak ada kekurangan spesifik tercatat
README.md | 66 | Petunjuk instalasi, fitur, dan pengembangan | Tidak ada kekurangan spesifik tercatat
android/.gitignore | 11 | Pengecualian hasil build Android | Tidak ada kekurangan spesifik tercatat
android/README.md | 20 | Petunjuk build Android | Tidak ada kekurangan spesifik tercatat
android/app/build.gradle | 62 | Konfigurasi aplikasi Android dan build native | Tidak ada kekurangan spesifik tercatat
android/app/src/main/AndroidManifest.xml | 34 | Izin dan entry point Android | Tidak ada kekurangan spesifik tercatat
android/app/src/main/java/com/dardcor/nexora/BrowserActivity.java | 565 | Antarmuka dan pengelolaan WebView Android | L49 Paritas fitur desktop masih terbatas
android/app/src/main/java/com/dardcor/nexora/DownloadOrigin.java | 28 | Validasi asal unduhan Android | Tidak ada kekurangan spesifik tercatat
android/app/src/main/java/com/dardcor/nexora/Downloads.java | 188 | Penyimpanan dan daftar unduhan Android | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable-nodpi/nexora.png | biner | Ikon aplikasi Android pada manifest | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable/add.xml | 7 | Ikon vektor Android untuk add | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable/back.xml | 7 | Ikon vektor Android untuk back | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable/bookmark.xml | 7 | Ikon vektor Android untuk bookmark | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable/close.xml | 7 | Ikon vektor Android untuk close | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable/field.xml | 5 | Ikon vektor Android untuk field | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable/forward.xml | 7 | Ikon vektor Android untuk forward | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable/menu.xml | 7 | Ikon vektor Android untuk menu | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable/reload.xml | 7 | Ikon vektor Android untuk reload | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable/saved.xml | 7 | Ikon vektor Android untuk saved | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/drawable/search.xml | 7 | Ikon vektor Android untuk search | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/layout/browser.xml | 73 | Tata letak Android browser | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/layout/entry.xml | 12 | Tata letak Android entry | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/values-in/strings.xml | 42 | Teks, tema, atau warna Android | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/values-night/palette.xml | 12 | Teks, tema, atau warna Android | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/values/palette.xml | 12 | Teks, tema, atau warna Android | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/values/strings.xml | 42 | Teks, tema, atau warna Android | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/values/styles.xml | 12 | Teks, tema, atau warna Android | Tidak ada kekurangan spesifik tercatat
android/app/src/main/res/xml/data_extraction_rules.xml | 17 | Aset atau konfigurasi proyek | Tidak ada kekurangan spesifik tercatat
android/build.gradle | 3 | Konfigurasi plugin Gradle | Tidak ada kekurangan spesifik tercatat
android/native/Cargo.lock | 1599 | Versi dependensi Rust Android | Tidak ada kekurangan spesifik tercatat
android/native/Cargo.toml | 20 | Manifest pustaka Rust Android | Tidak ada kekurangan spesifik tercatat
android/native/src/lib.rs | 283 | Jembatan SQLite dan navigasi Android | Tidak ada kekurangan spesifik tercatat
android/settings.gradle | 15 | Daftar modul Gradle | Tidak ada kekurangan spesifik tercatat
android/tests/DownloadOriginTest.java | 21 | Tes validasi asal unduhan | Tidak ada kekurangan spesifik tercatat
assets/favicon.ico | biner | Ikon favicon lama yang tidak dirujuk | Dihapus setelah pemeriksaan referensi
assets/icon-128.png | biner | Ikon lama yang tidak dirujuk | Dihapus setelah pemeriksaan referensi
assets/icon-16.png | biner | Ikon lama yang tidak dirujuk | Dihapus setelah pemeriksaan referensi
assets/icon-256.png | biner | Ikon paket Linux pada CI | Tidak ada kekurangan spesifik tercatat
assets/icon-32.png | biner | Ikon lama yang tidak dirujuk | Dihapus setelah pemeriksaan referensi
assets/icon-32.rgba | biner | Ikon jendela yang dimuat main.rs | Tidak ada kekurangan spesifik tercatat
assets/icon-48.png | biner | Ikon lama yang tidak dirujuk | Dihapus setelah pemeriksaan referensi
assets/icon-512.png | biner | Ikon paket macOS | Tidak ada kekurangan spesifik tercatat
assets/icon-64.png | biner | Ikon lama yang tidak dirujuk | Dihapus setelah pemeriksaan referensi
assets/icon.ico | biner | Ikon executable dan installer Windows | Tidak ada kekurangan spesifik tercatat
assets/logo.png | biner | Logo lama yang tidak dirujuk | Dihapus setelah pemeriksaan referensi
assets/logo_base64.txt | 1 | Logo Base64 lama yang tidak dirujuk | Dihapus setelah pemeriksaan referensi
build.rs | 19 | Integrasi ikon executable Windows | Tidak ada kekurangan spesifik tercatat
docs/DECISIONS.md | 5 | Keputusan desain dan versi dependensi | Tidak ada kekurangan spesifik tercatat
docs/DELETED.md | 6 | Daftar penghapusan beserta alasan | Tidak ada kekurangan spesifik tercatat
docs/LIMITS.md | 6 | Batasan platform dan fitur | Tidak ada kekurangan spesifik tercatat
docs/PROGRESS.md | 105 | Catatan kemajuan fase sebelumnya | Tidak ada kekurangan spesifik tercatat
docs/READ_LOG.md | 122 | Inventaris pembacaan berkas | Tidak ada kekurangan spesifik tercatat
docs/TASKS.md | 250 | Daftar tugas dan bukti penyelesaian | Tidak ada kekurangan spesifik tercatat
ios/.gitattributes | 1 | Aturan atribut berkas iOS | Tidak ada kekurangan spesifik tercatat
ios/.gitignore | 4 | Pengecualian hasil build iOS | Tidak ada kekurangan spesifik tercatat
ios/App/Browser.swift | 318 | WebView dan antarmuka browser iOS | L5 Paritas fitur desktop masih terbatas
ios/App/DownloadShelf.swift | 133 | Antarmuka unduhan iOS | Tidak ada kekurangan spesifik tercatat
ios/App/NexoraApp.swift | 304 | Entry point dan tampilan aplikasi iOS | Tidak ada kekurangan spesifik tercatat
ios/App/NexoraBridge.h | 4 | Deklarasi jembatan Rust iOS | Tidak ada kekurangan spesifik tercatat
ios/README.md | 19 | Petunjuk build dan penandatanganan iOS | Tidak ada kekurangan spesifik tercatat
ios/build-rust.sh | 26 | Build pustaka Rust untuk iOS | Tidak ada kekurangan spesifik tercatat
ios/native/Cargo.lock | 1445 | Versi dependensi Rust iOS | Tidak ada kekurangan spesifik tercatat
ios/native/Cargo.toml | 15 | Manifest pustaka Rust iOS | Tidak ada kekurangan spesifik tercatat
ios/native/src/lib.rs | 200 | Jembatan SQLite dan navigasi iOS | L115 Jembatan hanya mencakup operasi yang diekspor
ios/project.yml | 35 | Konfigurasi proyek Xcode | Tidak ada kekurangan spesifik tercatat
packaging/macos.sh | 77 | Pembuatan paket aplikasi macOS | Tidak ada kekurangan spesifik tercatat
packaging/nexora.desktop | 8 | Entri menu aplikasi Linux | Tidak ada kekurangan spesifik tercatat
packaging/nexora.spec | 31 | Spesifikasi paket RPM | Tidak ada kekurangan spesifik tercatat
packaging/verify-release-assets.py | 23 | Pemeriksaan aset rilis | Tidak ada kekurangan spesifik tercatat
packaging/windows.iss | 74 | Installer Windows | Tidak ada kekurangan spesifik tercatat
src/app.rs | 73 | Inisialisasi aplikasi, database, dan keamanan | Tidak ada kekurangan spesifik tercatat
src/commands.rs | 108 | Jenis perintah browser desktop | Tidak ada kekurangan spesifik tercatat
src/config.rs | 49 | Konfigurasi dasar dan mesin pencari | L29 Konfigurasi belum menjadi sumber pengaturan UI
src/desktop.rs | 398 | Logika desktop, pengaturan, dan data antarmuka | Tidak ada kekurangan spesifik tercatat
src/desktop_ipc.rs | 358 | Validasi dan pemetaan perintah IPC | L160 Cakupan perintah mengikuti halaman yang terdaftar
src/downloads.rs | 53 | Pemilihan dan pembukaan file unduhan | Tidak ada kekurangan spesifik tercatat
src/engine/mod.rs | 16 | Modul mesin browser dan ekspor | Tidak ada kekurangan spesifik tercatat
src/engine/nano_reader.rs | 193 | Ekstraksi dan penyajian mode baca | Tidak ada kekurangan spesifik tercatat
src/engine/tab.rs | 46 | Model tab lama | L43 Perkiraan memori tetap tidak mencerminkan penggunaan nyata
src/engine/tab_freezer.rs | 83 | Kebijakan penangguhan tab lama | L38 Penangguhan hanya mengubah model lama
src/engine/tabs.rs | 229 | Model tab dan urutan yang dipakai desktop | Tidak ada kekurangan spesifik tercatat
src/lib.rs | 9 | Ekspor modul pustaka desktop | Tidak ada kekurangan spesifik tercatat
src/main.rs | 1209 | Siklus hidup jendela dan penanganan aksi desktop | L646 Penghapusan cookie/cache perlu verifikasi rentang waktu; L134 Pemulihan jendela tertutup belum lengkap
src/native_windows.rs | 209 | Integrasi navigasi dan media WebView2 | L115 Izin dan penangguhan native belum terhubung
src/navigation.rs | 170 | Validasi alamat, pencarian, dan HTTPS | Tidak ada kekurangan spesifik tercatat
src/security/fingerprint.rs | 110 | Skrip pintasan dan perlindungan halaman | L4 Penyamaran dapat mengganggu situs
src/security/headers.rs | 61 | Penghapusan parameter pelacak dari URL | Tidak ada kekurangan spesifik tercatat
src/security/mod.rs | 40 | Inisialisasi pengelola keamanan | Tidak ada kekurangan spesifik tercatat
src/security/permissions.rs | 63 | Model keputusan izin per origin | L35 Keputusan belum terhubung ke permintaan WebView
src/security/shield.rs | 169 | Filter URL dan statistik blokir | L107 Filter awal belum mencakup seluruh subresource
src/tab_webview.rs | 200 | Pembuatan WebView tab dan penanganan peristiwa | L66 Kontrol unduhan bergantung pada kemampuan WebView
src/ui/assets/bookmarks.html | 232 | Pengelola bookmark dan impor | L72 Pohon folder dan drag belum lengkap
src/ui/assets/downloads.html | 118 | Daftar unduhan desktop | L59 Belum ada kontrol jeda dan lanjut
src/ui/assets/history.html | 112 | Riwayat dan pencarian kunjungan | L50 Pengelompokan tanggal dan pemuatan bertahap belum tersedia
src/ui/assets/home.html | 246 | Halaman tab baru dan pencarian | Tidak ada kekurangan spesifik tercatat
src/ui/assets/internal.css | 189 | Gaya halaman internal | Tidak ada kekurangan spesifik tercatat
src/ui/assets/settings.html | 172 | Halaman pengaturan lokal | L25 Pilihan pengaturan masih terbatas
src/ui/assets/toolbar-bookmarks.js | 112 | Interaksi dialog bookmark | Tidak ada kekurangan spesifik tercatat
src/ui/assets/toolbar-bridge.js | 354 | Pembaruan toolbar dari Rust | Tidak ada kekurangan spesifik tercatat
src/ui/assets/toolbar-core.js | 189 | State dan elemen dasar toolbar | Tidak ada kekurangan spesifik tercatat
src/ui/assets/toolbar-events.js | 235 | Pemetaan klik dan pintasan toolbar | Tidak ada kekurangan spesifik tercatat
src/ui/assets/toolbar-find.js | 122 | Antarmuka pencarian dalam halaman | Tidak ada kekurangan spesifik tercatat
src/ui/assets/toolbar-omnibox.js | 88 | Saran dan navigasi kolom alamat | Tidak ada kekurangan spesifik tercatat
src/ui/assets/toolbar-security-profile.js | 186 | Menu keamanan dan pengelolaan profil | Tidak ada kekurangan spesifik tercatat
src/ui/assets/toolbar-tabs.js | 317 | Tampilan dan interaksi tab serta grup | L120 Pemisahan dan penggabungan jendela belum tersedia
src/ui/assets/toolbar.css | 1605 | Tata letak responsif toolbar | Tidak ada kekurangan spesifik tercatat
src/ui/assets/toolbar.html | 444 | Markup tab, toolbar, dan menu | Tidak ada kekurangan spesifik tercatat
src/ui/assets/toolbar.js | 1704 | Toolbar lama yang dipisah ke modul | Dihapus setelah pemeriksaan referensi
src/ui/mod.rs | 94 | Penyusunan aset antarmuka internal | Tidak ada kekurangan spesifik tercatat
src/vault/crypto.rs | 127 | Enkripsi terautentikasi untuk vault | L35 Kunci OS dan alur pengelola rahasia belum terhubung
src/vault/db.rs | 1288 | Skema, migrasi, dan penyimpanan SQLite per profil | L108 Migrasi lanjutan mengikuti setiap perubahan skema
src/vault/mod.rs | 8 | Ekspor penyimpanan lokal | Tidak ada kekurangan spesifik tercatat
src/window.rs | 75 | Integrasi jendela dan proses sistem operasi | Tidak ada kekurangan spesifik tercatat
