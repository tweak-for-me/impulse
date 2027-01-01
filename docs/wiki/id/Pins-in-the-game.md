## Lihat pin pertama Anda
<!-- en: see-your-first-pin 49e06376 outdated -->

1. Jalankan game dari Impulse dengan trainer yang menampilkan posisi Anda. Muat save game Anda. [Tidak punya trainer atau peta?](Pins-in-the-game.md#which-way-fits-my-game)
2. Tekan **Ctrl+Shift+O** untuk membuka overlay. Buka **Peta**, klik **Pin di dunia** di sebelah tab peta, lalu pilih **Aktifkan**.
3. Kembali ke game dan putar kamera selama beberapa detik.
4. Buka peta lagi, lalu pilih **⋯ > Pin di sini**. Kembali ke game, melangkah sedikit, lalu menoleh ke belakang.

![Pin peta di atas lembah dalam Death Stranding 2](images/world-pins.webp)

Di panel yang sama, lihat pratinjau tampilan, jarak, dan jumlah pin, atau klik **Lihat di game** untuk mencoba perubahannya langsung.

## Cara kerjanya
<!-- en: how-it-works 2e137f46 outdated -->

**Apa yang menahan pin di tempatnya?** Impulse mencocokkan titik di peta dengan lokasi di dalam game, misalnya pintu masuk jembatan. Impulse juga perlu tahu posisi kamera game dan arah pandangnya. Saat Anda berputar, Impulse menampilkan pin tepat di posisi pintu masuk jembatan pada layar Anda.

**Mengapa harus memutar kamera?** Game bisa menyimpan beberapa salinan dari tampilan yang sama. Memutar kamera selama beberapa detik membantu Impulse menemukan salinan yang paling cepat diperbarui. Anda bisa saja diam, tetapi tampilan yang diam tidak memberi petunjuk, dan menu game mungkin memakai kamera lain. Impulse mengingat cara menemukannya kecuali ada yang berubah, misalnya setelah pembaruan game.

**Mengapa mulai dengan trainer?** Peta katalog dan kamera game bisa memakai satuan berbeda atau berbeda arah utara. Impulse membandingkan posisi dari trainer dengan posisi kamera untuk mencocokkan keduanya. Kecocokan ini disimpan agar lain kali Impulse bisa melacak Anda tanpa trainer. Pada sudut pandang orang ketiga, memutar kamera mengelilingi karakter membantu Impulse menghitung posisi karakter di depannya.

**Mengapa menandai dua tempat?** Pada peta tanpa pelacakan, titik pertama memberi tahu Impulse letak satu posisi game di peta. Titik kedua memberi tahu arah hadap peta dan seberapa jauh satu langkah Anda di atasnya. Pilih dua penanda yang berjauhan, seperti kedua ujung jembatan panjang. Dengan begitu, sedikit kesalahan di salah satu ujung tidak terlalu berpengaruh.

![Penanda pemain di sebelah kontrol peta](images/world-place.webp)

**Mengapa sebagian pin tidak punya ketinggian?** Satu titik di peta bisa berarti jembatan atau jalan tepat di bawahnya. Jika peta tidak menyertakan data ketinggian, Impulse menyembunyikan pin tersebut kecuali Anda mengaktifkan **Pin tanpa ketinggian** dan Impulse mengetahui ketinggian Anda. Dengan begitu, pin ikut naik turun bersama Anda meski jembatannya jauh di atas.

**Mengapa memakai mode Dalam game?** Hanya [overlay Dalam game](Overlay.md#which-mode-should-i-use) yang menampilkan pin 3D langsung di dalam tampilan game. Mode ini juga bisa membaca kedalaman (depth) game untuk mengetahui jarak permukaan. Dari situlah Impulse tahu kapan pin harus memudar di balik tembok dan di mana menaruh pin pada batu yang Anda bidik.

**Apakah ini mengubah game?** Menampilkan pin hanya menambahkan gambar di layar. Dunia game dan save Anda tidak berubah. Gunakan Impulse hanya untuk single-player, meski tanpa trainer.

## Cara mana yang cocok untuk game saya?
<!-- en: which-way-fits-my-game 3c23116b -->

| Yang Anda miliki | Yang perlu dilakukan |
| --- | --- |
| Peta katalog dengan pelacakan trainer | Pilih **Jalankan + hubungkan** pada kali pertama. Mainkan sampai pin muncul di game. |
| Peta yang sama untuk sesi berikutnya | Untuk bermain tanpa trainer, pilih **⋯ > Jalankan tanpa mod** di halaman game. |
| Peta tanpa pelacakan | Pilih **Tampilkan saya di peta ini**, lalu tandai posisi berdiri Anda di dua penanda yang berjauhan. |
| Tidak ada peta | Pilih **Tambah peta sendiri** di halaman game untuk mulai dari grid kosong. |
| Tidak ada trainer | Klik **Main** di halaman game. Pakai peta sendiri atau peta yang bisa Anda tandai dengan dua penanda. |

## Gunakan pin tanpa membuka peta
<!-- en: use-a-pin-without-opening-the-map 584e8eb0 -->

Bidik pin untuk memilih tindakan. Tombolnya muncul di pin dan tercantum di **Pengaturan > Hotkey**, bersama **Pin di arah pandangan**.

![Roda tindakan di atas pin di dalam game](images/world-wheel.webp)

## Saat ada yang kurang pas
<!-- en: when-something-is-off 5615acac -->

<details>
<summary>Mengapa pin tidak muncul setelah saya aktifkan?</summary>
<!-- en: why-are-there-no-pins-after-i-turn-them-on 44fec69a outdated -->

Impulse mungkin menemukan kamera menu, bukan kamera Anda. Pembaruan game juga bisa mengubah cara Impulse menemukan kamera. Muat save game Anda, tutup semua menu game, lalu klik **Cari lagi** di **Pin di dunia**. Lihat sekeliling di dalam game.

</details>

<details>
<summary>Mengapa posisi pin makin meleset saat saya berjalan?</summary>
<!-- en: why-do-pins-get-farther-from-their-places-as-i-walk ebfb3992 outdated -->

Jika salah satu penanda kurang tepat, peta bisa terlihat pas di dekat penanda satunya, tetapi agak miring atau melar. Buka **⋯ > Perbaiki posisi saya** di peta dan periksa kembali kedua titik terhadap penandanya.

Jika peta diatur menggunakan trainer, jalankan trainer lalu pilih **Cari lagi** di **Pin di dunia**. Ini membuat Impulse memeriksa ulang kecocokan antara peta dan kamera.

</details>

<details>
<summary>Mengapa pin saya jatuh di bawah air atau di balik kaca?</summary>
<!-- en: why-did-my-pin-land-under-water-or-behind-glass 8e34ec8d -->

Game bisa menampilkan air atau kaca, tetapi melaporkan kedalaman permukaan di belakangnya. Bidik benda padat, seperti batu di tepi pantai.

</details>
