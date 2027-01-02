## Tentang Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Bagaimana cara kerja Impulse? Apakah ini patch untuk Wand?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

Bukan. Impulse adalah aplikasi terpisah. Aplikasi ini tidak mem-patch atau mengubah Wand, dan bisa berjalan tanpa aplikasi Wand.

Impulse tidak membuat trainer sendiri. Impulse menjalankan trainer buatan pihak lain serta menyediakan daftar mod, hotkey, overlay, dan peta. Trainer berasal dari dua sumber terpisah:

- **Trainer Wand** berasal dari katalog online Wand. Impulse masuk ke akun Wand Anda, mengunduh trainer untuk game Anda, lalu menjalankannya.
- **Tabel CE** adalah file `.CT` yang Anda cari dan impor sendiri. Impulse menjalankannya lewat Cheat Engine yang terinstal di PC Anda.

Keduanya memuat trainer ke dalam game yang sedang berjalan dan mengubah nilai seperti kesehatan atau stamina di memorinya. Jika Anda mematikan satu sumber, hanya trainer dari sumber itu yang hilang. Sumber lainnya tetap berjalan.

</details>

<details>
<summary>Apakah ini legal? Apakah ada yang di-patch atau di-crack?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

Tidak ada patch dan tidak ada crack. Impulse tidak mengubah file apa pun dan hanya melakukan apa yang dilakukan klien resmi untuk akun Anda sendiri. Proyek ini independen dan tidak berafiliasi dengan penerbit mana pun. Ini bukan nasihat hukum.

</details>

<details>
<summary>Bisakah Impulse dijalankan di Linux?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

Bisa, secara eksperimental melalui Steam dan Proton. [Panduan Linux](Linux.md) membahas cara menjalankan lewat Steam dan menghubungkannya ke game yang sudah berjalan.

</details>

<details>
<summary>Apakah ada batas waktu atau fitur berbayar?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

Tidak. Impulse tidak punya batas waktu maupun fitur berbayar. Game dan penyedia trainer punya ketentuannya masing-masing.

</details>

<details>
<summary>Apakah saya perlu aplikasi atau akun Wand?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

Anda tidak memerlukan aplikasi Wand. Akun Wand tetap diperlukan, tetapi hanya untuk trainer Wand.

“Wand” di sini bisa berarti tiga hal berbeda:

| | Perlu? |
|---|---|
| **Aplikasi Wand** di PC Anda | **Tidak.** Impulse mengunduh sendiri beberapa file yang dipakai untuk menjalankan trainer Wand. Jika aplikasi Wand terinstal, Impulse memakai file tersebut tanpa mengubahnya. Tutup aplikasi Wand selama memakai trainer Wand di Impulse. |
| **Akun Wand** | **Ya, untuk trainer Wand.** Trainer diambil dari server Wand yang memerlukan akun. |
| **Trainer Wand** di Impulse, dalam **Pengaturan > Sumber** | **Ya, untuk trainer Wand.** Sakelar ini bukan aplikasi Wand, melainkan sumber trainernya. Jika dimatikan, semua trainer Wand akan hilang dari Impulse. |

Jika Anda hanya memakai tabel Cheat Engine, Anda tidak perlu apa pun dari Wand. Anda cukup menginstal Cheat Engine.

</details>

<details>
<summary>Apa saja yang berfungsi offline?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** tabel lokal bekerja selama Cheat Engine terinstal. Skrip di dalam tabel mungkin tetap butuh internet.
- **Wand:** jalankan trainer sekali saat online. Sekadar membuka daftar mod belum mengunduh trainernya. Versi baru mungkin perlu diunduh lagi.
- **Peta:** buka dulu area dan tingkat zoom yang Anda perlukan. [Unduh foto dan video pin](Maps.md#download-pin-media) secara terpisah.
- **Bantuan:** tekan **F1** untuk membaca wiki secara offline. Gambar tetap butuh koneksi.

Coba dulu tanpa koneksi sebelum bepergian. Game atau peluncurnya mungkin masih memerlukan internet.

</details>

<details>
<summary>Apakah ini akan memperlambat game saya?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

Menurut pengukuran kami di Windows, Impulse memakai sekitar 50-60 MB RAM saat diam. Peta, video, dan overlay bisa memakai lebih banyak. Jika FPS turun, [nonaktifkan overlay untuk game tersebut](Overlay.md#turn-off-the-overlay) lalu bandingkan di adegan yang sama.

</details>

<details>
<summary>Antivirus saya menandai Impulse. Apakah aman?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

Trainer mengubah memori game yang sedang berjalan, sehingga bisa memicu peringatan. Jangan langsung menganggapnya salah deteksi. Cek file mana yang ditandai dan [verifikasi unduhan Anda](Troubleshooting.md#verify-your-download) sebelum menjalankan apa pun. Biarkan antivirus tetap aktif.

</details>

## Game dan trainer
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Game apa saja yang didukung Impulse?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

Cari [trainer Wand](Games-and-trainers.md#pick-a-wand-trainer) atau tabel Cheat Engine yang cocok dengan game, toko, dan versi Anda. Kami tidak membuat trainer atau menerima permintaan trainer baru. Anda tetap bisa [memakai overlay dan peta tanpa trainer](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>Bisakah dipakai untuk multiplayer?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Gunakan Impulse untuk single-player saja. Bahkan tanpa mod, sistem anti-cheat bisa memblokir overlay atau memblokir akun Anda.

</details>

<details>
<summary>Apa itu file .CT? Apakah semua tabel bisa dipakai?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Tabel Cheat Engine adalah file berisi kontrol, nilai, dan skrip untuk sebuah game. Impulse memakai Cheat Engine untuk menjalankannya. Sebagian entri perlu entri lain diaktifkan lebih dulu, butuh kode Lua tepercaya, atau memang tidak didukung. [Impor tabel](Cheat-Engine-tables.md)

</details>

<details>
<summary>Bisakah saya menjalankan Wand dan file .CT bersamaan?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

Bisa. Di Impulse, [jalankan trainer Wand dulu, lalu hubungkan tabelnya](Cheat-Engine-tables.md#use-a-table-alongside-wand). Hindari mengubah nilai yang sama dari keduanya.

</details>

<details>
<summary>Sebuah mod berhenti bekerja. Siapa yang bisa memperbaikinya?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Coba trainer yang sama di Wand atau tabel yang sama di Cheat Engine tanpa Impulse. Jika di sana juga gagal, hubungi pembuatnya. Jika hanya gagal di Impulse, [laporkan beserta lognya](Troubleshooting.md#report-a-bug).

</details>

## Peta dan ponsel
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>Apakah game saya punya peta interaktif?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

Cari pratinjau peta di halaman game. Peta berasal dari berbagai penyedia, termasuk Wand dan [plugin](Plugins.md). Ada trainer belum tentu berarti ada peta, posisi langsung, atau teleport. Jika belum ada peta, Anda bisa [membuat peta sendiri](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>Bisakah saya memindahkan progres peta dari Wand?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

Bisa. Buka peta lalu pilih **⋯ > Impor dari Wand**. Ini adalah [impor satu arah](Map-progress.md), bukan sinkronisasi otomatis.

</details>

<details>
<summary>Bisakah Anda memperbaiki peta atau pin yang usang?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

Penyedia aslinya yang merawat data tersebut. Anda bisa [memindahkan salinan pin Anda sendiri](Maps.md#fix-a-misplaced-pin) atau mengimpor perbaikan dari pemain lain. Jika penanda benar di sumbernya tetapi keliru di Impulse, silakan [laporkan](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>Bisakah peta dipakai di Android atau iPhone?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

Bisa. Buka [panel remote](Remote-panel.md) lewat browser ponsel atau aplikasi Android, lalu ketuk **Peta**. Game dan trainer yang Anda pakai tetap berjalan di PC.

</details>

<details>
<summary>Apa itu plugin? Di mana saya bisa mendapatkannya?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

Plugin menambahkan sumber konten baru. [Impulse Maps Extended](Plugins.md) menambahkan peta dari MapGenie. Dukungan plugin masih dalam tahap alfa.

</details>

## Pengaturan dan dukungan
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>Bagaimana cara mencari pengaturan atau memutar ulang tutorial?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

Tekan **Ctrl+K** di jendela utama untuk mencari game, pengaturan, tindakan, dan pertanyaan wiki. Tekan **F1** untuk mencari seluruh teks atau mengulang tur panduan. [Lihat contohnya](Search-and-help.md)

</details>

<details>
<summary>Di mana Impulse menyimpan data saya?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

Di `%LOCALAPPDATA%\Impulse` pada Windows dan `~/.local/share/impulse/Local/Impulse` pada Linux. Untuk membuka foldernya, buka **Pengaturan > Sumber daya > Folder data**, lalu klik **Buka**.

Folder ini berisi pengaturan, hotkey, tabel, progres peta, dan log Anda. Menghapus `Impulse.exe` tidak akan menghapusnya. Untuk mencadangkan, tutup Impulse lalu salin folder tersebut. Di PC lain, Anda perlu masuk kembali.

Untuk ikut menghapus data lokal, gunakan **Pengaturan > Sumber daya > Hapus instalan Impulse** di Windows.

</details>

<details>
<summary>Bagaimana cara menonaktifkan overlay?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

Atur **Pengaturan > Overlay > Mode** ke **Nonaktif**. Untuk mengubahnya bagi [satu game saja](Overlay.md#turn-off-the-overlay), gunakan **⋯ > Mode overlay** di halaman game tersebut.

</details>

<details>
<summary>Bisakah saya mengganti tema?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

Bisa. Buka [Pengaturan > Tampilan](Appearance.md) untuk memilih preset atau menyimpan tema sendiri.

</details>

<details>
<summary>Bisakah Anda menambahkan bahasa saya?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

Saat ini kami belum menambahkan bahasa baru. Anda bisa [menerjemahkan antarmuka secara lokal](Localization.md) menggunakan bahasa Inggris sebagai titik awal.

</details>

<details>
<summary>Bagaimana cara mendukung proyek ini?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[Beri bintang pada repositori atau berdonasi](https://github.com/tweak-for-me/impulse#support), bantu pengguna lain di [Discord](https://discord.gg/kVZX6EBWwx), atau kirim [laporan bug](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml) yang bisa kami reproduksi.

</details>
