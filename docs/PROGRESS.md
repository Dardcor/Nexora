# Progres Nexora terdahulu

Status terkini dan batas platform tersedia di [matriks fitur](PARITY.md) dan [audit](AUDIT.md).

Centang hanya setelah alur UI, penyimpanan, dan pengujian yang relevan terbukti. Pengujian perangkat ditandai terpisah.

## Fase 1

- [ ] Rust mengelola ID, urutan tab, dan jendela
- [ ] Pisahkan modul window, tab, IPC, commands, download, menu
- [ ] Pisahkan modul toolbar JavaScript dan inline saat build
- [ ] Gunakan IPC bertipe dan validasi asal
- [ ] Sajikan halaman internal lewat protokol kustom
- [ ] Gunakan navigasi dan status riwayat native WebView2
- [ ] Perbaiki menu konteks tab
- [ ] Incognito mewarisi pengaturan tanpa menulis ke disk
- [ ] Hapus kode mati setelah memeriksa pemanggil
- [ ] Tambahkan tes model tab dan regresi

## Fase 2

- [ ] Urutkan tab dengan drag
- [ ] Pindahkan tab antarkendela
- [ ] Favicon asli dan cache lokal
- [ ] Spinner dan indikator audio
- [ ] Mute native
- [ ] Menu konteks tab lengkap
- [ ] Buka kembali tab tertutup
- [ ] Pulihkan beberapa jendela, tab pinned, dan grup
- [ ] Memory saver native dengan perlindungan audio, unduhan, dan formulir
- [ ] Tangani kegagalan renderer

## Fase 3

- [ ] Autocomplete inline
- [ ] Ranking frecency
- [ ] Mesin pencari kustom dan keyword
- [ ] Paste-and-go
- [ ] Info situs untuk sertifikat, cookie, dan izin
- [ ] Menu utama dan submenu
- [ ] Shortcut keyboard
- [ ] Menu konteks halaman, tautan, gambar, dan teks
- [ ] New Tab dengan pencarian dan shortcut yang bisa diedit
- [ ] Folder bookmark bertingkat dan drag-and-drop
- [ ] Impor dan ekspor bookmark HTML
- [ ] Riwayat per tanggal, pemuatan bertahap, dan hapus banyak
- [ ] Tema terang, gelap, dan sistem
- [ ] Bahasa Indonesia dan Inggris

## Fase 4

- [ ] Progres dan kecepatan unduhan
- [ ] Jeda, lanjut, batal, dan coba ulang
- [ ] Popup unduhan
- [ ] Folder unduhan dan tanya lokasi
- [ ] Cari halaman dengan jumlah dan highlight
- [ ] Cetak dan simpan PDF
- [ ] Zoom per situs
- [ ] Layar penuh dan picture-in-picture

## Fase 5

- [ ] Filter subresource dan parser daftar filter
- [ ] Simpan daftar lokal dan minta izin sebelum pembaruan
- [ ] Pengecualian situs dan hitungan blokir
- [ ] Izin kamera, mikrofon, lokasi, notifikasi, dan clipboard per profil
- [ ] Kelola izin di Settings
- [ ] Peringatan HTTPS dan sertifikat
- [ ] Dialog HTTP auth dan konfirmasi aplikasi eksternal
- [ ] Hapus cookie dan cache sesuai rentang waktu
- [ ] Audit injeksi JavaScript dan escaping
- [ ] Tinjau anti-fingerprint dan request bawaan WebView2

## Fase 6

- [ ] Threat model
- [ ] Kunci acak dilindungi DPAPI
- [ ] Master password opsional dengan Argon2id
- [ ] Simpan dan perbarui password dari UI
- [ ] Autofill hanya pada origin yang sama
- [ ] Generator password
- [ ] Pengelola dengan verifikasi ulang
- [ ] Impor dan ekspor CSV dengan peringatan
- [ ] Autofill alamat
- [ ] Incognito menolak penyimpanan rahasia baru

## Fase 7

- [ ] Prototipe ekstensi unpacked dan batas API
- [ ] Kelola ekstensi lokal
- [ ] Profil terpisah tanpa restart
- [ ] Guest window dan menu profil lokal
- [ ] DevTools, view source, dan task manager
- [ ] Impor Chrome, Edge, dan Firefox
- [ ] Cadangkan dan pulihkan profil
- [ ] Browser default dan single instance
- [ ] Instal PWA

## Fase 8

- [ ] Tes migrasi, IPC, dan model tab
- [ ] Daftar QA manual
- [ ] Ukur startup dan memori untuk 1, 10, dan 30 tab
- [ ] Uji DPI 100–200%, multimonitor, keyboard, dan screen reader
- [ ] Verifikasi CI dan installer
- [ ] README sesuai fitur yang terbukti
- [ ] Perbandingan dengan Chrome dan batas platform
