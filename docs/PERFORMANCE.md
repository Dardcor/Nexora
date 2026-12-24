# Baseline performa Windows

## Status

Baseline awal Fase 0. Pengukuran ini mencatat perilaku build lokal Nexora v0.1.0 pada satu komputer Windows. Hasilnya menjadi titik pembanding, bukan klaim bahwa Nexora lebih ringan daripada browser lain.

## Perangkat dan build

- Windows 11 Pro, versi 10.0.26300, build 26300
- HP EliteBook 840 G8
- Intel Core i5-1145G7, 8 logical processor
- RAM terpasang 24.256 MiB
- Nexora v0.1.0, `target/release/nexora.exe`, 10.638.848 byte
- Chrome 159.0.8154.113
- Edge 159.0.4402.78
- Tanggal pengukuran: 24 Desember 2026

## Metode

Setiap browser dijalankan dengan profil sementara yang terpisah dan halaman statis dari localhost. Browser Chromium dijalankan tanpa ekstensi. Skenario meminta 1, 10, dan 30 tab. RAM adalah jumlah private working set seluruh proses turunan browser. CPU adalah rata-rata selama 60 detik setelah masa stabilisasi, dinormalisasi terhadap 8 logical processor. Jumlah proses dihitung pada waktu pengukuran.

Waktu mulai dihitung dari peluncuran proses sampai jendela native merespons. Waktu ini direkam sebelum tab tambahan dibuka. Setiap kombinasi browser dan jumlah tab hanya memiliki satu observasi; angka startup bukan median dari pengulangan.

Chrome dan Edge diverifikasi melalui endpoint debugging lokal. Pada Nexora, harness membuka tab dengan shortcut dan mencatat setiap permintaan halaman lokal, tetapi belum memverifikasi jumlah tab tersimpan melalui antarmuka browser. Karena itu, kolom tab Nexora menunjukkan jumlah yang diminta, bukan jumlah yang sudah diverifikasi. Semua angka Nexora pada skenario multi-tab perlu diperlakukan sebagai sementara.

## Hasil

| Browser | Tab diminta | Tab diverifikasi | Jendela siap (ms) | Private working set (MiB) | CPU idle (%) | Proses |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| Nexora | 1 | Tidak | 161,6 | 110,4 | 0,356 | 7 |
| Nexora | 10 | Tidak | 311,4 | 245,2 | 0,279 | 16 |
| Nexora | 30 | Tidak | 107,1 | 550,3 | 0,534 | 36 |
| Chrome | 1 | Ya | 1.269,2 | 164,3 | 3,527 | 11 |
| Chrome | 10 | Ya | 1.034,4 | 257,7 | 3,875 | 22 |
| Chrome | 30 | Ya | 1.016,7 | 456,2 | 2,054 | 42 |
| Edge | 1 | Ya | 1.184,7 | 154,6 | 0,606 | 18 |
| Edge | 10 | Ya | 1.190,0 | 270,3 | 0,809 | 27 |
| Edge | 30 | Ya | 1.250,1 | 493,4 | 1,308 | 47 |

Hasil awal Nexora menunjukkan private working set lebih rendah pada skenario 1 dan 10 tab yang diminta. Pada skenario 30 tab, angkanya 550,3 MiB, sementara Chrome 456,2 MiB dan Edge 493,4 MiB. Kesimpulan per tab belum dapat dibuat sampai jumlah tab Nexora diverifikasi. CPU idle Nexora juga belum memenuhi target awal yang diusulkan di bawah.

## Target usulan untuk fase optimasi

Target ini usulan kerja dan perlu dikonfirmasi setelah jumlah tab terverifikasi:

- Jendela responsif dalam 500 ms pada perangkat uji yang sama.
- Private working set maksimal 500 MiB pada 30 tab yang sudah diverifikasi.
- CPU idle rata-rata maksimal 0,20% selama 60 detik dengan metode yang sama.

## Batas pengukuran

- Pengukuran hanya mewakili satu perangkat dan satu sesi per kombinasi.
- Halaman lokal mengurangi variasi jaringan, tetapi tidak mewakili beban situs modern, video, atau aplikasi web berat.
- Versi runtime WebView2 dan variasi proses renderer dapat memengaruhi penggunaan RAM Nexora.
- Data ini tidak menguji persistensi login Google, deteksi anti-bot, ataupun perilaku CAPTCHA.
- Profil pengukuran bersifat sementara dan tidak menggunakan profil pribadi.

Harness pengukuran tersedia di [`tools/measure-performance.ps1`](../tools/measure-performance.ps1). Jalankan pengukuran ulang sebelum memakai angka ini sebagai klaim rilis.
