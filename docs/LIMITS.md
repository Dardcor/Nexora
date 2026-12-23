# Batasan yang diketahui

- Fitur native WebView2 hanya tersedia di Windows. Dukungan Linux dan macOS perlu diverifikasi pada host masing-masing.
- Mode privat memakai profil WebView2 sementara dan SQLite dalam memori. Perilaku penulisan internal WebView2 perlu diuji pada tiap versi runtime.
- Paket iOS memerlukan penandatanganan dan provisioning Apple untuk instalasi pada perangkat. Verifikasi paket rilis lintas OS dilakukan melalui CI.
- Ekstensi lokal WebView2 dapat dikelola di Windows. Chrome Web Store dan popup ekstensi belum tersedia.
- Login Google melalui WebView mengikuti kebijakan Google. OAuth tertanam dapat ditolak dan verifikasi tambahan dapat muncul.
- Pengelola kata sandi lengkap dan sejumlah kontrol tingkat situs masih tercatat di [TASKS.md](TASKS.md).
