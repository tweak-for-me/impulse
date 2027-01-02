## Impulse hakkında
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Impulse nasıl çalışır? Bir Wand yaması mıdır?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

Hayır. Impulse ayrı bir uygulamadır. Wand'ı yamalamaz veya değiştirmez ve Wand uygulaması olmadan çalışır.

Impulse trainer üretmez. Başkalarının yaptığı trainerları çalıştırır ve sana hile listesi, kısayollar, overlay ve haritalar sunar. Trainerlar iki bağımsız kaynaktan gelir:

- **Wand trainerları** Wand'ın çevrimiçi kataloğundan gelir. Impulse Wand hesabına giriş yapar, oyununun trainerını indirir ve çalıştırır.
- **CE tabloları**, kendin bulup içe aktardığın `.CT` dosyalarıdır. Impulse bunları bilgisayarında kurulu Cheat Engine üzerinden çalıştırır.

Her iki durumda da trainer çalışan oyuna yüklenir ve bellekteki can ya da dayanıklılık gibi değerleri değiştirir. Bir kaynağı kapatırsan yalnızca onun trainerları kaybolur; diğeri çalışmaya devam eder.

</details>

<details>
<summary>Yasal mı? Bir şeyi yamalıyor veya kırıyor musunuz?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

Yama da yok, kırma da. Impulse hiçbir dosyayı değiştirmez ve kendi hesabın için resmi istemcinin yaptığını yapar. Bağımsızdır ve hiçbir yayıncıyla bağlantısı yoktur. Bu bir hukuki tavsiye değildir.

</details>

<details>
<summary>Impulse'u Linux'ta çalıştırabilir miyim?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

Evet, deneysel olarak Steam ve Proton üzerinden. [Linux rehberi](Linux.md), Steam ile başlatmayı ve çalışan bir oyuna bağlamayı anlatır.

</details>

<details>
<summary>Süre sınırı veya ücretli sürüm var mı?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

Hayır. Impulse'ta süre sınırı ya da ücretli özellik yoktur. Oyunların ve trainer sağlayıcılarının kendi koşulları olabilir.

</details>

<details>
<summary>Wand uygulaması veya hesabı gerekli mi?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

Wand uygulaması gerekmez. Wand hesabı gerekir ama yalnızca Wand trainerları için.

Burada “Wand” üç farklı şeyi ifade edebilir:

| | Gerekli mi? |
|---|---|
| Bilgisayarındaki **Wand uygulaması** | **Hayır.** Impulse, Wand trainerlarını çalıştıran birkaç dosyayı kendisi indirir. Uygulama kuruluysa Impulse onun dosyalarını kullanır ve değiştirmez. Impulse'ta Wand trainerı kullanırken uygulamayı kapalı tut. |
| **Wand hesabı** | **Evet, Wand trainerları için.** Bu trainerlar hesap isteyen Wand sunucularından gelir. |
| Impulse'ta **Ayarlar > Kaynaklar** altındaki **Wand trainerları** | **Evet, Wand trainerları için.** Bu anahtar Wand uygulaması değildir; trainerların geldiği kaynağı açıp kapatır. Kapatırsan hepsi Impulse'tan kaybolur. |

Yalnızca Cheat Engine tabloları kullanıyorsan Wand'dan hiçbir şeye ihtiyacın yoktur. Yalnızca Cheat Engine kurulu olmalıdır.

</details>

<details>
<summary>Çevrimdışı neler çalışır?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** Cheat Engine kuruluysa yerel tablolar çalışır. Bir tablonun kendi betikleri internet gerektirebilir.
- **Wand:** trainerı bir kez çevrimiçi çalıştır. Yalnızca hile listesini açmak trainerı indirmez. Yeni bir sürüm için tekrar indirme gerekebilir.
- **Haritalar:** ihtiyacın olan bölgeleri ve yakınlaştırma düzeylerini önceden aç. [İşaret fotoğraf ve videolarını](Maps.md#download-pin-media) ayrı olarak indir.
- **Yardım:** vikiyi çevrimdışı okumak için **F1** tuşuna bas. Görseller bağlantı gerektirir.

Yola çıkmadan önce internet olmadan test et. Oyunun veya başlatıcının kendisi yine de internet isteyebilir.

</details>

<details>
<summary>Oyunumu yavaşlatır mı?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

Windows'ta boşta yaklaşık 50-60 MB RAM ölçtük. Haritalar, video ve overlay daha fazla kullanabilir. Kare hızın düşerse [o oyun için overlay'i kapat](Overlay.md#turn-off-the-overlay) ve aynı sahneyi karşılaştır.

</details>

<details>
<summary>Antivirüsüm Impulse'u işaretledi. Güvenli mi?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

Trainerlar çalışan bir oyunun belleğini değiştirdiği için uyarı çıkabilir. Bunun yanlış pozitif olduğunu hemen varsayma. Hangi dosyanın işaretlendiğini kontrol et ve bir şey çalıştırmadan önce [indirdiğin dosyayı doğrula](Troubleshooting.md#verify-your-download). Antivirüsünü açık tut.

</details>

## Oyunlar ve trainerlar
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Impulse hangi oyunları destekler?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

Oyununa, mağazana ve sürümüne uyan bir [Wand trainerı](Games-and-trainers.md#pick-a-wand-trainer) veya Cheat Engine tablosu ara. Biz trainer üretmiyoruz ve yeni trainer talebi almıyoruz. [Trainer olmadan da overlay ve haritaları kullanabilirsin](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>Çok oyunculu modda kullanabilir miyim?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Impulse'u yalnızca tek oyunculu modda kullan. Hile olmasa bile bir anti-cheat sistemi overlay'i engelleyebilir veya hesabını yasaklayabilir.

</details>

<details>
<summary>.CT dosyası nedir? Her tablo çalışır mı?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Cheat Engine tablosu, bir oyun için kontroller, değerler ve betikler içeren bir dosyadır. Impulse bunu Cheat Engine ile çalıştırır. Bazı girdiler önce başka bir girdinin açılmasını ister, güvenilir Lua kodu gerektirir veya desteklenmez. [Tablo içe aktar](Cheat-Engine-tables.md)

</details>

<details>
<summary>Wand ile bir .CT dosyasını birlikte çalıştırabilir miyim?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

Evet. Impulse'ta [önce Wand trainerını başlat, sonra tabloyu bağla](Cheat-Engine-tables.md#use-a-table-alongside-wand). Aynı değeri ikisinde birden değiştirmekten kaçın.

</details>

<details>
<summary>Bir hile çalışmayı bıraktı. Kim düzeltebilir?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Aynı trainerı Impulse olmadan Wand'da ya da aynı tabloyu Cheat Engine'de dene. Orada da çalışmıyorsa yapımcısına ulaş. Yalnızca Impulse'ta çalışmıyorsa [log dosyasıyla birlikte bildir](Troubleshooting.md#report-a-bug).

</details>

## Haritalar ve telefonlar
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>Oyunumun etkileşimli haritası var mı?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

Oyun sayfasında harita önizlemesi olup olmadığına bak. Haritalar, Wand ve [eklentiler](Plugins.md) dahil çeşitli sağlayıcılardan gelir. Trainer olması harita, canlı konum veya ışınlanma olacağı anlamına gelmez. Harita yoksa [kendin oluşturabilirsin](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>Wand'daki harita ilerlememi koruyabilir miyim?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

Evet. Haritayı aç ve **⋯ > Wand üzerinden içe aktar** seçeneğini seç. Bu otomatik eşitleme değil, [tek yönlü bir içe aktarmadır](Map-progress.md).

</details>

<details>
<summary>Eski bir haritayı veya işareti düzeltebilir misiniz?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

Orijinal haritayı sağlayıcısı günceller. [Bir işaretin kendi kopyasını taşıyabilir](Maps.md#fix-a-misplaced-pin) veya başka bir oyuncunun düzeltmelerini içe aktarabilirsin. Bir işaret kaynakta doğru ama Impulse'ta yanlış görünüyorsa lütfen [bildir](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>Haritaları Android veya iPhone'da kullanabilir miyim?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

Evet. Mobil tarayıcıda veya Android uygulamasında [uzaktan kontrol panelini](Remote-panel.md) aç ve **Harita** düğmesine dokun. Oyun ve kullandığın trainer yine bilgisayarında çalışır.

</details>

<details>
<summary>Eklentiler nedir? Nereden bulunur?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

Eklentiler yeni içerik kaynakları ekler. [Impulse Maps Extended](Plugins.md), MapGenie haritalarını ekler. Eklenti desteği alfa aşamasındadır.

</details>

## Ayarlar ve destek
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>Bir ayarı nasıl bulurum veya öğreticiyi nasıl tekrar oynatırım?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

Ana pencerede oyunları, ayarları, eylemleri ve viki sorularını bulmak için **Ctrl+K** tuşlarına bas. Tam metinde arama yapmak veya rehberli turu tekrar oynatmak için **F1** tuşuna bas. [Örnek gör](Search-and-help.md)

</details>

<details>
<summary>Impulse verilerimi nerede saklar?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

Windows'ta `%LOCALAPPDATA%\Impulse`, Linux'ta `~/.local/share/impulse/Local/Impulse` klasöründe. Klasörü açmak için **Ayarlar > Depolama > Veri klasörü** yolunu izle ve **Aç** düğmesine tıkla.

Ayarlarını, kısayollarını, tablolarını, harita ilerlemeni ve logları burada tutar. `Impulse.exe` dosyasını silmek bunları silmez. Yedeklemek için Impulse'u kapat ve klasörü kopyala. Başka bir bilgisayarda tekrar giriş yapman gerekir.

Yerel verileri de kaldırmak için Windows'ta **Ayarlar > Depolama > Impulse'u kaldır** seçeneğini kullan.

</details>

<details>
<summary>Overlay'i nasıl kapatırım?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

**Ayarlar > Overlay > Mod** ayarını **Kapalı** yap. Bunu [tek bir oyun için](Overlay.md#turn-off-the-overlay) değiştirmek istersen oyun sayfasında **⋯ > Overlay modu** yolunu izle.

</details>

<details>
<summary>Temayı değiştirebilir miyim?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

Evet. Hazır bir tema seçmek veya kendi temanı kaydetmek için [Ayarlar > Görünüm](Appearance.md) bölümüne git.

</details>

<details>
<summary>Dilimi ekleyebilir misiniz?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

Şu an yeni dil eklemiyoruz. İngilizceyi temel alarak [arayüzü yerel olarak çevirebilirsin](Localization.md).

</details>

<details>
<summary>Projeyi nasıl destekleyebilirim?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[Depoya yıldız ver veya bağış yap](https://github.com/tweak-for-me/impulse#support), [Discord](https://discord.gg/kVZX6EBWwx)'da birine yardım et ya da tekrarlayabileceğimiz bir [hata bildirimi](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml) gönder.

</details>
