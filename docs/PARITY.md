# Status fitur Nexora

Matriks ini mencatat cakupan implementasi. **Sebagian** berarti alur tersedia dengan batasan yang dijelaskan di bawah. **Belum** berarti fitur belum tersedia. Status implementasi tidak menjamin pengujian perangkat telah lulus.

| Fitur | Windows | Linux | macOS | Android | iOS |
| --- | --- | --- | --- | --- | --- |
| Navigasi dan tab | Sebagian | Sebagian | Sebagian | Sebagian | Sebagian |
| Riwayat dan bookmark lokal | Sebagian | Sebagian | Sebagian | Sebagian | Sebagian |
| Profil dan pemulihan sesi | Sebagian | Sebagian | Sebagian | Sebagian | Sebagian |
| Tema dan tata letak | Sebagian | Sebagian | Sebagian | Sebagian | Sebagian |
| Unduhan | Sebagian | Sebagian | Sebagian | Sebagian | Sebagian |
| Izin per situs | Sebagian | Belum | Belum | Belum | Belum |
| Pemblokiran subresource | Sebagian | Belum | Belum | Belum | Belum |
| Password terenkripsi | Sebagian | Belum | Belum | Belum | Belum |
| Suspend tab native | Sebagian | Belum | Belum | Belum | Belum |
| Pencarian dalam halaman | Sebagian | Belum | Belum | Belum | Belum |
| Ekstensi Chrome | Belum | Belum | Belum | Belum | Belum |
| Pengelolaan ekstensi lokal WebView2 | Sebagian | Belum | Belum | Belum | Belum |
| Paket instalasi | Sebagian | Sebagian | Sebagian | Sebagian | Sebagian |

## Batas implementasi

- Desktop mendukung pengurutan, pin, duplikasi, pencarian tab, dan pintasan. Pemindahan antarjendela, grup lengkap, serta pemulihan setelah crash belum tersedia.
- Windows menggunakan navigasi native WebView2. Navigasi melalui halaman internal dan pada platform lain dapat memuat ulang halaman dan kehilangan state situs.
- Bookmark dapat disimpan, dicari, dan diimpor atau diekspor dalam format JSON Nexora. Folder bertingkat, impor langsung dari browser lain, dan format HTML belum lengkap.
- Unduhan dicatat di profil lokal. Jeda, lanjut, coba ulang, dan pemeriksaan reputasi berkas belum tersedia.
- Windows menyediakan izin per origin dan filter subresource bawaan yang terbatas. Daftar filter lengkap serta pembaruan daftar belum tersedia. Filter mengizinkan sumber dari host halaman yang sama.
- Penangguhan tab memakai waktu tetap dan melewati tab aktif, pinned, bersuara, atau sedang mengunduh. Pilihan tingkat penangguhan dan pengecualian situs seperti pada [Chrome Memory Saver](https://support.google.com/chrome/answer/12929150) belum tersedia.
- Perlindungan spoofing audio dan baterai dari injeksi JavaScript lama belum memiliki pengganti native yang setara.
- Password Windows dapat dikelola secara manual dengan kunci DPAPI. Autofill formulir dan penyimpanan kunci di Keychain atau Secret Service belum tersedia.
- Pencarian halaman Windows mengandalkan pintasan engine WebView2. Antarmuka dan hitungan hasil khusus Nexora belum tersedia.
- Android dan iOS memiliki antarmuka platform dan bridge Rust untuk fungsi dasar. Kesetaraan menu, privasi, dan aksesibilitas dengan desktop masih perlu dikerjakan.

Chrome juga menyediakan pengaturan akses situs per ekstensi dan pemeriksaan Safe Browsing. Lihat [pengelolaan ekstensi Chrome](https://support.google.com/chrome/answer/2664769) dan [tingkat perlindungan Chrome](https://support.google.com/chrome/answer/9890866) untuk pembanding kemampuan tersebut.

## Batas engine dan distribusi

WebView2, WebKitGTK, WKWebView, dan Android WebView memiliki kemampuan yang berbeda. DRM, codec, dan WebAuthn mengikuti dukungan engine serta OS. Windows dapat memasang, menonaktifkan, dan menghapus ekstensi dari folder lokal melalui WebView2. Chrome Web Store dan popup ekstensi belum tersedia. Layanan Chrome seperti Sync dan Safe Browsing tidak disediakan oleh Nexora.

Cookie situs normal tersimpan di profil engine. Pengujian Windows memverifikasi dua cookie sintetis setelah aplikasi dibuka kembali. Login Google nyata belum diuji. Google dapat menolak OAuth pada WebView tertanam sesuai kebijakannya. Popup yang dibuka situs saat ini menjadi tab terpisah dan belum mempertahankan hubungan `window.opener`.

Windows menyediakan pilihan SmartScreen daring di Settings. Pilihan ini mati secara bawaan untuk menjaga kontrol jaringan lokal. Kebijakan Windows dapat membatasi fitur tersebut.

Paket iOS untuk perangkat memerlukan signing dan provisioning Apple. Paket macOS tanpa kredensial notarization menggunakan ad hoc signing. Paket Android rilis membutuhkan kunci signing yang konsisten.

## Verifikasi

Pada Windows, pemeriksaan mencakup `cargo fmt --all --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, dan `cargo build --release --locked`. Hasil pengujian terakhir tercatat dalam laporan audit. Tes bridge Rust Android dan iOS pada host Windows sebelumnya menghasilkan 3 dan 2 lulus.

Smoke test Windows membuat jendela dan framebuffer pada ukuran 360 × 640 dan 1280 × 800. Tampilan hasil tangkapan diperiksa secara visual. Tab baru, menu riwayat, navigasi alamat, serta pintasan kembali dan maju diuji langsung. Pengujian interaksi penuh, pembaca layar, IME, dan multimonitor masih BELUM DIUJI.

Build native Linux, macOS, Android, dan iOS serta instalasi paket pada perangkat masing-masing masih BELUM DIUJI dalam pekerjaan ini.
