## Shared

off = Kapalı
on = Açık
decrease = Azalt
increase = Artır
reveal = Şifreyi göster
previous = Önceki
next = Sonraki
close = Kapat
clear-filter = Filtreyi temizle
cancel = İptal
done = Bitti
stop-first = Önce trainerı durdur.
# today = Today
# yesterday = Yesterday
# The same inside a sentence: read today, 14:02.
# lately-today = today, { $time }
# lately-yesterday = yesterday
# spent-hours = { $hours } h { $minutes } min
# spent-minutes = { $minutes } min
day ={ $day } { $month ->
    [1] Oca
    [2] Şub
    [3] Mar
    [4] Nis
    [5] May
    [6] Haz
    [7] Tem
    [8] Ağu
    [9] Eyl
    [10] Eki
    [11] Kas
   *[12] Ara
} { $year }
# A number's marks: between thousands, before decimals.
number-group = .
number-decimal = ,

## Tray: Windows menu words

tray-open = Impulse'u aç
tray-stop = Tüm trainerları durdur
tray-overlay = Overlay
tray-quit = Çık

## Failures: a kind's words fit after "It could not be loaded:"

failure-offline = bağlantı yok
failure-server = sunucu dosyayı göndermedi: daha sonra tekrar dene
failure-no-browser = Microsoft Edge WebView2 Runtime kurulu değil
failure-signed-out = giriş yapılmadı
failure-full = yer kalmadı
failure-not-found = bulunamadı
failure-unsupported = henüz desteklenmiyor
failure-setup-needed = bir ayar eksik: Ayarlar → Kaynaklar bölümüne bak
failure-game-not-found = oyun bulunamadı
failure-launch-failed = başlatıcı oyunu başlatamadı, ayrıntılar logda
failure-not-started = oyun zamanında başlamadı: başlatıcısını kontrol edip tekrar deneyin
failure-not-running = oyun zamanında başlatılmadı: oyunu kendiniz başlatıp tekrar deneyin
failure-external-launch = bu trainer yalnızca kendin başlattığın oyunla çalışır: oyunu başlat, sonra Bağla'ya bas
failure-game-exited = oyun, trainer bağlanmadan kapandı
failure-refused = reddedildi
failure-elevated = oyun yönetici olarak çalışıyor: Impulse'u yönetici olarak yeniden başlat
failure-protected = oyunun koruması trainer'lara izin vermiyor
failure-needs-64 = trainer oyunun 64 bit sürümünü istiyor: o sürümü başlatın
failure-needs-32 = trainer oyunun 32 bit sürümünü istiyor: o sürümü başlatın
failure-load-failed = trainer oyuna yüklenemedi, ayrıntılar logda
failure-trainer-failed = trainer oyunda başlamadı, ayrıntılar logda
failure-restart = oyun zaten çalışıyor: kapat, sonra buradan başlat
failure-internal = bir şeyler ters gitti, ayrıntılar logda
failure-place = { $why }: Ayarlar → Kaynaklar bölümüne bak

## Page

catalog-failed-tag = [ Katalog yok ]
catalog-failed = Oyun kataloğu açılamadı
catalog-failed-body = İndirilemedi: { $why }. Impulse bir sonraki açılışta tekrar dener.
trouble-network-blocked-title = Impulse'un internet erişimi engellendi
trouble-network-blocked = Bir güvenlik duvarı ya da antivirüs bağlantıyı engelliyor (Windows hatası 10013). Orada Impulse.exe için izin ver, sonra Impulse'u yeniden başlat.
library-filter = filtrele
picker-filter = oyun adı
picker-find-filter = oyun, ayar veya eylem
page-search-everything = her şeyde ara
page-search-key = Ctrl K
page-add-game = Oyun ekle
page-get-on = { $store } üzerinden al
page-add-manually = Oyunu elle ekle...
# home-desktop = Desktop
# home-open = Open { $name }
# home-hold = Hold
# home-key-open = Enter
# home-key-back = Esc
# home-key-x = Ctrl Enter
# home-key-y = Shift Enter
page-admin = Yönetici olarak çalışıyor: yönetici olarak çalışan oyunlara da bağlanır
page-overlay = Overlay
page-process = İşlem
page-overlay-mode = Overlay modu
page-hotkeys = Kısayollar
page-inherited = { $value } · Varsayılan
page-star = Favorilere ekle
page-unstar = Favorilerden kaldır
page-hide = Listeden gizle
page-unhide = Listede göster
page-hidden = { $name } listeden gizlendi
page-folder = Oyunun klasörünü aç
page-launcher = { $launcher } üzerinden aç
page-source = Oyun seçenekleri
page-menu-game = Oyun
page-game-source = Oyun kaynağı
page-engines = Motorlar
page-tab-none = Yok
page-tab-mods = { $count } hile
page-tables = Tablolar
page-tables-yours = Tabloların
# page-tables-named = { $count ->
#     [one] { $count } of your tables has its name. A table may not fit every game version.
#    *[other] { $count } of your tables have its name. A table may not fit every game version.
# }
# page-tables-with-name = With its name
# page-table-use = Use
# page-tables-choose = Choose from your tables…
# page-tables-all-yours = All your tables
# page-table-used = { $name } is this game's table now
# choose-title = Choose a table for { $game }
# choose-filter = filter by name, file or game
# choose-several = Ctrl or Shift picks several
# choose-add = { $count ->
#     [one] Add { $count } table
#    *[other] Add { $count } tables
# }
# choose-first = { $name } is used now, the other waits in the game's list
# choose-none = { $count ->
#     [one] Your table does not match { $query }
#    *[other] None of your { $count } tables matches { $query }
# }
# choose-none-hint = Names, files and games were searched, not what is inside a table
# choose-plugin = From a plugin
page-table-import = Tablo içe aktar…
page-table-all = Tüm tablolar
page-table-settings = Ayarlar
page-table-remove = Bu oyundan kaldır
page-table-none = Henüz tablo yok
page-table-yours = Kendi dosyan
page-table-removed = { $name } bu oyundan kaldırıldı
page-undo = Geri al
page-table-mods = { $count } hile
page-table-wait = { $count } bekliyor
page-as-settings = Ayarlardaki gibi
page-custom = Özel
page-live = Aktif
page-active = { $active }/{ $total } açık
page-idle = Boşta
page-log = Log
page-hotkeys-on = Kısayol açık
page-hotkeys-off = Kısayol kapalı
disclaimer-title = Başlamadan önce
disclaimer-lead = Impulse, { $sources } hesabın için resmi olmayan bir uygulamadır; { $sources } tarafından yapılmamış ve onaylanmamıştır.
disclaimer-does = Impulse ne yapar
disclaimer-does-sign-in = Hesabına giriş yapar.
disclaimer-does-ask = Oyunlarını, trainerları ve haritaları { $sources } üzerinden alır.
disclaimer-does-download = Wand'ın eksik bileşenlerini yalnızca İndir'e bastığında indirir.
disclaimer-does-local = Oturumunu ve ayarlarını bu bilgisayarda saklar.
disclaimer-not = Impulse ne yapmaz
disclaimer-not-password = Şifreni kaydetmez ve { $sources } dışında hiçbir yere göndermez.
disclaimer-not-change = Hesabını veya { $sources } uygulamanı değiştirmez.
disclaimer-not-analytics = Analiz verisi toplamaz ve geliştiricilerine seninle ilgili hiçbir bilgi göndermez.
disclaimer-ban-risk = Trainerlar ve tablolar çevrimiçi oyunlarda yasaklanmana yol açabilir. Tablolar tek oyunculu oyunlar içindir. Sorumluluk sana aittir.
disclaimer-everyone = Herkes
disclaimer-account = { $sources } hesabın
disclaimer-turn-off = Kapat
disclaimer-understand = Anladım
first-step-engines = Motorlar
first-step-agree = Onayla
first-step-setup = Kurulum
engines-title = Impulse ne çalıştırsın?
engines-body = Birini veya ikisini birden seç. Bunu daha sonra Ayarlar → Kaynaklar'dan değiştirebilirsin; kapalı bıraktığın motorların hiçbir şeyi indirilmez ve gösterilmez.
engines-needs = Gerekenler
first-overlay = Hileler, haritalar ve bildirimler Alt+Tab yapmadan doğrudan oyunun içinde. Daha sonra Ayarlar → Overlay bölümünden açıp kapatabilirsin.
first-overlay-needs = Impulse'un indirip oyunlarına yüklediği küçük bir DLL. Antivirüs uyarı verebilir.
engines-both = İkisi de: oyunlarda aralarında geçiş yapılır
first-setup-title = Kurulum
first-continue = Devam et
first-back = Geri
first-finish = Bitir
first-finish-without = Onsuz bitir
first-folder-pick = Klasörünü seç...
first-folder-change = Başka klasör seç...
first-sign-in = { $sources } hesabına giriş yap
first-signed-in = { $name } olarak giriş yapıldı
disclaimer-accept = Kabul ediyorum
disclaimer-exit = Çık
signed-out-title = Giriş yapılamadı
signed-out-body = Impulse { $sources } hesabına giriş yapamadı. Uygulamanın bu bilgisayarda kurulu olduğunu, oturumunun açık olduğunu ve internete bağlı olduğunu kontrol edip tekrar dene. Giriş yapmadan trainerlar yüklenmez.
signed-out-no-browser = Impulse, { $sources } ile Microsoft Edge WebView2 Runtime üzerinden iletişim kurar; ancak bu bileşen bu bilgisayarda kurulu değil. Kurup tekrar dene. Çalışana kadar trainerlar yüklenemez.
signed-out-get-browser = WebView2'yi edin
signed-out-retry = Yeniden dene
signed-out-why = Neden: { $why }
signed-out-trying = Giriş yapılıyor…
signed-out-close = Kapat
signed-out-form-title = Giriş yap
signed-out-unofficial = Resmi olmayan giriş
signed-out-form-body = Impulse, { $sources } tarafından yapılmamıştır. Şifren yalnızca { $sources } sunucularına gider ve saklanmaz.
signed-out-login = E-posta veya kullanıcı adı
signed-out-password = Şifre
signed-out-sign-in = Giriş yap
signed-out-confirm = Küçük pencerede insan olduğunu doğrula
signed-out-no-account = Hesabın yok mu?
signed-out-sign-up = Hesap oluştur
signed-out-reset = Şifreni mi unuttun?
signed-out-adopt = Bu bilgisayardaki { $sources } oturumunu kullan
signed-out-or-off = Veya Ayarlar'dan kapat
setup-title = Bileşenler
setup-title-missing = Eksik
setup-body = Impulse'un giriş yapması ve trainerları çalıştırması için bunlar gerekir.
setup-missing = Bu bilgisayarda yok
setup-download = İndir
setup-update = { $version } sürümüne güncelle
setup-cancel = İptal
setup-retry = Tekrar dene
setup-why = Neden: { $why }
setup-installing = Kuruluyor…
setup-progress = { $done } / { $total } MB
setup-progress-open = { $done } MB
setup-checking = Denetleniyor…
setup-version = Sürüm
setup-here = Bu bilgisayarda
page-minimize = Simge durumuna küçült
page-maximize = Ekranı kapla
page-restore = Önceki boyutuna getir

## Library

library-favorites = Favoriler
library-games = Oyunlar
library-hidden = Gizli
library-show-hidden = Gizli oyunları göster
library-no-match = Eşleşen oyun yok
library-filtered = { $shown } / { $total }
library-no-trainers = Trainer filtresiyle gizlendi
library-show-all = Tüm oyunları göster
library-add = Ekle
library-add-game = Oyun ekle
library-resize = Oyun listesini yeniden boyutlandır
library-live = Aktif
library-waiting = Bekliyor
library-outdated = Çalışmayabilir
library-no-trainer = Trainer yok
library-engine-count = { $engine } { $count }
library-menu = Liste seçenekleri
library-actions = Oyun işlemleri
library-sort = Sırala
library-sort-played = Son oynanan
library-played-on = Son oynama: { $date }
library-sort-most = En çok oynanan
library-sort-name = Ad A-Z
library-sort-name-back = Ad Z-A
library-trainer-only = Yalnızca trainerı olan oyunlar
library-scanning-tag = [ Tarama ]
library-scanning = Kurulu oyunlar aranıyor
library-scanning-body = Oyun kataloğu ve başlatıcıların taranıyor.
library-empty-tag = [ Oyun yok ]
library-empty = Kurulu oyun bulunamadı
library-empty-body = Impulse, trainerı olan oyunları Steam, Epic, GOG, Ubisoft, Xbox, Rockstar, EA ve Amazon Games'te arar.
library-source-own = Kendi .exe'n
library-source-show = Klasörde göster
library-source-add = .exe ekle
library-source-change = .exe değiştir
library-source-remove = .exe kaldır
library-source-trainer = Trainer değiştir...
library-source-own-trainer = Kendi trainer'ı
library-source-import = { $name } içe aktar...
library-import-pick = Dosya seç
library-imported = Bu oyunun trainerı artık { $name }
library-held = Çalışan bir oyun kullanıyor
import-title = { $name } içe aktarılıyor
import-replace-title = { $name } değiştirilsin mi?
import-done = { $name } içe aktarıldı
import-unlinked = { $name } içe aktarıldı, bu oyunun trainerı olarak ayarlanmadı
import-failed = İçe aktarılmadı
import-replace-failed = Yeni dosya kullanılmadı
import-copied = { $done } / { $total }
import-holds = İçindekiler
import-wait-hint = betikleri açıldıktan sonra ayarlanabilir
import-hotkeys = { $count ->
    [one] Dosyadan 1 kısayol
   *[other] Dosyadan { $count } kısayol
}
import-hotkeys-hint = diğer trainerlardaki gibi yeniden atanabilir
# outdated, English now: Single-player only: tables write into the game's memory.
import-single = Yalnızca tek oyunculu: oyunun belleğine yazar.
# import-many-done = { $count ->
#     [one] { $done } of { $count } file imported
#    *[other] { $done } of { $count } files imported
# }
# import-many-title = Import tables
# import-many-code = { $mods }. Its code is off until you trust it
# import-many-into = Into the group
# import-many-here = Already in your tables, left where it is
# import-many-joined = They are in { $game }'s list now.
# import-many-more = Choose more files
# import-many-close = Done
import-checked = { $file } kontrol edildi.
import-mods = Hileler
import-added = { $count } eklendi
import-removed = { $count } kaldırıldı
import-kept = { $count } korundu
import-yours = Seninkiler
import-yours-kept = Korunan hilelerin kısayolları, sabitlemeleri ve koleksiyonları kalır
import-serves = { $count ->
    [one] 1 oyunda kullanılıyor
   *[other] { $count } oyunda kullanılıyor
}
import-replace = Değiştir
import-replaced = { $name } değiştirildi
import-stays = { $name } olduğu gibi kaldı.
import-another = Başka dosya seç
import-more = { $names } ve { $count } tane daha
sources-tables-empty = Henüz tablo yok
# outdated, English now: Import .CT files, several at once if you like, or drop them here. A table can be used for any of your games.
sources-tables-empty-hint = Bir oyunun Cheat Engine sekmesinden içe aktar veya pencereye bir .CT dosyası bırak.
# group-new = New group
# group-new-option = New group…
# group-import-into = Import into { $group }
# group-your-games = Your games
# group-none = No group
# group-new-takes = { $count ->
#     [one] { $count } table goes in
#    *[other] { $count } tables go in
# }
# group-new-named = A group named “{ $name }”
# group-new-no-game = For no game
# group-new-hint = Enter makes it, Esc drops it
# group-import = Import into it…
# group-rename = Rename
# group-game = Its game
# group-ungroup = Ungroup
# group-stays = Tables stay
# group-joins = They join the game's list too
# group-drop = { $count ->
#     [one] Drop to import { $count } file here
#    *[other] Drop to import { $count } files here
# }
# group-empty = Drop tables here
# your-tables-filter = filter
# your-tables-col-name = Table
# your-tables-col-mods = Mods
# your-tables-col-code = Code
# your-tables-col-used = Used by
# your-tables-col-imported = Imported
# your-tables-in-use = In use
# your-tables-running = Running
# your-tables-use-it = Use it
# your-tables-no-game = No game
# your-tables-games = { $count ->
#     [one] { $count } game
#    *[other] { $count } games
# }
# your-tables-use-for = Use for a game…
# your-tables-move = Move to group
# your-tables-rename = Rename
# your-tables-selected = { $count ->
#     [one] { $count } selected
#    *[other] { $count } selected
# }
# your-tables-delete-many = { $count ->
#     [one] Delete { $count } table?
#    *[other] Delete { $count } tables?
# }
# your-tables-delete-many-goes = Their pins, hotkeys and collections go with them. The files on your disk stay.
# your-tables-shared = Games that share a table share its pins, hotkeys and collections.
sources-table-serves = { $games } için kullanılıyor
sources-table-serves-none = şu an hiçbir oyunda kullanılmıyor
sources-table-replace = Daha yeni bir dosyayla değiştir
sources-table-show = Dosyayı göster
sources-table-delete = Sil
sources-table-delete-title = { $name } silinsin mi?
sources-table-delete-serves = { $count ->
    [one] Şu oyunda kullanılıyor: { $games }.
   *[other] { $count } oyunda kullanılıyor: { $games }.
}
sources-table-delete-serves-none = Şu an hiçbir oyunda kullanılmıyor.
sources-table-delete-goes = Sabitlemeleri, kısayolları ve koleksiyonları da silinir. Diskindeki dosya kalır.
sources-table-not-deleted = Silinemedi: { $why }
# outdated, English now: Trusted
sources-table-code-trusted = Koda güvenildi
# outdated, English now: Off
sources-table-code-off = Kod kapalı
# sources-table-code-none = None
sources-table-code-trust = Koduna güven
sources-table-code-keep-off = Kodunu kapalı tut
sources-table-code-failed = Değiştirilemedi: { $why }
code-title = Bu tablo kendi kodunu çalıştırıyor
code-cheats = Kodu çalıştıran kayıtlar
code-more = ve { $count } tane daha
code-hint = Her tablo için bir kez sorulur. Kapalı bırakılırsa listede desteklenmiyor olarak görünür. Ayarlar → Kaynaklar'dan değiştirebilirsin.
code-keep-off = Kapalı tut
code-trust = Bu tabloya güven
library-source-version = Sürüm
library-version-current-latest = En yeni
library-version-newest = { $date } (en yeni)
library-version-undated = Tarihsiz
library-version-loading = Yükleniyor...
library-version-none = Listelenen sürüm yok
library-version-reset = Daha yeni bir trainer çıktı: seçtiğin sürüm sıfırlandı

## Picker

picker-title = Oyun ekle
picker-owned = Birden fazla oyun bulundu. Hangisi?
picker-unowned = Katalogda eşleşme yok. Oyun adıyla ara
picker-in-library = { $store }  Kütüphanede
picker-prompt = Oyunun .exe dosyasını seç
picker-trainer-title = Trainer seç
picker-trainer = Önce diğer mağazalar, sonra ada göre: başka sürüm için trainer uymayabilir
picker-in-use = Kullanımda
picker-find-title = Ara
picker-find = Oyunlar, ayarlar ve eylemler · ↑ ↓ seç, Enter ile aç
picker-switch = Şuna geç: { $engine }
picker-recent = Son kullanılanlar
picker-none = Sonuç bulunamadı
add-program = Program
add-trainer = Trainer
add-change = Değiştir
add-yes = Ekle
add-named-catalog = Katalogdan { $name } adıyla
add-named-folder = Klasöründen { $name } adıyla
add-match-name = { $engine }: { $name }
add-match = katalog eşleşmesi
add-no-trainer = henüz trainer yok
add-in-library = kütüphanende
add-find = Katalogda bul...
add-find-hint = eşleşme yok: ada göre seç
add-import-hint = indirdiğin bir { $files } dosyası
add-none = Şimdilik yok
add-none-hint = daha sonra sayfasından ekleyebilirsin

## Drop

drop-import = İçe aktarmak için bırak
drop-import-for = { $game } için { $kind }
drop-open = Önce bir oyun aç
drop-busy = Önce trainerı durdur
drop-open-for = Ardından buraya bırak: { $kind }
drop-add = Oyun eklemek için bırak
drop-refused = Tek bir dosya bırak: { $types }

## Cheats

cheats-failed-tag = [ Veri yok ]
cheats-failed = Hile listesi indirilemedi
cheats-failed-body = İndirilemedi: { $why }. Oyunu açtığında Impulse tekrar dener.
cheats-filter = hile, yol veya kısayol ara
cheats-all = Tümü
cheats-layout = Görünüm
cheats-auto = Otomatik
cheats-list = Liste
cheats-grid = Tablo
cheats-collection = Koleksiyon
cheats-toggle = Anahtar
cheats-reveal = Yerinde göster
cheats-match = { $name } { $count }
cheats-state = Değer / durum
cheats-filter-key = Ctrl F
cheats-pinned = Sabit
cheats-kept = Bir kez indirilir, sonra diskte kalır.
cheats-notes = Oynamadan önce oku
cheats-no-trainer-tag = [ Trainer yok ]
cheats-no-trainer = { $game } için henüz trainer yok
cheats-no-trainer-body = Bu oyun için henüz trainer yok. Çıktığında kütüphanende görürsün.
cheats-unread = { $game } oyununun bu kopyası için trainer yok
cheats-unread-body = Bir trainer var, ama { $file } oyun klasöründe yok veya okunamıyor. Oyun dosyalarını başlatıcısından kontrol et.
cheats-unread-linux = Trainer, Windows sürümünü gerektiriyor, ama { $file } oyun klasöründe yok veya okunamıyor. Yerel Linux sürümünü kullanıyorsan Steam'de oyunun Özellikler > Uyumluluk sayfasını aç, Impulse'ı veya başka bir Proton aracını zorunlu kıl ve Steam'in oyunu yeniden indirmesini bekle. Zaten Proton kullanıyorsan oyun dosyalarını doğrula.
cheats-other-store = Bu mağaza için henüz yok, ama { $store } sürümünde var. Sürümler mağazalar arasında farklı olabilir, bu yüzden seninkine uymayabilir.
cheats-use-trainer = { $store } trainer'ını kullan
cheats-other-trainer = Başka trainer...
cheats-not-installed = Kurulu değil · hileleri kullanmak için oyunu ekle
cheats-loading-tag = [ Yükleniyor ]
cheats-loading = Hile listesi yükleniyor
# Optional selector: $count
cheats-shown = { $shown } hile
cheats-filtered = { $shown } / { $total } hile
cheats-hidden = Liste seçenekleri · { $count } gizli
cheats-clashes = { $count ->
    [one] Liste seçenekleri · 1 kısayol çakışıyor
   *[other] Liste seçenekleri · { $count } kısayol çakışıyor
}
cheats-all-hidden = Tüm kategoriler gizli
cheats-no-visible-match = Görünür kategorilerde eşleşme yok
cheats-no-match = Eşleşen hile yok
cheats-no-pinned = Eşleşen sabitlenmiş hile yok
cheats-no-active = Eşleşen açık hile yok
cheats-no-saved = Eşleşen kayıtlı hile yok
cheats-retired = Güncellenmeyen trainer
cheats-retired-body = Artık güncellenmiyor ve yalnızca oyunun eski sürümlerinde çalışabilir.
cheats-refused = { $count ->
    [one] 1 hile uygulanamadı: trainer bu oyun sürümüne uymuyor olabilir
   *[other] { $count } hile uygulanamadı: trainer bu oyun sürümüne uymuyor olabilir
}
cheats-refused-body = Bu oturum için aşağıda işaretlendiler.
cheats-refused-show = Göster
cheats-refused-all = Tümünü göster
cheats-set = Ata
cheats-add = Ekle
cheats-apply = Uygula
cheats-choose = Seç…
cheats-set-done = OK
cheats-send = Gönder
cheats-actions = İşlemler
cheats-sent = Gönderildi
cheats-game = Oyun
cheats-game-tip = Oyunda: { $value }
cheats-sent-tip = Gönderilen: { $value }
cheats-value = değer
cheats-text = metin
cheats-bytes = hex bayt
cheats-not-applied = Uygulanmadı
cheats-execute = Uygula
cheats-execute-done = Tamam
cheats-save = Kaydet
# Optional selector: $count
cheats-saved = { $saved } kayıtlı
cheats-save-tip = Oturumu bitirirken açık bıraktığın hileler sonraki oturumda yeniden açılır.
cheats-unsaved = Trainer bu hilenin Kaydet ile saklanmasına izin vermiyor.
cheats-never-save = Asla kaydetme
cheats-never-saved = Kaydet'in bu hileyi atlamasını seçtin.
cheats-unsave = Kayıtlılardan kaldır
cheats-reset = Sıfırla
cheats-reset-all = Tümünü sıfırla
cheats-clear-saved = Kayıtlıları temizle
cheats-menu = Liste seçenekleri
cheats-menu-categories = Kategoriler
cheats-menu-keyboard = Klavye
cheats-menu-numpad = Numpad tuşlarını Alt + rakamlara taşı
cheats-numpad-moved = { $count ->
    [one] { $count } tuş numpad dışına taşındı
   *[other] { $count } tuş numpad dışına taşındı
}
cheats-menu-reset-hotkeys = Kısayolları sıfırla
cheats-menu-reset-filters = Tüm kategorileri göster
cheats-reset-hotkeys-ask = { $name } için atadığın tüm tuşlar trainerın kendi varsayılanına döner.
cheats-menu-unset-hotkeys = Tüm kısayolları kaldır
cheats-unset-hotkeys-ask = { $name } için hiçbir tuş atanmış kalmaz, trainerın kendi tuşları da dahil.
cheats-collection-empty = Boş: eklemek için bir hileye sağ tıkla veya Düzenle'ye bas
cheats-edit = Düzenle
cheats-delete = Sil
cheats-name-field = ad
cheats-cancel = İptal
cheats-name = Ad
cheats-icon = Simge
cheats-color = Renk
cheats-look = Renk ve simge
cheats-create = Oluştur
cheats-collect-live = { $count ->
    [one] Açık olan hileyi ekle
   *[other] Açık olan { $count } hileyi ekle
}
cheats-collection-with = { $count ->
    [one] { $count } hile ile
   *[other] { $count } hile ile
}
cheats-edited = { $count ->
    [one] { $count } hile · oyunda değişiklik yok
   *[other] { $count } hile · oyunda değişiklik yok
}
cheats-take = Oyundan al
cheats-take-tip = Şu an açık olan hileler ve değerleri
cheats-done = Bitti
cheats-only-shown = yalnızca gösterilir
cheats-activate = Aç
cheats-turn-off = Kapat
cheats-start-first = Önce oyunu başlat
cheats-delete-collection = Koleksiyonu sil
cheats-delete-collection-ask = { $name } silinsin mi? Hileleri olduğu gibi kalır.
cheats-collections = Koleksiyonlar
cheats-several = { $name } ({ $count })
cheats-leave = { $name } koleksiyonundan kaldır
cheats-new-collection = Yeni koleksiyon
cheats-new-collection-of = Yeni koleksiyon…
cheats-pin = Sabitle
cheats-unpin = Sabitlemeyi kaldır
cheats-waits = Önce { $name } açılmalı
cheats-unsupported = Desteklenmiyor
cheats-on = { $count } açık
cheats-unsupported-fold = { $count } desteklenmiyor: { $kinds }
cheats-unsupported-count = { $count } desteklenmiyor
cheats-table-title = { $game } için tablo yok
cheats-table-drop = veya pencereye bir dosya bırak
cheats-table-imported = içe aktarıldı: { $day }
cheats-table-work = { $count } çalışıyor
cheats-table-wait = { $count } tanesi betik bekliyor

## Hotkeys

hotkeys-press-keys = Tuşlara bas
hotkeys-off = Kapalı
hotkeys-in-game = Oyun içi
hotkeys-global = Genel
hotkeys-enabled = Kısayollar
hotkeys-enabled-hint = trainer kısayolları oturum boyunca çalışır
hotkeys-works-in = Nerede çalışır?
hotkeys-works-in-hint = oyun içi kısayollar sadece oyun penceresi öndeyken çalışır
hotkeys-bind-hint = Esc iptal · Bksp varsayılan · Del kaldır
hotkeys-bind-hint-required = Esc iptal · Bksp varsayılan
hotkeys-clash-tip = Şunu da tetikler: { $names } · Düzeltmek için sağ tıkla
hotkeys-also-fires = Şunu da tetikler: { $names }
hotkeys-conflict = Kısayollar: çakışma
hotkeys-special = Kısayollar: engelleme veya basılı tutma açık
hotkeys-conflict-special = Kısayollar: çakışma · engelleme veya basılı tutma açık
hotkeys-menu = Kısayol
hotkeys-change = Tuşları değiştir
hotkeys-unset = Kaldır
hotkeys-default = Varsayılan: { $keys }
hotkeys-none = yok
hotkeys-unset-other = Kaldır: { $name }
hotkeys-block = Oyuna iletme
hotkeys-blocked-tip = Bu tuş basımı oyuna gitmez
hotkeys-hold = Yalnızca basılı tutarken
hotkeys-held-tip = Yalnızca basılı tutulduğunda açık
hotkeys-blocked-held-tip = Yalnızca basılı tutulduğunda açık · Bu tuş basımı oyuna gitmez
hotkeys-app = Uygulama kısayolları
hotkeys-app-hint = overlay ve harita tuşları
hotkeys-group-pins = Harita işaretleri
hotkeys-pin-here-hint = bulunduğun yere işaret bırakır
hotkeys-pin-shot-hint = bulunduğun yere ekran görüntülü işaret bırakır
hotkeys-pin-there-hint = tekrar basana kadar işaretin konacağı yeri gösterir
# outdated, English now: puts the pin where the ring is
hotkeys-pin-put-hint = işareti halkanın olduğu yere koyar; bu tuş basımı oyuna gitmez
hotkeys-reset-app = Uygulama kısayollarını sıfırla
hotkeys-reset-app-ask = Tüm uygulama kısayolları varsayılanına döner.
hotkeys-unset-app = Uygulama kısayollarını kaldır
hotkeys-unset-app-ask = Overlay kısayolu dışında hiçbir uygulama kısayolu atanmış kalmaz.
hotkeys-button = Kısayollar
hotkeys-set-to = { $value } olarak ayarla
hotkeys-toggle-values = { $first } ↔ { $second } değiştir
hotkeys-second-value = İkinci değer
hotkeys-add-value = Değer tuşu ekle
hotkeys-remove = Kaldır
hotkeys-bind-hint-value = Esc iptal · Del kaldır

## Trainer

trainer-none = Trainer yok
trainer-mods = { $count ->
    [one] { $count } hile
   *[other] { $count } hile
}
trainer-from = { $store } trainer
trainer-from-tip = { $store } sürümü için yapıldı. Sürümler mağazalar arasında farklıdır, bu yüzden seninkine uymayabilir.
trainer-version = v{ $version }
trainer-version-unknown = Sürüm bilinmiyor
trainer-not-installed = Kurulu değil
trainer-outdated = Trainer eski olabilir
trainer-outdated-body = Oyununun sürümüyle eşleşmiyor ama yine de çalışabilir. Trainer güncellemelerini { $provider } yayınlar, Impulse da bunları kendisi alır.
trainer-sessions = { $count ->
    [one] { $count } oturum
   *[other] { $count } oturum
}
trainer-played-min = { $count } dk
# Optional selector: $count
trainer-played-hours = { $hours } sa

## Run

run-conflict-title = İki trainer da kullanılsın mı?
run-conflict-body = Aynı şeyi değiştiren hileler çakışabilir. Her hilenin yalnızca bir sürümünü aç.
run-incompatible = Bu motorlar birlikte çalışamaz.
run-first-only = Önce bu trainerı başlat. Oyunu kendisi başlatmalı.
run-needs-launch = Bu trainer oyunu kendisi başlatmalı. Linux'ta çalışmaz.
run-switching = bir motor açılıyor veya kapanıyor, birazdan tekrar dene
run-preparing = Trainer hazırlanıyor
run-launching = Oyun açılıyor
run-waiting = Oyun bekleniyor
run-waiting-for = { $exe } bekleniyor
run-process-choose = İşlem seç
run-process-auto = Otomatik
run-process-running = Çalışanlar
run-process-none = Penceresi olan program yok
run-attaching = Trainer yükleniyor
run-stopping = Trainer kapanıyor
run-stop = Durdur
run-launch = Oyun + trainer
run-play = Oyna
run-play-alone = Hilesiz başlat
run-attach = Bağla
run-start-game = Oyunu başlat
run-start-first = Önce oyunu başlat, sonra Bağla'ya bas
run-quit-first = Impulse'tan çık, oyunu başlat, sonra oyun çalışırken Impulse'u aç
run-running = { $exe } çalışıyor
run-enter = Enter
run-session = Oturum
run-last-session = Son oturum
run-active = Açık
run-hotkeys = Kısayol
run-idle = Trainer kapalı · hileler için başlat
run-unconfirmed-title = Oyun güncellendi
run-unconfirmed-body = Oyunun sürümü trainerın desteklediği sürümden daha yeni. Trainer güncellenene kadar bazı hileler çalışmayabilir. Yine de başlatılsın mı?
run-unconfirmed-skip = Her zaman başlat
run-ask-cancel = İptal
run-unconfirmed-play = Yine de başlat
run-unconfirmed-ask = Oyun güncellenince sor
run-unconfirmed-ask-hint = oyunun sürümü trainerın desteklediğinden yeniyse başlatmadan önce sor
run-elevate-title = Oyun yönetici olarak çalışıyor
run-elevate-body = Oyuna bağlanabilmesi, kısayolların ve overlay'in çalışabilmesi için Impulse da yönetici olarak çalışmalıdır.
run-elevate-restart = Yönetici olarak yeniden başlat
run-restart-title = Önce oyunu kapat
run-restart-body = Bu trainer yalnızca oyunu Impulse başlattığında çalışır. Oyunu kapat, sonra buradan başlat.
run-risk-title = Bu oyunda hile koruması var
run-risk-body = Dosyaları oyunun klasöründe. Impulse oyunun belleğini okur ve overlay'i oyun içine çizebilir: hile koruması bu yüzden hesabını yasaklayabilir. Yalnızca çevrimdışı oyna. Riski göze alıp devam edilsin mi?
run-rival-wait = { $app } uygulamasının kapanması bekleniyor
run-rival-close = { $app } uygulamasını kapat
run-rival-elevated = { $app } yönetici olarak çalışıyor: kendin kapatıp tekrar başlat
run-unstopped = Oyun yeniden başlatılana kadar hileler açık kalabilir
run-ended = Oturum durdu: { $why }

## Map

teleport-failed = Işınlanma başarısız: { $why }
map-failed-tag = [ Harita yok ]
map-failed = Harita açılamadı
map-failed-body = Yüklenemedi: { $why }.
map-title = Harita
map-none = Bu oyun için etkileşimli harita yok
map-link = Harita bağla
map-unlink = Bağı kaldır
map-own-name = Harita { $number }
map-own-add = Kendi haritanı ekle
map-own-about = Kendi işaretlerin için boş bir ızgara. Oyunda bulunduğun yerden başlar.
map-own-create = Harita ekle
map-own-edit = Yeniden adlandırmak veya silmek için sağ tıkla
map-own-rename = Harita adı
map-own-save = Kaydet
map-own-delete = Haritayı sil…
map-own-delete-title = Haritayı sil
map-own-delete-ask = { $name } haritası ve üzerindeki tüm işaretler silinsin mi?
map-own-waits = Harita bulunduğun yerden başlar: Impulse açıkken oyuna gir
map-tie = Bu haritada beni göster
map-tie-start = Oyunu başlat
map-tie-look = Oyuna gir ve bir kez etrafına bak
map-tie-put = Beni bulunduğun yere sürükle
map-tie-told = Tam değil mi? Sayıyı sürükle. Sonra uzaklaş
map-tie-walk = Oradan uzaklaş
map-tie-walked = { $n } / { $far } m
map-tie-next = Yeterince uzaklaştın. Beni şimdi bulunduğun yere sürükle
map-tie-check = Bu sensin. Kaymış mı? İşaretçiyi sürükle
map-tie-loose = Bir yer kaymış. Sayısını durduğun yere sürükle
map-tie-mend = Konumumu düzelt
map-untie = Bu haritada beni gösterme
map-here = Buradayım
map-here-hint = Bu işarettesin: bunun gibi birkaç yer seçersen harita seni gösterir
map-link-title = Harita bağla
map-link-caption = Oyunu listeden seç
map-link-empty = Harita kaynaklarında bu adla bir oyun bulunamadı.
map-refresh = Yenile
map-tour = Harita turu
map-data = Veri
map-download-media = İşaret medyasını indir…
map-download-title = İşaret medyası
map-download-region = Bu bölgeyi indir…
map-download-whole = Tüm harita
map-download-pictures = Önizlemeler ve orijinaller
map-download-videos = Videolar
map-download-cached = Önbellekte
map-download-missing = { $count } kullanılamıyor
map-download-budget = Kullanılabilir
map-download-estimate = Tahmini boyut
map-download-unknown = Bilinmiyor
map-download-rate = Hız
map-download-eta = Kalan süre
map-download-parallel = Eşzamanlı indirme
map-download-volume = { $size } / ~{ $total }
map-download-speed = { $size }/sn
map-download-seconds = ~{ $n } sn
map-download-minutes = ~{ $n } dk
map-download-hours = ~{ $n } sa
map-download-empty = İndirilecek işaret medyası kalmadı
map-download-progress = Dosyalar: { $done } / { $total }
map-download-percent = %{ $percent }
map-download-failed = İndirilemedi: { $count }
map-download-full = İndirme sınırına ulaşıldı. Devam etmeden önce önbellek alanını kontrol et.
map-download-hint = Haritayı açık tut. Daha sonra devam edebilirsin.
map-import-from = { $source } üzerinden içe aktar
map-loading-tag = [ Yükleniyor ]
map-loading = Harita yükleniyor
map-loading-body = İşaretler ve harita parçaları ilk yüklemeden sonra diskte kalır.
map-search = yer, grup veya kelime ara
map-search-in = burada ara
map-search-key = Ctrl F
map-search-clear = Aramayı temizle
map-unfinished = Harita henüz tamamlanmadı. Bazı işaretler eksik olabilir ya da yer değiştirebilir.
map-view = Görünüm
map-view-everything = Tümü
map-view-nothing = Hiçbiri
map-view-custom = Özel
map-view-count = { $view } ({ $count })
map-my-views = Görünümlerim
map-view-save-current = Mevcut durumu görünüm olarak kaydet…
map-view-rename = Yeniden adlandır
map-view-delete = Sil
map-view-changed = Bu görünümü değiştirdin
map-view-reset = Sıfırla
map-view-update = Güncelle
map-view-save-new = Yeni olarak kaydet…
map-view-show-only = Yalnızca bunu göster
map-view-show-all = Tümünü göster
map-view-save = Görünümü kaydet
map-view-rename-title = Görünümü yeniden adlandır
map-view-name = Ad
map-view-cancel = İptal
map-view-keeps = Neleri saklar
map-view-groups = Haritadaki gruplar
map-view-found = Bulunan filtresi
map-view-all = Tümü
map-view-none = Hiçbiri
map-view-some = { $names } ({ $shown }/{ $all })
map-view-kept = Bu bilgisayarda her harita için ayrı saklanır.
map-found = Bulundu
map-found-count = Bulunan
map-found-in = Bulundu · { $group }
map-found-percent = · %{ $percent }
map-mark-found = Bulundu işaretle
map-mark-all-found = Tümünü bulundu işaretle
map-clear-found = Bulunanları temizle
map-bulk-mark = { $name } bulundu olarak işaretlensin mi?
map-bulk-clear = { $name } için bulundu işaretleri temizlensin mi?
map-results-groups = Gruplar
map-results-list = Yerler
map-manage-groups = Gizli ve boş grupları göster
map-results-only = Yalnızca eşleşen grupları göster
map-unfound = Bulunmayan
map-back = Tüm gruplara dön
map-on-map = Haritada
map-teleport = Işınlan
map-teleportable-only = Yalnızca ışınlanabilirler
map-teleport-here = Buraya ışınlan
map-autofind = Otomatik bulundu işaretle
map-autofind-help = Yüksekliği de hesaba katar. Yüksekliği bilinmeyen bir işaretin yanında 2 saniye bekle. Kendi işaretlerin sana bırakılır
map-autofind-within = Mesafe
map-teleport-height = Işınlanma yüksekliği
map-teleport-height-hint = Haritadaki işaretlere ve noktalara ışınlanma yüksekliğine eklenir, oyun birimiyle
map-pin-here = Burayı işaretle
map-pin-shot = Fotoğrafla işaretle
map-pin-there = Baktığın yeri işaretle
map-pin-put = İşareti oraya koy
map-confirm-teleport = Işınlanmayı onayla
map-delete-pin = İşareti sil
map-delete-pin-hint = İşaretlerim'den kaldırır
map-confirm-delete = Silmeyi onayla
map-confirm-delete-hint = Kalıcı olarak silmek için tekrar bas
map-add-pin = Buraya işaretimi ekle
map-my-pin = İşaretim
map-my-pins = İşaretlerim
# Optional selector: $count
map-pin-name = İşaret { $number }
map-name-field = işaret adı
map-note-field = not
map-no-pins = İşaret eklemek için haritaya sağ tıkla.
map-group = Grup
map-group-none = Grup yok
map-group-pick = Grup seç
map-group-search = Grup ara
map-built-in = Yerleşik
map-my-map = Haritam
map-mine = Benim
map-group-new-in = { $category } içinde yeni grup…
map-category-new = Yeni kategori…
map-group-new = Yeni grup
map-group-name = Ad
map-group-category = Kategori
map-category-name = Yeni kategorinin adı
map-group-color = Renk
map-group-color-follows = Kategorinin rengi
map-group-cancel = İptal
map-group-save = Grubu kaydet
map-icon = Simge
map-icon-pick = Simge seç
map-icon-search = Simge ara
map-icon-default = Varsayılan
map-icon-upload = Yükle…
map-my-icons = Simgelerim
map-my-icon = Simgem
map-regions = Bölgeler
map-layer-regions = Bölgeler
# Optional selector: $count
map-places = { $places ->
    [one] { $places } yer
   *[other] { $places } yer
}
map-no-matches = Sonuç yok. Bir grup adı veya daha kısa bir kelimeyle ara.
map-empty-view = Bu görünümle eşleşen yer yok.
map-show-more = { $count } tane daha göster
map-nearby = Yakında
map-copy = Kopyala
map-copied = Kopyalandı
map-hide-group = Haritada tümünü gizle: { $group }
map-hide-group-hint = Gizli grupları göstermek için Gruplar'daki göz simgesini kullan
map-this-pin = Bu işaret
map-pin-hide = Bu işareti gizle
map-pin-hide-hint = Haritadan gizlenir ve sayıma katılmaz
map-pin-unhide = Bu işareti göster
map-pin-unhide-hint = Haritada görünür ve sayıma katılır
map-pin-copy = Kendi kopyamı oluştur
map-pin-copy-hint = Orijinalini gizler ve kopyanı grubuna ekler
map-add-media = Medya ekle
map-media-remove = Kaldır
map-hidden-pins = Gizli işaretler
map-pin-drag = Alt + sürükle taşır
map-video = Video
map-video-no-av1 = Windows'ta AV1 video oynatmak için ücretsiz bir uzantı gerekiyor
map-video-get-av1 = AV1 Video Extension'ı edin
map-photo = Fotoğraf
map-layer-labels = Yer adları
map-layer-clusters = Yakın işaretleri grupla
map-layer-mini-clusters = Mini haritada da
map-layer-rises = Yakındaki yükseklikler
map-axis-x = X
map-axis-y = Y
map-axis-z = Z
map-open = Haritayı aç
map-sidebar = Yan çubuğu aç/kapat
map-media = Medya
map-follow = Oyuncuyu takip et
map-zoom-in = Yakınlaştır
map-zoom-out = Uzaklaştır
map-layers = Katmanlar
map-style = Harita stili
map-show-on-map = Haritada göster
map-player = Oyuncu
map-player-accent = Tema vurgusu
map-player-size = Boyut
map-player-small = Küçük
map-player-medium = Orta
map-player-large = Büyük
map-player-shape = Şekil
map-player-crosshair = Nişangah
map-player-arrow = Ok
map-player-dot = Nokta
map-player-cone = Yön konisi
map-player-cone-off = Kapalı
map-player-cone-short = Kısa
map-player-cone-long = Uzun
map-more = Daha fazla
map-keys-game = Oyun öndeyken
map-pin-off = Olduğun yeri işaretlemek için oyunu başlat
map-follow-off = Takip etmek için oyunu başlat
map-teleport-off = Işınlanmak için oyunu başlat
map-teleport-no-height = Trainer yüksekliğini henüz bildirmedi
map-this-spot = Bu nokta
map-pin-name-new = İşaretim { $number }
map-teleported = Işınlanıldı
map-pin-deleted = İşaret silindi
map-imported = İçe aktarıldı
map-import-counts = Bulunan { $found } · yeni işaret { $added } · güncellenen { $updated }
map-import-failed = İçe aktarılamadı: { $why }
map-pack-export = Paketi dışa aktar…
map-pack-import = Paketi içe aktar…
map-pack-export-title = Paketi dışa aktar
map-pack-import-title = Paketi içe aktar
map-pack-name = Ad
map-pack-author = Oluşturan
map-pack-description = Açıklama
map-pack-holds = İçindekiler
map-pack-counts = İşaret { $pins } · grup { $groups } · kategori { $categories } · gizli { $hidden }
map-pack-size = Boyut yaklaşık { $size }
map-pack-with-progress = İlerlememle birlikte
map-pack-with-views = Görünümlerimle birlikte ({ $count })
map-pack-views = Görünüm { $count }
map-pack-take-progress = Paketin ilerlemesiyle (bulunanlar yalnızca eklenir)
map-pack-save = Dışa aktar…
map-pack-take = İçe aktar
map-pack-restore = Geri yükle
map-pack-cancel = İptal
map-pack-pick = Bir paket seç
map-pack-file = Harita paketi
map-pack-saved = Paket dışa aktarıldı
map-pack-not-saved = Dışa aktarılamadı: { $why }
map-pack-taken = Paket içe aktarıldı
map-pack-restored = Haritam geri yüklendi
map-pack-unreadable = Geçerli bir paket değil ya da dosya bozuk
map-pack-by = Oluşturan: { $author } · revizyon { $revision }
map-pack-revision = Revizyon { $revision }
map-pack-elsewhere = Bu paket şu harita için: { $map }. İçe aktarmak için o haritayı aç.
map-pack-own = Kendi haritan: Haritam bu sürüme geri döner.
map-pack-newer = Sendeki paketi günceller (revizyon { $revision }).
map-pack-older = Sendeki paketten daha eski (revizyon { $revision }).
map-pack-same = Bu revizyon sende zaten var.
map-pack-remove = Paketi kaldır
map-pack-remove-again = Kaldırmak için tekrar bas
map-pack-not-removed = Kaldırılamadı: { $why }
map-pack-pin-copy-hint = Kopyayı düzenleyebilirsin; bu işaret paketinde kalır
map-pin-show-anyway = Yine de göster
map-pin-show-anyway-hint = Bir paket gizlese bile haritada tekrar görünür
map-pin-hidden-by = Gizleyen: { $who }
map-hidden-by-you = sen
map-actions = İşlemler
map-group-new-here = Buraya yeni grup…
map-show-all = Tümünü göster
map-hide-all = Tümünü gizle
map-group-show = Haritada göster
map-group-hide = Haritada gizle
map-mark-unfound = Bulunmadı işaretle
map-group-edit = Grubu düzenle…
map-group-edit-title = Grubu düzenle
map-group-delete = Grubu sil…
map-group-delete-title = Grubu sil
map-group-delete-ask = { $name } grubu silinsin mi? İşaretleri İşaretlerim'de kalır.
map-category-edit = Kategoriyi düzenle…
map-category-new-title = Yeni kategori
map-category-edit-title = Kategoriyi düzenle
map-category-save = Kategoriyi kaydet
map-category-delete = Kategoriyi sil…
map-category-delete-title = Kategoriyi sil
map-category-delete-ask = { $name } kategorisi ve grupları silinsin mi? İşaretleri İşaretlerim'de kalır.
map-pin-delete = İşareti sil…
map-pin-delete-ask = { $name } işareti kalıcı olarak silinsin mi?
map-delete = Sil
map-pack-turn-on = Aç
map-pack-turn-off = Kapat
map-pack-remove-menu = Paketi kaldır…
map-pack-remove-ask = { $name } paketi kaldırılsın mı? İşaretlerindeki bulundu işaretlerin kalır.
map-pack-remove-yes = Kaldır
map-fold-all = Tümünü daralt
map-unfold-all = Tümünü genişlet
map-new = Yeni
map-list-which = Hangi işaretler
map-list-all = Tümü
map-list-from-packs = Paketlerden
map-pack-details = Ayrıntılar…
map-pack-compare = Haritada karşılaştır
map-compare-original = Orijinal
map-compare-with-packs = Paketlerle
map-pack-changes = Bu paketin değiştirdikleri
map-pack-added = Eklenen
map-pack-hidden = Gizlenen
map-pack-replaced = Kopyalarıyla değiştirilen
map-pack-files = Dosyalar
map-pack-in-group = { $category } / { $group }
map-pack-groups-pins = { $groups ->
    [one] 1 grup
   *[other] { $groups } grup
} · { $pins ->
    [one] 1 işaret
   *[other] { $pins } işaret
}
map-pack-pins = { $count ->
    [one] 1 işaret
   *[other] { $count } işaret
}
map-pack-files-count = { $icons ->
    [one] 1 simge
   *[other] { $icons } simge
} · { $media ->
    [one] 1 medya dosyası
   *[other] { $media } medya dosyası
}
map-with-key = { $name } ({ $key })
map-keys-map = Haritada
map-find = Ara
map-sidebar-key = Ctrl B
map-follow-key = F
map-found-key = M
map-teleport-key = T
map-media-turn = Medyayı değiştir
map-media-turn-key = Shift ← →
map-turn = Haritayı döndür
map-turn-key = Q E · Ctrl veya tekerlekle sürükle
map-north = Kuzeyi yukarı al
map-north-key = N
map-route-track = Takip et
map-route-track-key = R
map-route-stop-tracking = Takibi durdur
map-route-next = Sonraki bulunmayan
map-route-nearest = En yakın bulunmayanı takip et
map-sort = Sırala
map-sort-default = Varsayılan
map-sort-nearest = En yakın
map-route-stop = Durdur
map-route-off = Takip etmek için oyunu başlat.
map-route-waiting = Konumun bekleniyor
map-side-n = K
map-side-ne = KD
map-side-e = D
map-side-se = GD
map-side-s = G
map-side-sw = GB
map-side-w = B
map-side-nw = KB

## Overlay

overlay-dock-mods = Hile
overlay-dock-map = Harita
overlay-dock-session = Oturum
overlay-dock-minimap = Mini harita
overlay-dock-nearby = Yakındaki
overlay-dock-toasts = Bildirimler
# overlay-dock-hide = { $dock }: hide
overlay-dock-full = Tam ekran
overlay-dock-restore = Tam ekrandan çık
overlay-nearby-sample-name = Örnek işaret
overlay-nearby-sample-group = Grubu
overlay-nearby-sample-note = İşaretin açıklaması burada, en fazla iki satır görünür.
overlay-nearby-picture = Resmi göster
overlay-nearby-description = Açıklamayı göster
overlay-nearby-hotkey = Kısayolları göster
overlay-nearby-hide-after = Şu kadar sonra gizle
overlay-nearby-never = Hiçbir zaman
overlay-nearby-seconds = { $n } sn
overlay-nearby-radius = Yarıçap
overlay-nearby-metres = ~{ $n } m
overlay-minimap-tag = [ Mini harita ]
overlay-no-live-map = Canlı harita yok
overlay-no-live-map-hint = Mini haritanın seni takip etmesi için oyunun haritası olmalı ve trainer oyun içindeki konumunu okuyabilmeli.
overlay-ready = Overlay hazır
overlay-ready-open = Açmak için bas
overlay-pin-saved = İşaret kaydedildi
overlay-mod-changed = Hile değişti
world-focus = Nişangahtaki işaret
# outdated, English now: Moving a pin
world-editing = İşaret taşınıyor - tek tuşlar
world-found = Bulundu işaretle
world-unfound = Bulunmadı
world-track = Takip et
world-edit = Taşı
world-left = Sol
world-right = Sağ
world-up = Yükselt
world-down = Alçalt
world-far = Uzaklaştır
world-near = Yaklaştır
world-fast = Daha hızlı
world-save = Kaydet
world-confirm = Silmek için tekrar bas
world-deleted = İşaret silindi
world-retry = Harita hazır değil. Tekrar dene
world-found-help = nişangahtaki işareti bulundu işaretler, geri almak için tekrar bas
world-track-help = nişangahtaki işareti takip eder, durdurmak için tekrar bas
world-travel-help = seni nişangahtaki işarete götürür
world-edit-help = haritayı açmadan kendi işaretini taşır
world-on-map-help = overlay haritasını nişangahtaki işaretin üzerinde açar
world-side-help = 10 cm
world-height-help = 10 cm
world-depth-help = zeminde 10 cm
world-fast-help = 1 m adımlar için basılı tut
world-save-help = yeni konumu kaydeder
world-cancel-help = işareti olduğu yerde bırakır
world-delete-help = iki kez bas
world-sidebar-key = Ctrl P
world-off = Harita işaretlerini adı ve mesafesiyle doğrudan oyunun içinde görebilirsin.
world-turn-on = Aç
world-show = İşaretleri göster
world-show-help = işaretleri oyunda gösterir ya da gizler
world-style = Görünüş
world-style-round = Yuvarlak
world-style-flag = Bayrak
world-style-icon = Simge
world-style-diamond = Karo
world-solid = 3D
world-solid-medal = Madalyon
world-solid-beacon = Fener
world-solid-chevrons = Aşağı oklar
world-size = Boyut
world-dynamic = Uzaklaştıkça küçült
world-grouping = İşaretleri grupla
world-walls = Duvar arkası
world-walls-help = İşaretin ne kadar görüneceği. %100 soluklaşmayı kapatır
world-menus = Menülerde gizle
world-density = Yoğunluk
world-few = Az
world-normal = Normal
world-everything = Tümü
world-shortcuts = İşaretteki tuşlar
world-game = Bu oyun
world-distant = Uzak
world-medium = Orta
world-tracked = Takip edilen
world-camp = Kamp
world-look = Oyunda gör
world-look-back = Overlay'e dön
world-names = Etiketler
world-names-sights = Nişangahta
world-names-near = Yakın
world-names-all = Tümü
world-brief = Yalnızca mesafe
world-keys-bar = Çubuk
world-keys-wheel = Çark
world-wheel = İşaret çarkı
world-wheel-help = işaretin üzerinde basılı tut, eylemi seç, bırak
world-hold = Yalnızca CTRL+SHIFT basılıyken
world-moving = { $name } taşınıyor
world-moved = { $along } m ileri, { $up } m yukarı
world-names-help = Yakın, 20 m içindeki işaretlerdir
world-level-help = Senin yüksekliğinde dururlar
world-aim-help = Karakterin ekranın ortasını kapatıyorsa
world-behind-help = Otomatik, sabit durup etrafına baktığında mesafeyi öğrenir. Okun kaymışsa ayarla
overlay-world = Dünyadaki işaretler
overlay-world-radius = Yarıçap
overlay-world-most = Aynı anda işaret
overlay-world-heightless = Yüksekliği olmayan işaretler
overlay-world-aim = Ortanın üstü
overlay-world-behind = Kamera arkanda
overlay-world-behind-auto = otomatik
overlay-world-behind-told = Kamera { $n } m arkanda
overlay-world-find = Tekrar bul
overlay-world-needs = Kamera: trainer veya seni gösteren bir harita gerekli
overlay-world-waits = Kamera: oyun bekleniyor
overlay-world-looks = Kamera: aranıyor
overlay-world-sees = Kamera: bulundu
overlay-world-unfound = Kamera bulunamadı
overlay-world-off = Dünyadaki işaretler kapalı
overlay-world-unfound-help = { $key } → Harita → Dünyadaki işaretler
overlay-world-turn = Birkaç saniye etrafına bak
overlay-world-found = Kamera bulundu
overlay-world-tie = Bulunduğun yeri göster
overlay-tie-far = Yeterince uzaklaştın
overlay-world-aiming = { $key } iptal eder
overlay-world-nowhere = Orada işaretlenecek bir şey yok
overlay-world-inside = Oyun içi overlay modu gerekli
overlay-world-no-depth = Bu oyunda çalışmıyor
overlay-mod-refused = Uygulanmadı
overlay-collection-on = { $count ->
    [one] { $count } hile açık
   *[other] { $count } hile açık
}
overlay-toasts-show-for = Görünme süresi
overlay-toasts-sample-map = Örnek harita
overlay-toasts-sample-mod = Örnek hile
overlay-mods-numbers = Numaraları göster
overlay-mods-hotkeys = Kısayolları göster
overlay-mode = Mod
overlay-mode-hint = oyun içi modda katman, oyun izin veriyorsa doğrudan oyunun görüntüsüne çizilir ve odak oyunda kalır
overlay-mode-over = Oyun üstü
overlay-mode-in-game = Oyun içi
overlay-dll = Oyun içi overlay
overlay-dll-downloading = indiriliyor...
overlay-dll-missing = bir oyun ihtiyaç duyduğunda indirilir
overlay-dll-failed = indirilemedi, { $why }
overlay-dll-downloaded = Overlay indirildi
overlay-dll-updated = Overlay güncellendi
overlay-dll-note = Antivirüs uyarı verebilir
overlay-unavailable = Oyun içi overlay kullanılamıyor
overlay-unavailable-body = Bu oyun için Proton altında oyun içi overlay kullanılamıyor gibi görünüyor. Bunun yerine uzaktan kontrol panelini kullan: telefonundan veya Steam arayüzündeki tarayıcıdan (Shift+Tab).
overlay-other-gpu = Impulse ve oyun farklı GPU'larda çalışıyor. Oyun içi modunu kullanmak için Windows grafik ayarlarında Impulse'u oyunun GPU'suna ayarla.
overlay-unavailable-off = Bu oyun için overlay'i kapat
overlay-unavailable-ok = Tamam
overlay-hotkey = Kısayol
# outdated, English now: keyboard or mouse, only while the game is in front
overlay-hotkey-hint = Ctrl, Shift veya Alt ile bir tuş seç. Başka uygulamalarda ya da hilelerde kullanılan bir kısayol olmasın. Sadece oyun penceresi öndeyken çalışır.
overlay-minimap-hotkey = Mini harita kısayolu
overlay-minimap-hotkey-hint = mini haritayı açıp kapatır; sadece oyun penceresi öndeyken çalışır
overlay-zoom-in-hotkey = Yakınlaştır
overlay-zoom-in-hotkey-hint = mini haritayı yakınlaştırır; sadece oyun penceresi öndeyken çalışır
overlay-zoom-out-hotkey = Uzaklaştır
overlay-zoom-out-hotkey-hint = mini haritayı uzaklaştırır; sadece oyun penceresi öndeyken çalışır
overlay-mark-nearby-hotkey = Yakındakini bulundu işaretle
overlay-mark-nearby-hotkey-hint = Yakındaki işareti bulundu olarak işaretler
overlay-show-nearby-hotkey = Yakındakini haritada göster
overlay-show-nearby-hotkey-hint = overlay haritasını Yakındaki işaretin üzerinde açar
overlay-teleport-nearby-hotkey = Yakındakine ışınlan
overlay-teleport-nearby-hotkey-hint = trainer destekliyorsa seni Yakındaki işarete taşır
overlay-teleport-back-hotkey = Geri ışınlan
overlay-teleport-back-hotkey-hint = son ışınlanmadan önce bulunduğun yere geri götürür
overlay-track-next-hotkey = Sonraki bulunmayanı takip et
overlay-track-next-hotkey-hint = en yakın bulunmayan işareti, her basışta bir sonrakini takip eder
overlay-dock-tracking = Takip
overlay-tracking-sample = Burada takip etmek için bir işarette Takip et'e bas
overlay-teleported-back = Önceki konumun
overlay-back = Geri
overlay-settings = Overlay ayarları
overlay-heading-up = Mini harita seninle dönsün
overlay-minimap-nearby = Yakındaki işareti vurgula
overlay-exclusive-title = Özel tam ekran
overlay-exclusive-body = Özel tam ekranda overlay görünmeyebilir veya oyun simge durumuna küçülebilir. En iyi sonuç için oyunun görüntü ayarlarından kenarlıksız pencere moduna geç.
overlay-exclusive-chip = Özel tam ekran · kenarlıksız pencereye geç
overlay-exclusive-skip = Bir daha gösterme
overlay-exclusive-ok = Tamam
overlay-exclusive-ask-hint = Overlay özel tam ekrandaki bir oyunun üzerinde açılırken sor.

## Settings

settings = Ayarlar
settings-find = Ayarlarda ara
settings-find-none = Eşleşen ayar yok
settings-appearance = Görünüm
settings-sources = Kaynaklar
settings-overlay = Overlay
settings-hotkeys = Kısayol
settings-app = Genel
settings-resources = Depolama
settings-sync = Eşitleme
settings-plugins = Eklentiler
settings-about = Hakkında
sources-account = Hesap
sources-signed-in = Giriş yapıldı
sources-signed-out = Giriş yapılmadı
sources-signed-out-hint = Trainerlar ve haritalar için gerekli.
sources-signing-in = Giriş yapılıyor...
sources-sign-out = Çıkış yap
sources-sign-out-failed = Çıkış yapılamadı, { $why }
sources-off-kept = Kapalıyken trainerları hiçbir oyunda görünmez. Onlarla yaptıkların saklanır.
sources-last-on = En az bir motor açık kalmalıdır
sources-held = Önce oturumu durdur
accent = Vurgu rengi
accent-hint = seçimleri ve etkin kontrolleri vurgular
sidebar = Yan çubuk
sidebar-hint = oyun adının yanında ne görünsün?
sidebar-number = Numara
sidebar-thumbnail = Küçük resim
badges = Rozetler
badges-hint = İki motor açıkken oyunun trainerları
badges-text = Metin
badges-dots = Noktalar
badges-hidden = Gizli
panels = Paneller
panels-hint = harita ve oturum panelleri hilelerin üstünde mi, yanında mı?
panels-top = Üst
panels-side = Yan
banner = Oyun afişi
banner-hint = oyun adının arkasındaki görsel
language = Dil
language-hint = Impulse'un arayüz dili
language-system = Sistem
language-option = { $name } (%{ $percent })
language-override = Özel dosya
language-folder = Klasörü aç
language-folder-tip = Çeviri dosyaları için locales klasörünü aç
language-export = Dışa aktar
language-export-tip = Eksikleri çevirmek için bu dilin dosyasını üzerine yazmadan oluştur
language-reload = Yeniden yükle
language-reload-tip = Çeviri dosyalarını diskten yeniden yükle
close-to-tray = Tepsiye küçült
close-to-tray-hint = Kapat düğmesi Impulse'u gizler. Çıkmak için sistem tepsisi simgesini kullan.
hide-from-capture = Kayıtta gizle
hide-from-capture-hint = ekran görüntüleri, kayıtlar ve yayınlarda Impulse penceresi görünmez
hide-from-capture-inside = yalnızca pencereyi gizler: oyun içi overlay yakalanmaya devam eder
proxy = Proxy
proxy-hint = indirmeler, güncellemeler ve Drive için; boş bırakılırsa sisteminkini kullanır
proxy-placeholder = sunucu:port
proxy-refused = Geçerli bir proxy adresi değil: son kullanılan geçerli kalır
folder-path = klasör yolu
folder-select = Klasörü seç
folder-choices = Bulunan klasörler
settings-sounds = Sesler
sounds-toggle-on = Açma
sounds-toggle-on-hint = hile açıldığında yükselen bir ses
sounds-toggle-off = Kapama
sounds-toggle-off-hint = hile kapandığında alçalan bir ses
sounds-slider = Kaydırıcılar
sounds-slider-hint = kaydırıcıyı sürüklerken her adımda bir tık
sounds-number = Sayılar
sounds-number-hint = değer değiştiğinde bir tık
sounds-button = Düğmeler
sounds-button-hint = hileyi uygulayan düğmeye basınca bir tık
sounds-selection = Seçenekler
sounds-selection-hint = farklı bir seçeneğe geçince çalan ses
sounds-rejected = Hile uygulanmadı
sounds-rejected-hint = trainer bir değişikliği reddettiğinde çalan ses
sounds-listen = Dinle
sounds-choose = Özel ses için bir WAV dosyası seç
sounds-reset = Varsayılan sese dön
sounds-refused = WAV dosyası değil ya da 1 MB'tan büyük
sounds-prompt = Bir WAV dosyası seç

## Look

look-preset = Hazır temalar
look-preset-hint = Bir görünüm yükle veya kaydet
look-preset-default = Varsayılan
look-preset-hud = Acid HUD
look-preset-web = Web
look-preset-winter = Yılbaşı
look-name = Ad
look-save = Kaydet
look-rename = Yeniden adlandır
look-delete = Sil
look-refused-name = Bir ad gir
look-refused-full = Çok fazla kayıtlı görünüm var: birini sil
look-refused-big = Kaydetmek için çok büyük
look-accent-auto = Otomatik
look-mode = Mod
look-mode-hint = Koyu veya açık
look-mode-dark = Koyu
look-mode-light = Açık
look-style = Stil
look-style-hint = Yumuşak ya da HUD tarzı büyük harfler ve çerçeveler
look-style-soft = Yumuşak
look-style-hud = HUD
look-surface = Yüzey
look-surface-hint = Panellerin sayfa üzerinde nasıl duracağı
look-surface-flat = Düz
look-surface-subtle = Hafif
look-surface-glass = Cam
look-stage = Arka plan
look-stage-hint = Her şeyin arkasında ne görüneceği
look-stage-plain = Düz
look-stage-clean = Temiz
look-stage-noisy = Grenli
look-stage-grid = Izgara
look-stage-image = Görsel
look-stage-video = Video
look-stage-snow = Kar
look-media = Dosya
look-media-none = Dosya yok
look-media-choose = Dosya seç
look-blur = Bulanıklık
look-blur-hint = Resmin üzerinde, px cinsinden
look-fps = Maks. FPS
look-fps-hint = Videonun saniyede çizeceği kare sayısı
look-dim = Karartma
look-dim-hint = Sayfa renginin görseli ne kadar örteceği
look-density = Yoğunluk
look-density-hint = Kontrollerin ne kadar yer kaplayacağı
look-density-compact = Kompakt
look-density-comfortable = Rahat
look-density-spacious = Ferah
look-motion = Hareket
look-motion-hint = Arayüzün ne kadar hareketli olacağı
look-motion-none = Yok
look-motion-reduced = Azaltılmış
look-motion-full = Tam
look-speed = Kaydırma hızı
look-speed-hint = Fare tekerleğinin kaydırma mesafesi. %100, Windows'taki ayardır
look-smooth = Akıcı kaydırma
look-smooth-hint = Tam harekette fare tekerleği kayması (0 = kapalı)
look-theme = Tema
look-layout = Düzen
look-color = Renk
look-details = Ayrıntılar
look-advanced = Gelişmiş
look-lightness = Vurgu parlaklığı
look-lightness-hint = Seçilen rengin ne kadar açık olduğu
look-chroma = Vurgu doygunluğu
look-chroma-hint = Rengin ne kadar canlı olduğu
look-hue = Vurgu tonu
look-hue-hint = Renk çarkındaki yeri
look-contrast = Kontrast
look-contrast-hint = Metin ve çizgilerin ne kadar belirgin duracağı
look-ground = Zemin
look-ground-hint = Sayfanın parlaklığı
look-lift = Yükselti
look-lift-hint = Panellerin sayfadan ne kadar ayrılacağı
look-pop-lift = Açılır pencere yükseltisi
look-pop-lift-hint = Menüler ve iletişim kutuları için aynısı
look-tint = Renk tonu
look-tint-hint = Grilerin içindeki vurgu tonu
look-veil = Örtü
look-veil-hint = Arkasındakinin üzerindeki kendi rengi
look-frost = Buzlanma
look-frost-hint = Arkasındaki bulanıklık, px cinsinden
look-pop-veil = Açılır pencere örtüsü
look-pop-veil-hint = Menüler ve iletişim kutuları için aynısı
look-pop-frost = Açılır pencere buzlanması
look-pop-frost-hint = Ve bunların bulanıklığı
look-lens = Mercek
look-lens-hint = Kenarın arkasındaki görüntüyü ne kadar bükeceği
look-radius = Köşe yarıçapı
look-radius-hint = Köşelerin ne kadar yuvarlak olduğu, px cinsinden
look-text = Metin boyutu
look-text-hint = Gövde metni, px cinsinden
look-nose = Ok ucu
look-nose-hint = Açılır pencerenin hedefini gösterir
look-font = Arayüz yazı tipi
look-mono = Eş aralıklı yazı tipi
look-font-default = Varsayılan
look-font-list = Yüklü yazı tipleri
look-colors = Renkler
look-colors-hint = #RRGGBB, türetmek için boş bırak
look-color-page = Sayfa
look-color-text = Metin
look-color-success = Başarı
look-color-warning = Uyarı
look-color-danger = Tehlike
look-color-info = Bilgi
look-color-unset = Türetilen
look-file = Tema dosyası
look-file-hint = JSON olarak görünüm
look-copy = JSON kopyala
look-paste = JSON yapıştır
look-reset = Sıfırla

## Remote

remote = Uzaktan kontrol
remote-open = Impulse'u telefondan kontrol et
remote-switch = Telefon erişimi
remote-hint = Impulse'u aynı ağa bağlı telefonundan kontrol et
remote-map-media = Harita fotoğraflarını paylaş
remote-map-media-hint = eşleşen cihazların kişisel ve paket işaretlerindeki fotoğrafları görmesine izin verir
remote-address = Adres
remote-address-hint = QR kodunu telefonunun kamerasıyla tara. Kod tek kullanımlık ve beş dakikada bir yenilenir.
remote-copy-link = eşleştirme bağlantısını kopyala
remote-failed = kullanılabilir ağ adresi bulunamadı
remote-network = Ağ
remote-network-hint = telefonun bağlı olduğu ağ
remote-network-auto = Otomatik
remote-network-auto-on = Otomatik ({ $network })
remote-network-adapter = { $adapter } · { $address }
remote-network-lost = Şu an bu bilgisayarda yok
remote-network-lost-on = Şu an bu bilgisayarda yok: { $network } üzerinden sunuluyor
remote-devices = Cihazlar
remote-devices-hint = Eşleşen telefonlar ve tarayıcılar. Kaldırdığın cihazın oturumu hemen kapanır.
remote-no-devices = henüz cihaz yok
remote-device = cihaz { $number }
# $client: the app or browser it paired through, by its own name (Chrome, Impulse).
remote-device-via = { $client } · cihaz { $number }
remote-unknown-device = Tarayıcı
remote-revoke = Kaldır
remote-trust = Bağlantı şifrelenmez (HTTP). Bu ağdaki herkes trafiği görebilir. Sadece güvendiğin ağlarda kullan.
remote-blocked = Windows Güvenlik Duvarı telefonları engelliyor
remote-blocked-body = Özel ağlarda Impulse'a izin ver: Windows yönetici izni isteyecek.
remote-allow = Güvenlik duvarında izin ver
remote-allowing = Windows bekleniyor
remote-allow-failed = Güvenlik duvarı kuralı eklenemedi: loga bak.
remote-public = Bu ağ Genel profilinde
remote-public-body = Windows, Genel ağlarda telefonları engeller: güveniyorsan ağı Özel yap.
remote-network-settings = Ağ ayarları
remote-app = Android için Impulse
remote-app-body = Kodu tarar ve ekranı açık tutar
remote-app-get = Uygulamayı edin
remote-tips = Telefon bağlanmazsa
remote-tip-network = Telefon ve bilgisayar aynı ağda olmalı. Mobil veri, misafir Wi-Fi ağı veya VPN kullanma.
remote-tip-firewall = Windows Güvenlik Duvarı, özellikle genel ağlarda, Impulse'u uyarı vermeden engelleyebilir. Ağ profilini Özel yap veya Windows Güvenliği → Güvenlik duvarı ve ağ koruması → Güvenlik duvarı üzerinden bir uygulamaya izin ver yolunu izleyip Impulse'a izin ver.
remote-tip-isolation = Bazı modem ve yönlendiriciler Wi-Fi cihazlarının birbirine bağlanmasını engeller. AP veya istemci izolasyonunu kapat ya da başka bir ağ dene.
remote-tip-tailscale = İki cihazda da Tailscale kuruluysa Ağ altından adresini seç.
remote-note-changed = Liste değişti. Tekrar dene.
remote-note-not-live = Önce oyunu başlat.
remote-note-unsaved = Harita ayarı değişti ama PC kaydedemedi. Tekrar dene.
remote-note-busy = Başka bir oturum açık ya da trainer henüz hazır değil.
remote-start-busy = Başka bir oturum açık.
remote-start-not-installed = Bu bilgisayarda kurulu değil.
remote-start-no-trainer = Trainer henüz yüklenmedi.
remote-start-not-running = Önce oyunu bilgisayarda başlat.
remote-run-ended = Oturum durdu: { $why }. Oyun yeniden başlatılana kadar hileler açık kalabilir.

## Plugins

plugins-install = Kur
plugins-install-hint = manifest.json içeren bir klasör ya da .zip dosyası seç. Kurmadan önce erişim izinlerini onayla.
# outdated, English now: Choose a folder
plugins-folder = Klasör
# outdated, English now: Choose a .zip
plugins-zip = ZIP
plugins-pick-folder = Eklentinin klasörünü seç
plugins-pick-zip = Eklentinin .zip dosyasını seç
# plugins-safe = Plugins are off for this start
# plugins-access = Permissions
# plugins-items = Contributions
# plugins-upgrade = Made for another version of Impulse
# plugins-upgrade-hint = Install it again to get one that works here. Your settings stay.
# outdated, English now: No plugins yet
plugins-none = kurulu eklenti yok
plugins-approve-title = { $name } { $version } kurulsun mu?
plugins-replaces = { $version } sürümünün yerini alır
plugins-hosts = Veri kaynakları
plugins-links = Açabildiği siteler
plugins-no-hosts = yok
plugins-new = Yeni
# outdated, English now: Check the requested access. A plugin can send data it reads to the listed hosts. Install only plugins you trust.
plugins-sandbox = Eklenti yalıtılmış bir ortamda çalışır ve yalnızca listedeki adreslere erişebilir. Sadece güvendiğin eklentileri kur.
plugins-approve = Onayla
plugins-cancel = İptal
plugins-version = sürüm { $version } · { $size }
plugins-remove = Kaldır
# plugins-storage = Saved data: { $size }. Disable the plugin to clear its data.
# plugins-clear-storage = Clear
# plugins-first = Move to front
plugins-value = değer
# plugins-progress = Progress
# A part and the plugin that adds it: "Try counter, from Boss timers".
# plugins-from = { $part }, from { $plugin }
# The head over what plugins add to a menu or a search.
# plugins-group = From plugins
# plugins-part-menu = { $part }: what adds it, move, turn off
# The head over a plugin's name: this part is added by it.
# plugins-part-by = Added by
# plugins-part-late = It did not answer in time
# plugins-part-failed = It ran into an error
# plugins-part-at = At { $time }.
# plugins-part-at-own = At { $time }. Impulse's own card can stand in.
# plugins-part-old = These numbers are from { $time }
# plugins-part-old-late = The last try to refresh them ran past its time.
# plugins-part-old-failed = The last try to refresh them failed.
# plugins-part-refused = { $plugin } could not do that now
# plugins-try-again = Try again
# plugins-use-own = Use Impulse's own
# plugins-see-why = See why
# plugins-turn-off = Turn off
# plugins-move-up = Move { $name } up
# plugins-move-down = Move { $name } down

## Resources

media-pictures = Görseller
media-pictures-hint = oyun görselleri ve harita işaretlerindeki resimler
media-tiles = Harita parçaları
media-tiles-hint = açtığın haritaların zemin görselleri
media-videos = Videolar
media-videos-hint = harita işaretlerindeki videolar
resources-reading = Boyut hesaplanıyor...
resources-in-use = Disk kullanımı
resources-in-use-hint = Impulse'un bu bilgisayarda sakladığı tüm veriler
resources-clear = Temizle
resources-on-restart = Sonraki açılışta
resources-clears-on-restart = Sonraki açılışta silinir
resources-clear-caches = Önbelleği temizle
resources-clear-caches-hint = aşağıda listelenen veriler silinmez
resources-clear-all = Hepsini temizle
resources-limit = Medya sınırı
resources-limit-hint = Sınır aşılırsa en uzun süredir kullanılmayan medya dosyaları silinir.
resources-limit-500m = 500 MB
resources-limit-1g = 1 GB
resources-limit-2g = 2 GB
resources-limit-5g = 5 GB
resources-limit-10g = 10 GB
resources-limit-none = Yok
resources-kept = Saklanan
resources-progress = Harita ilerlemesi
resources-progress-hint = bulunan işaretler ve kendi işaretlerin
resources-synced = eşitlendi
resources-hotkeys = Kısayollar
resources-hotkeys-hint = atadığın tuşlar
resources-logs = Loglar
resources-logs-hint = en fazla iki dosya, Log panelinde görüntülenir
resources-reset = Sıfırla
resources-reset-title = Kısayolları sıfırla
resources-reset-ask = Atadığın tüm tuşlar trainerın kendi varsayılanına döner.
resources-data-folder = Veri klasörü
resources-open = Aç
resources-map-delete = Sil
resources-map-shown = Ekranda
resources-delete-title = Bu haritanın verileri silinsin mi?
resources-delete-ask = { $name }: buldukların, işaretlerin, grupların ve paketlerin bu bilgisayardan silinir.
resources-unused = Kullanılmayan resimler ve klipler
resources-unused-hint = hiçbir işaret bunlara bağlı değil
resources-clean-up = Temizle
resources-bytes = { $size } B
resources-kilobytes = { $size } KB
resources-megabytes = { $size } MB
resources-gigabytes = { $size } GB
resources-terabytes = { $size } TB
uninstall-title = Impulse'u kaldır
uninstall-hint = uygulama ve bu bilgisayarda sakladığı her şey
uninstall = Kaldır
uninstall-body = Impulse kapanır ve bu bilgisayarda sakladığı her şeyle birlikte kendini kaldırır. Bu işlem geri alınamaz.
uninstall-data = Haritaların, kısayolların, ayarların, oturumların ve indirmelerin
uninstall-app = Uygulama
uninstall-rule = Uzaktan kontrolün güvenlik duvarı kuralını kaldır
uninstall-rule-hint = Windows senden izin ister.
uninstall-drive = Google Drive'daki kopyayı sil
uninstall-drive-hint = Eşitleme diğer bilgisayarlarında da durur. Orada zaten olanlar kalır.
uninstall-stays = Oyunlarına, kayıtlarına ve Wand'a dokunulmaz.
uninstall-step-copy = Hazırlanıyor...
uninstall-step-rule = Windows bekleniyor...
uninstall-step-drive = Google Drive temizleniyor...
uninstall-denied = Windows, Impulse'un kendi dosyasını kaldırmasına izin vermiyor. Impulse'u yönetici olarak başlat ve yeniden dene.
uninstall-failed = Impulse kaldırma işlemini başlatamadı. Bu bilgisayardan hiçbir şey kaldırılmadı.
uninstall-rule-declined = Güvenlik duvarı kuralı için iznin gerekiyor. Yeniden dene ya da kalması için işaretini kaldır.
uninstall-rule-failed = Güvenlik duvarı kuralı kaldırılamadı. Kalması için işaretini kaldır.
uninstall-drive-failed = Google Drive tamamen temizlenemedi. Yeniden dene ya da geri kalanı bırakmak için işaretini kaldır.
uninstall-in-use = Impulse'un bir dosyası hâlâ kullanılıyor. Onunla oynadığın oyunları kapat ve Yeniden Dene'ye bas. İptal, geri kalanı olduğu yerde bırakır.

## Log

log-title = Log
log-error = Hata
log-warn = Uyarı
log-info = Bilgi
log-debug = Debug
log-filter = logda ara
log-follow = Takip et
log-copy-all = Hepsini kopyala
log-copy = { $count } kaydı kopyala
log-copied = Kopyalandı
log-clear = Temizle
log-folder = Klasör
log-detail-empty = Kaydın tamamını görmek için bir satıra tıkla

## About

about-version = Sürüm { $version }
about-tagline = Ücretsiz ve açık kaynak
about-intro = Impulse'u tek kişi, boş zamanında geliştiriyor. Ücretsiz ve açık kaynak. Bir yıldız, bir hata bildirimi ya da bir kahve onu ayakta tutuyor.
about-github = GitHub
about-github-hint = kodu oku, sürümleri takip et ve başkaları da bulsun diye bir yıldız bırak.
about-star = Yıldız
about-discord = Discord
about-discord-hint = soru sor, bir oyun ya da özellik iste, diğer kullanıcılarla sohbet et.
about-join = Katıl
about-bug = Hata mı buldun?
about-bug-hint = ne olduğunu ve ne beklediğini yazan bir issue aç. Durum çubuğundaki Log işe yarar.
about-report = Bildir
about-support = Impulse'u destekle
about-support-hint = ücretsiz ve açık kaynak; bir kahve her güncellemeye giden zamanın karşılığı olur.
about-coffee = Kahve ısmarla
about-contact = İletişim
about-contact-hint = diğer her şey ya da özel bir konu için: { $address }
about-email = E-posta

## Updates

update-title = Güncellemeler
update-state-idle = sürüm { $version }
update-state-current = en son sürümdesin, { $version }
update-state-checking = güncellemeler aranıyor...
update-state-available = { $version } sürümü hazır
update-state-available-unreached = { $version } sürümü hazır, ancak sürüm listesine ulaşılamadı
update-state-downloading = { $version } indiriliyor...
update-state-ready = { $version } hazır: kurmak için Impulse'u yeniden başlat
update-state-permission = { $version } hazır. Şimdi yeniden başlat'a bas, Windows kurmak için senden izin ister.
update-check-failed = sürüm listesine ulaşılamadı
update-install-failed = güncelleme kurulamadı
update-check = Şimdi denetle
update-changelog = Değişiklikler
update-channel = Güncelleme kanalı
update-channel-hint = ön sürümler daha erken gelir ve kararsız olabilir; kararlı kanala dönmek asla eski sürüme düşürmez
update-channel-stable = Kararlı
update-channel-pre = Ön sürüm
update-auto = Güncellemeleri denetle
update-auto-hint = açılışta ve birkaç saatte bir; yalnızca sürüm listesi istenir, hakkında hiçbir şey gönderilmez
update-title-available = Güncelleme var
update-title-new = { $version } sürümünde yeniler
update-from-to = { $current } sürümünden { $latest } sürümüne
update-later = Sonra
update-restart = Şimdi yeniden başlat
update-close = Kapat
update-busy = bir trainer çalışıyor: güncelleme Impulse'tan çıkınca kurulur
update-at-quit = güncelleme Impulse'tan çıkınca kurulur
update-no-notes = sürüm notu yok
update-chip-available = Güncelle { $version }
update-chip-downloading = İndiriliyor...
update-ask-title = { $version } sürümüne güncellemek için yeniden başlatılsın mı?
update-ask = Aksi halde güncelleme Impulse'tan çıkınca kurulur.
update-ask-permission = Impulse'un bulunduğu klasörü yalnızca bir yönetici değiştirebilir, bu yüzden Windows senden izin ister. Impulse.exe'yi başka bir klasöre taşı, güncellemeler kendiliğinden kurulsun.
update-changelog-hint = her sürümde neyin değiştiği
update-open = Aç

## Help

help = Yardım
help-filter = yardımda ara
help-tour = Tur
help-no-match = Eşleşen sonuç yok: Discord'da sor
tour-next = İleri
tour-done = Bitti
tour-back = Geri
tour-skip = Adımı atla
tour-exit = Turu bitir
tour-missing = Şu an ekranda değil: bu adımı atla ya da turu bitir.
tour-onboarding-title = Başlangıç
tour-onboarding-keywords = başlangıç ilk temel genel bakış tur hoş geldin
tour-onboarding-search = Trainerı olan herhangi bir oyunu burada bul ya da her yerden Ctrl K tuşlarına bas.
tour-onboarding-search-own = Oyunlarını burada bul ya da her yerden Ctrl K tuşlarına bas.
tour-onboarding-add = Listede bir oyun eksik mi? .exe dosyasını seçerek buradan ekle.
tour-onboarding-links = Haberleri takip etmek için Discord sunucumuza katıl, hataları GitHub'da bildir veya sponsor olarak Impulse'u destekle.
tour-onboarding-log = Bir şeyler ters mi gitti? Buradaki log nedenini gösterir. Hata bildirirken lütfen onu da ekle.
tour-onboarding-hotkey = Atamak için bir kısayol tuşuna tıkla. Klavye simgesi diğer atamaları açar.
tour-onboarding-hotkeys = Kısayollar oyun çalışırken işler. Seçenekler için bir kısayol tuşuna sağ tıkla.
tour-onboarding-settings = Overlay, kısayollar, sesler, dil ve Impulse'un görünümünü ayarlamak için Ayarlar'ı aç.
tour-onboarding-remote = Hilelerini telefonundan ya da Steam arayüzündeki web tarayıcısından kontrol et.
tour-onboarding-help = Takıldın mı? Turlar ve yanıtlar burada; F1 tuşuyla da açabilirsin.
tour-map-title = Harita
tour-map-view = Haritada nelerin görüneceğini buradan seç ya da ayarladığın filtreleri görünüm olarak kaydedip tek tıkla geri dön. Paketler de kendi görünümlerini getirebilir.
tour-map-menus = Yalnızca o grubu göstermek, tüm işaretlerini bulundu işaretlemek ya da kendi oluşturduğun bir grubu düzenlemek için bir satıra sağ tıkla. Kendi işaretini eklemek veya trainer destekliyorsa oraya ışınlanmak için haritaya sağ tıkla.
tour-map-pins = Harita işaretleri doğrudan oyunun içinde de görünebilir. Ayarlarını bu düğmeyle ya da Ctrl P ile açabilirsin.
tour-map-pins-on = Buradan aç. Ardından görünüş ve mesafe ayarları da bu panelde görünür.
tour-map-layers = Haritanın stilini değiştir ve üzerinde nelerin görüneceğini seç.
tour-map-more = Bulunduğun yere işaret ekleme, paketler ve harita kısayolları bu menüdedir. Devam etmek için menüyü aç.
tour-map-pin-here = Oyun çalışırken bulunduğun yere işaret bırakabilir, istersen ekran görüntüsü de ekleyebilirsin. İkisinin de oyun içinde çalışan kısayolları vardır.
tour-map-packs = Harita güncel değil mi ya da küçük ayrıntılar mı eksik? Başka bir oyuncunun paketi kendi işaretlerini ekler, oyundan kalkmış olanları gizler ve yeri değişenleri taşır. Buradan bir paket içe aktarabilir ya da paylaşmak için kendininkini dışa aktarabilirsin. Bir paketi istediğin zaman kapatabilirsin; kendi işaretlerin olduğu gibi kalır.
tour-map-again = Bu tura istediğin zaman buradan yeniden başlayabilirsin.

## Wand

wand-store-maps = Haritalar
wand-store-maps-hint = işaretler, bölgeler ve simgeler
wand-store-catalog = Katalog
wand-store-catalog-hint = oyunlar ve hesap adın
wand-store-trainers = Trainerlar
wand-store-trainers-hint = hile listeleri
wand-store-trainer-files = Trainer dosyaları
wand-store-trainer-files-hint = CDN'den trainer DLL'leri
wand-store-browser = Tarayıcı
wand-store-browser-hint = WebView2 önbelleği
wand-engine = Wand trainerları
wand-mod-broken = Bu hile bu trainer için bozuk olarak işaretlenmiş.
wand-engine-hint = Wand kataloğundaki trainerlar, Wand çalışma zamanıyla çalışır. Wand hesabını ve bileşenlerini gerektirir.
wand-engine-tag = Wand
wand-engine-about = Binlerce oyun için Wand kataloğundan trainerlar: sürüm notları, oyun sürümü kontrolü ve konumunu gösteren haritalar.
wand-engine-needs-account = Wand hesabın
wand-engine-needs-parts = İndir'e bastığında indirilen Wand bileşenleri
wand-folder = Wand klasörü
wand-folder-hint = Impulse trainer dosyalarını bu klasörden alır
wand-folder-empty = bu klasörde Wand trainer dosyası yok
wand-folder-unset = Wand'ın trainer dosyaları eksik
wand-folder-real = Kurulu Wand
wand-folder-ours = Impulse'un kendi kopyası
wand-part-files = Trainer dosyaları
wand-part-files-site = Ya da Wand'ı kendi sitesinden kur
wand-part-files-about = Wand'ın trainerları çalıştıran dosyaları, yaklaşık 70 MB
wand-part-files-real = Kendini güncelleyen kurulu Wand'dan okunur
wand-part-files-ours = Impulse saklar ve günceller
wand-part-browser = WebView2 Runtime
wand-part-browser-about = Giriş yapmak için Microsoft'un tarayıcısı, yaklaşık 300 MB
tables-name = Hile tabloları
tables-kind = Cheat Engine tablosu
tables-kind-about = Tablo, oyuncuların paylaştığı bir .CT dosyasıdır. Kendi Cheat Engine uygulaman tarafından arka planda çalıştırılır; her oyun sürümüne uymayabilir.
tables-kind-off = Kapatıldığında oyunun kodu eski haline döner, bir hilenin yazdığı değerler değil
tables-engine = CE tabloları
tables-engine-hint = İçe aktardığın veya eklentilerin getirdiği tablolar, kendi Cheat Engine uygulamanla arka planda çalışır. Cheat Engine kurulu olmalıdır.
tables-engine-tag = CE
tables-engine-about = Katalogda olmayan oyunlar veya daha iyi trainerlar için oyuncuların paylaştığı tablolar (.CT dosyaları). Kendi Cheat Engine uygulamanla arka planda çalışır.
tables-engine-needs-install = Senin kurduğun Cheat Engine
tables-engine-needs-tables = indirdiğin tablolar veya bunları getiren bir eklenti
tables-folder = Cheat Engine klasörü
tables-folder-hint = hile tabloları için Cheat Engine'in kopyalanacağı yer
tables-folder-empty = bu klasörde Cheat Engine yok
tables-folder-ours = bu Impulse'un kendi kopyası, asıl Cheat Engine kurulumunu seç
tables-folder-old = Cheat Engine { $version } çok eski, tablolar için { $oldest } veya daha yenisi gerekli
tables-part-about = hile tablolarını çalıştırır, yaklaşık 90 MB
tables-part-site = Geliştiricisinin sitesinden indir
tables-read-failed = Cheat Engine bu tabloyu okuyamadı
tables-start-failed = Cheat Engine başlamadı
tables-get-changed = indirilen yükleyici, Impulse'un bildiği Cheat Engine yükleyicisi değil
tables-get-unfinished = Cheat Engine yükleyicisi tamamlanmadı
tables-not-a-table = bir Cheat Engine tablosu değil
tables-step-checked = Dosya kontrol edildi
tables-step-checked-detail = bir Cheat Engine tablosu, { $count } kayıt
tables-step-copying = Impulse için Cheat Engine kopyalanıyor
tables-step-copying-detail = bir kez, yalnızca ilk seferde
tables-step-reading = Tablo okunuyor
tables-step-reading-detail = yaklaşık bir saniye
tables-taken = Bu dosya zaten { $name } tablosu
tables-changed = Dosya kontrol edildikten sonra bu tablo değişti
tables-ce-closed = Cheat Engine kapandı
tables-set-refused = Tablo bu oyun sürümüne uymuyor olabilir
tables-unreached = Henüz ulaşılmadı: oynamaya devam edip tekrar dene
tables-text-long = { $count ->
    [one] En fazla 1 karakter
   *[other] En fazla { $count } karakter
}
tables-bytes-long = { $count ->
    [one] En fazla 1 bayt
   *[other] En fazla { $count } bayt
}
tables-bytes-bad = Hex bayt, ör. 90 90 ??
tables-ungrouped = Genel
tables-freeze = Dondur
tables-unsupported-lua = Lua
tables-unsupported-other = başka bir tür
tables-lua-about = { $count ->
    [one] { $name } tablosunda 1 kayıt Lua çalıştırıyor
   *[other] { $name } tablosunda { $count } kayıt Lua çalıştırıyor
}. Lua bu bilgisayarda senin yapabileceğin her şeyi yapabilir. Bu tabloya yalnızca geldiği yere güveniyorsan güven.
tables-lua-about-start = { $count ->
    [0] { $name } başlarken Lua çalıştırıyor
    [one] { $name } başlarken Lua çalıştırıyor; ayrıca bir kayıt da Lua çalıştırıyor
   *[other] { $name } başlarken Lua çalıştırıyor; ayrıca { $count } kayıt da Lua çalıştırıyor
}. Lua bu bilgisayarda senin yapabileceğin her şeyi yapabilir. Bu tabloya yalnızca geldiği yere güveniyorsan güven.
tables-trust-changed = Bu tablo bu arada değişti
wand-files-unsigned = indirilen bir dosya WeMod tarafından imzalanmamış
wand-files-in-use = kullanımda, önce trainerı durdur
wand-browser-unfinished = WebView2 yükleyicisi tamamlanmadı
wand-category-challenge = Zorluk
wand-category-enemies = Düşmanlar
wand-category-game = Oyun
wand-category-inventory = Envanter
wand-category-physics = Fizik
wand-category-player = Oyuncu
wand-category-stats = Değerler
wand-category-teleport = Işınlanma
wand-category-vehicles = Araçlar
wand-category-weapons = Silahlar
wand-signed-out = Wand oturumun sona erdi: yeniden giriş yap
wand-not-installed = Wand hesabına giriş yapmadın
wand-login-refused = hatalı e-posta, kullanıcı adı veya şifre
wand-login-unchecked = güvenlik doğrulaması kabul edilmedi, tekrar dene
wand-login-unfinished = güvenlik doğrulaması tamamlanmadı, tekrar dene
wand-form-google = Google ile açılan bir hesabın henüz şifresi yoktur: belirlemek için şifreni sıfırla.
wand-form-wine = Ya da Wand'a giriş yapılmış bir Windows bilgisayardan %APPDATA%\wemod klasörünü ~/.local/share/impulse/Roaming/wemod konumuna kopyalayıp yeniden başlat.
wand-probe-failed = Wand bağlantı testi de başarısız oldu. Bağlantını ve VPN veya proxy ayarlarını kontrol et
wand-probe-ok = Wand bağlantı testi başarılı oldu, ancak API isteği bilinmeyen bir nedenle başarısız oldu
wand-proxy-missing = Wand klasöründe GameLauncher.exe yok, Wand'ı güncelle ya da geçerli klasörünü ayarla
wand-proxy-failed = oyun hile koruması olmadan başlayacak şekilde hazırlanamadı
wand-proxy-restart = oyunun hile koruması çalışıyor: oyunu kapat ve trainer ile başlat
wand-service-silent = Wand hizmeti yanıt vermedi, Wand'ı güncelle ya da geçerli klasörünü ayarla
wand-service-blocked = Bu bilgisayardaki bir şey yerel bağlantıları engelliyor. Antivirüs, VPN veya AdGuard ayarlarını kontrol et
wand-service-taken = Oyunda başka bir trainer hâlâ çalışıyor: oyunu yeniden başlat, sonra tekrar dene
wand-activate-unsupported = bu trainer Wand'ın kendi yükleme yöntemini gerektiriyor, bu henüz desteklenmiyor
wand-trainer-file-missing = trainer dosyası bulunamadı (404): oyunu yeniden aç ya da trainer'ı bir kez Wand'da çalıştır

## Panel

panel-drawer-close = Kapat
panel-enter-fullscreen = Tam ekrana geç
panel-exit-fullscreen = Tam ekrandan çık
panel-search-clear = Aramayı temizle
panel-link-open = Çevrimiçi
panel-link-connecting = Bağlanıyor
panel-link-lost = Çevrimdışı
panel-connection-title = Bağlantı
panel-connection-pairing = Başka bir cihazı eşleştirmek için Impulse'un üst çubuğundaki telefon simgesine tıkla. QR kodunu eşleştireceğin cihazla tara.
panel-connection-follows = Dil ve tema Impulse ile aynıdır.
panel-connection-address = Bilgisayar
panel-connection-link = Bağlantı
panel-connection-since = Başlangıç
panel-link-lost-body = Bağlantı koptu. Impulse yeniden yanıt verene kadar hileler bekler.
panel-placeholder-refused = Cihaz eşleştirilemedi
panel-placeholder-refused-body = Kod kullanılmış, süresi dolmuş ya da çok fazla denenmiş. Impulse'taki QR kodunu yeniden tara.
panel-placeholder-outdated = Sayfayı yenile
panel-placeholder-outdated-body = Impulse güncellendi. Devam etmek için bu sayfayı yenile.
panel-placeholder-reload = Yenile
panel-placeholder-offline = Bağlantı yok
panel-offline-step-1 = Bilgisayarında Impulse'u aç.
panel-offline-step-2 = Başlık çubuğundaki telefon düğmesine tıkla.
panel-offline-step-3 = Telefon erişimini aç ve QR kodunu tara.
panel-offline-step-4 = Bu cihazı aynı ağda tut.
panel-placeholder-connecting = Impulse'a bağlanıyor
panel-placeholder-pick = Bir oyun seç
panel-placeholder-pick-body = Açık oyun yok. Kütüphaneyi açıp birini seç.
panel-placeholder-browse = Kütüphaneyi aç
panel-library-title = Kütüphane
panel-library-count = { $count ->
    [one] { $count } oyun
   *[other] { $count } oyun
}
panel-library-search = Oyun ara
panel-library-playing = Aktif oyun
panel-library-favorites = Favoriler
panel-library-all = Tüm oyunlar
panel-library-live = Aktif
panel-library-no-match = “{ $query }” ile eşleşen oyun yok
panel-library-empty = Kütüphane boş.
panel-game-start = Oyunu ve trainerı başlat
panel-game-stop = Trainerı durdur
panel-game-favorite = Favorilere ekle
panel-game-unfavorite = Favorilerden kaldır
panel-run-idle = Trainer kapalı
panel-run-starting = Başlatılıyor
panel-run-live = Trainer açık
panel-run-stopping = Trainer kapanıyor
panel-run-failed = Başarısız
panel-run-start = Başlat
panel-run-attach = Bağla
panel-run-stop = Durdur
panel-session = Oturum
panel-session-on = { $on }/{ $toggles } açık
panel-sheet-none = Henüz trainer yok
panel-sheet-none-body = Bu oyun için henüz trainer yok. Çıktığında kütüphanende görürsün.
panel-sheet-pending = Hile listesi yükleniyor
panel-sheet-failed = Hile listesi indirilemedi
panel-sheet-search = Hile ara
panel-sheet-start-first = Hileleri kullanmak için oyunu başlat.
panel-sheet-no-match = “{ $query }” ile eşleşen hile yok
panel-sheet-refused = { $count ->
    [one] 1 hile uygulanamadı: trainer bu oyun sürümüne uymuyor olabilir
   *[other] { $count } hile uygulanamadı: trainer bu oyun sürümüne uymuyor olabilir
}
panel-sheet-refused-body = Bu oturum için aşağıda işaretlendiler.
panel-sheet-matches = { $count ->
    [one] { $count } sonuç
   *[other] { $count } sonuç
}
panel-section-mods = { $count ->
    [one] { $count } hile
   *[other] { $count } hile
}
panel-section-unsupported = { $count } desteklenmiyor: { $kinds }
panel-section-unsupported-found = { $count } desteklenmiyor
panel-cheat-pin = Sabitle: { $name }
panel-cheat-unpin = Sabitlemeyi kaldır: { $name }
panel-cheat-keys = Kısayollar: { $keys }
panel-cheat-collections = Koleksiyonlar: { $names }
panel-off = Kapalı
panel-on = Açık
panel-cheat-waits = Önce { $name } açılmalı
panel-cheat-unsupported = Desteklenmiyor
panel-cheat-refused = Uygulanmadı
panel-cheat-sent = Gönderilen: { $value }
panel-cheat-game = Oyun { $value }
panel-actions-reset = Sıfırla
panel-collections-all = Tümü
panel-collections-activate = Aç
panel-collections-off = Kapat
panel-collections-empty = Henüz hile yok
panel-reset-title = Tüm hileler kapatılsın mı?
panel-reset-body = Tüm hileler şimdi kapanır. Sabitlemeler ve koleksiyonlar kalır.
panel-cancel = İptal
panel-control-press = Uygula
panel-control-apply = Uygula
panel-control-add = Ekle
panel-control-choose = Seç…
panel-control-send = Gönder
panel-control-value-placeholder = değer
panel-control-text-placeholder = metin
panel-control-bytes-placeholder = hex bayt
panel-control-staged = Uygulanmadı
panel-control-value = { $name }: değer
panel-control-decrease = { $name } değerini azalt
panel-control-increase = { $name } değerini artır
panel-control-no-options = Seçenek yok
panel-notes = Notlar
panel-note-dismiss = Kapat
panel-scan = QR kodu tara
panel-map = Harita
panel-map-loading = Harita yükleniyor
panel-map-failed = Harita yüklenemedi
panel-map-retry = Tekrar dene
panel-map-missing = Bazı harita parçaları eksik
panel-map-browse = Yerler
panel-map-search = Yer ve grup ara
panel-map-search-in = Bu grupta ara
panel-map-view = Görünüm
panel-map-view-count = { $view } ({ $count })
panel-map-built-in = Yerleşik
panel-map-my-views = Görünümlerim
panel-map-everything = Tümü
panel-map-nothing = Hiçbiri
panel-map-custom = Özel
panel-map-unlisted = Kayıtlı görünüm
panel-map-changed = Değiştirildi
panel-map-found = Bulundu
panel-map-unfound = Bulunmayan
panel-map-found-in = Bulundu · { $group }
panel-map-progress = { $done } / { $total } · %{ $percent }
panel-map-on-map = Haritada
panel-map-show-only = Yalnızca bunu göster
panel-map-teleportable = Yalnızca ışınlanabilirler
panel-map-my-pins = İşaretlerim
panel-map-pack-pins = Paket işaretleri
panel-map-manage = Gizli ve boş grupları göster
panel-map-matches = Yalnızca eşleşen grupları göster
panel-map-layers = Katmanlar
panel-map-style = Harita stili
panel-map-labels = Yer adları
panel-map-regions = Bölgeler
panel-map-clusters = Yakın işaretleri grupla
panel-map-groups = Gruplar
panel-map-empty = Eşleşen yer yok
panel-map-zoom-in = Yakınlaştır
panel-map-zoom-out = Uzaklaştır
panel-map-tilt = Eğim
panel-map-fit = Görünümü sıfırla
panel-map-card-failed = Ayrıntılar yüklenemedi
panel-map-photo = Fotoğraf
panel-map-photo-failed = Bu fotoğraf yüklenemedi
panel-map-mine = İşaretim
panel-map-above = Yerin üstünde
panel-map-below = Yerin altında
panel-map-stack = Buradaki yerler
panel-map-next = Sonraki
panel-map-previous = Önceki
panel-map-track = Takip et
panel-map-stop = Durdur
panel-map-follow = Oyuncuyu takip et
panel-map-unfollow = Takibi bırak
panel-map-teleport = Işınlan
panel-map-teleport-confirm = { $name } konumuna ışınlanılsın mı?
panel-map-start = Trainer çalışmıyor
panel-map-teleport-done = Işınlanıldı
panel-map-no-fix = Oyuncu konumu bekleniyor
panel-map-no-height = Oyuncu yüksekliği alınamıyor
panel-map-refused = İşlem başarısız. PC'deki haritayı kontrol et.

## Android app

android-pair-title = Bilgisayarınla eşleştir
android-pair-body = Bilgisayarındaki Impulse'un başlık çubuğunda bulunan telefon düğmesine tıkla ve QR kodunu tara.
android-scan = QR kodu tara
android-scan-prompt = Kamerayı Impulse'taki QR koda tut
android-scan-wrong = Bu bir Impulse QR kodu değil
android-connecting = Impulse'a bağlanılıyor
android-unreachable-title = Impulse'a ulaşılamıyor
android-unreachable-body = Aynı ağda Impulse'un açık ve telefon erişiminin etkin olduğundan emin ol.
android-retry = Tekrar dene
android-camera-off-title = Kamera erişimi yok
android-camera-off-body = QR kodu taramak için ayarlardan kameraya izin ver.
android-network-off-title = Yerel ağ erişimi yok
android-network-off-body = Bilgisayarına ulaşmak için ayarlardan yakındaki cihazlara izin ver.
android-settings = Ayarları aç
android-webview-old-title = Android System WebView'ı güncelle
android-webview-old-body = Bu sürüm paneli göstermek için çok eski.
android-update = Güncelle
android-app-update = Uygulamanın yeni sürümü çıktı
android-app-update-failed = Güncelleme başarısız oldu
android-close = Kapat

## SYNC
sync-title = Haritaların her bilgisayarda aynı kalsın
sync-intro = Google ile bir kez giriş yap. Bulduğun ve eklediğin işaretler, Impulse kurulu her bilgisayara seninle gelir.
sync-connect = Google Drive'ı bağla
sync-reconnect = Yeniden bağla
sync-waiting = Giriş işlemini tarayıcında tamamla.
sync-open-again = Tarayıcıyı tekrar aç
sync-cancel = İptal
sync-refused = Bağlantı kurulmadı.
sync-not-connected = Giriş yapılamadı. Tekrar dene.
sync-unreachable = Google Drive'a ulaşılamadı.
sync-note-folder = Drive'ında yalnızca Impulse'un kendi gizli klasörüne erişilir. Diğer dosyalarına erişilmez.
sync-note-newest = Her işaret için en güncel değişiklik geçerli olur, sana sorulmaz.
sync-note-disconnect = İstediğin zaman bağlantıyı kesebilirsin. Eşitlenen veriler bu bilgisayarda kalır.
sync-kept = Eşitlenenler
sync-kind-maps = Harita ilerlemesi ve işaretler
sync-kind-maps-hint = bulunan işaretler, kendi işaretlerin, gruplar, simgeler
sync-kind-files = Resimler ve klipler
sync-kind-files-hint = işaretlerindeki medya dosyaları
sync-kind-keys = Kısayollar
sync-kind-keys-hint = uygulamanın ve her trainerın tuşları
sync-connected = Google Drive bağlı
sync-disconnect = Bağlantıyı kes
sync-state-synced = Eşitlendi
sync-state-synced-now = Az önce eşitlendi
sync-state-synced-minutes = { $n } dk önce eşitlendi
sync-state-synced-hours = { $n } sa önce eşitlendi
sync-state-syncing = Eşitleniyor
sync-state-unchecked = Henüz eşitlenmedi
sync-state-offline = Çevrimdışı
sync-state-signed-out = Yeniden giriş yap
sync-state-full = Google Drive dolu
sync-state-failed = Son eşitleme başarısız
sync-about-synced = birkaç dakikada bir ve değişiklik yaptığında kontrol eder
sync-about-manual = otomatik eşitleme kapalı
sync-about-checking = Google Drive kontrol ediliyor
sync-about-progress = harita { $done } / { $of }
sync-about-files = resimler ve klipler, { $done } / { $of }
sync-about-writing = Google Drive'a kaydediliyor
sync-about-offline = ağ bağlantısı gelene kadar değişiklikler burada bekler
sync-about-offline-manual = ağ bağlantısı gelince Şimdi eşitle'ye bas
sync-about-failed = birkaç dakika içinde tekrar denenecek
sync-about-failed-manual = tekrar denemek için Şimdi eşitle'ye bas
sync-about-unchecked = buradaki değişiklikleri göndermek için Şimdi eşitle'ye bas
sync-about-pending = ilk kontrol henüz çalışmadı
sync-signed-out-title = Google kayıtlı oturumu artık kabul etmiyor.
sync-signed-out-hint = Hiçbir şey kaybolmadı: değişiklikler bu bilgisayarda bekliyor.
sync-full-title = Google Drive dolu.
sync-full-hint = Yer açılana kadar hiçbir şey eşitlenmez.
sync-files-full-hint = Resimler ve klipler yer açılmasını bekler. İlerleme ve işaretler eşitlenmeye devam eder.
sync-now = Şimdi eşitle
sync-in-drive = Google Drive'da
sync-in-drive-hint = Impulse'un orada tuttuğu her şey
sync-in-drive-of = Impulse'un orada tuttuğu her şey ({ $size } alandan)
sync-auto = Otomatik eşitle
sync-auto-hint = değişiklikte, açılışta ve birkaç dakikada bir
sync-stays = Her bilgisayarda ayrı kalır: kamera ve görünüm, kurulumlar, pencere.
sync-privacy = Gizlilik politikası

## Table search

# your-tables-find = Find tables
# your-tables-get-finder = Get a plugin that finds them
# your-tables-none-hint = { $about } A plugin can look for one on the sites players use.
# discovery-hint = { $count ->
#     [one] The name goes to the site below, through { $plugin }. Nothing else does.
#    *[other] The name goes to the { $count } sites below, through { $plugin }. Nothing else does.
# }
# discovery-query = Name of the game
# discovery-col-table = Table
# discovery-col-version = For version
# discovery-col-date = Date
# discovery-col-site = Site
# discovery-site-found = { $count ->
#     [one] { $count } found
#    *[other] { $count } found
# }
# discovery-site-none = Nothing there
# discovery-site-wait = { $minutes ->
#     [one] Busy, again in { $minutes } minute
#    *[other] Busy, again in { $minutes } minutes
# }
# discovery-site-closed = Lets no programs in
# discovery-site-open = Open
# discovery-unchecked = Impulse does not check what a table does. Your Cheat Engine runs its scripts.
# discovery-add = Add
# discovery-added = Added
# discovery-in-library = { $file } is in your tables
# discovery-use = Use it for { $game }
# discovery-search = Search
# discovery-long = Sites often use a shorter name. Try { $name }, or import a file you have.
# discovery-loading = Looking for tables…
# discovery-downloading = Downloading table…
# discovery-empty = No site has a table under this name
# discovery-unavailable = Enable the tables engine to import a table.

# plugins-draft = Draft
# plugins-draft-hint = Runs a plugin from your folder and reloads it on every save, for this session only. You approve its access first.
# plugins-watch = Watch a folder
# plugins-digest = Digest
# plugins-watch-warning = Whoever can change this folder can run code with this access
# plugins-watch-approve = Approve and watch
# plugins-watching = Watching for this session: { $folder }
# plugins-watch-stop = Stop watching
# plugins-watch-review = Watching stopped: the draft asks for more
# plugins-watch-stopped = Watching stopped. Check the plugin and its folder before starting again.

# plugins-by = by { $author }
# plugins-adds = What it adds
# plugins-adds-dock = A dock in the overlay
# plugins-adds-panel = A panel on the game page
# plugins-adds-status = A line in the status bar
# plugins-adds-menu = An entry in a game's menu
# plugins-adds-command = A command in search
# plugins-adds-settings = A page of its own settings
# plugins-adds-looks = { $count ->
#     [one] A look in Appearance
#    *[other] { $count } looks in Appearance
# }
# plugins-adds-effects = Moving effects. They follow your Motion setting: still when reduced, off when none
# plugins-adds-maps = Maps for your games
# plugins-adds-pins = A pin style, on the map and in the game
# plugins-adds-pack = Cheat Engine tables that come with it
# plugins-adds-tables = A search for Cheat Engine tables, on the page of a game that has none
# plugins-adds-home = A full-screen home, in place of the library and the game page
# plugins-adds-session = The session view, in place of Impulse's own
# plugins-adds-found = What marks pins found, in place of Impulse's own
# plugins-adds-search = Results in search
# plugins-adds-background = Runs on a schedule
# plugins-adds-automation = Runs by itself
# plugins-approve-sub = by { $author }, from { $repo }. { $size }.
# plugins-trust = Install only plugins you trust.
# access-none = Asks for nothing
# access-sum-sees = Sees { $what }. It connects to nothing, so nothing leaves this PC.
# access-sum-sends = It can send your data out
# access-sum-sends-what = It reads { $what }, and it connects to { $hosts }. What it reads, it can send there.
# access-group-sends = It can send to { $host }
# access-group-changes = It changes
# access-group-sees = It sees
# access-group-connects = Connects to
# access-group-also = Also
# access-read-games = Your list of games: names, favorites, how many mods
# access-read-game = Which game is open
# access-read-run = Whether a game is running
# access-read-sheet = The open game's mods and collections
# access-read-values = The values you set in mods
# access-read-map = Which map is open and how much is found
# access-read-player = Where you are in the game, while a map shows it
# access-read-settings = Two settings: the banner and the trainer filter
# access-sees-games = Sees your list of games: names, favorites, how many mods
# access-sees-game = Sees which game is open
# access-sees-run = Sees whether a game is running
# access-sees-sheet = Sees the open game's mods and collections
# access-sees-values = Sees the values you set in mods
# access-sees-map = Sees which map is open and how much is found
# access-sees-player = Sees where you are in the game, while a map shows it
# access-sees-settings = Sees two settings: the banner and the trainer filter
# access-write-favorite = Adds and removes favorites
# access-write-selection = Opens a game's page, leaves a full-screen home and looks for games again
# access-write-collection = Turns collections on and off in a running game
# access-write-value = Changes mods in a running game
# access-write-found = Marks pins as found
# access-write-setting = Changes those two settings
# access-run = Starts games you press
# access-event-pin = Acts when a pin is found
# access-background = Runs on a schedule while Impulse is open
# access-storage = Keeps up to { $size } of its own data
# access-hosts = Connects to { $hosts }
# access-links = Opens links to { $hosts } in your browser
# plugins-update-title = Update { $name }?
# plugins-update-sub = from { $old } to { $new }, by { $author }, from { $repo }. { $size }.
# plugins-update-more = It asks for more: now it can send your data out
# plugins-group-new = New access
# plugins-group-before = As before
# plugins-group-parts = Parts
# plugins-gone = Gone
# plugins-update-keep = Keep { $version }
# plugins-update-approve = Approve and update
# plugins-watch-title = Watch { $name } for this session?
# plugins-watch-private = Impulse reloads what is saved there without asking again. Use a private folder, not a shared or synced one.
# access-table = Sees the game name you search for
# access-query = Sees what you search for
# access-found = Sees pins while you play to mark them as found
# access-search-out = Searching sends the game name you type to the sites below. It sees nothing else of yours.
# access-sum-empty = Asks for nothing. It reads nothing and connects to nothing.
# access-sum-changes = { $what }. It connects to nothing.
# access-sum-both = { $what }. It also sees { $reads }. It connects to nothing.
# access-event-live = Acts when mods go live
# access-event-end = Acts when a session ends
# plugins-trust-site = Install it only if you trust the author and the site.
# plugins-no-author = Author not named
# plugins-watch-foot = If its access changes, watching stops and asks.
# plugins-update-foot = { $version } stays as it is if you leave it.
# plugins-what-changed = What changed
# plugins-local = This PC
# plugins-path = Folder
# plugins-item = { $place }: { $title }

# plugins-kind-all = All
# plugins-kind-themes = Themes
# plugins-kind-interface = Interface
# plugins-kind-maps = Maps
# plugins-kind-tables = Tables
# plugins-kind-automation = Automation
# plugins-kind-pins = Pin styles
# plugins-kind-tools = Tools
# plugins-place-home = Home
# plugins-place-session = Session
# plugins-place-found = Found pins
# plugins-place-page = On the game page
# plugins-place-overlay = In the overlay
# plugins-place-status = In the status bar
# plugins-place-menu = Game menu
# plugins-place-command = Commands
# plugins-place-background = Schedule
# plugins-place-search = Search
# plugins-place-settings = Settings

# plugins-browse = Browse plugins
# plugins-search = search by name, author or text
# plugins-count = { $count ->
#         [one] One plugin
#        *[other] { $count } plugins
#     }
# plugins-count-of = { $shown } of { $count }
# plugins-sort-name = By name
# plugins-sort-new = Newest first
# plugins-kind-more = More { $count }
# plugins-repo-all = All repositories
# plugins-works-here = Works here
# plugins-none-match = Nothing matches { $query }
# plugins-none-match-hint = { $count ->
#         [one] One repository was searched.
#        *[other] { $count } repositories were searched.
#     } A plugin from elsewhere can be added by its link.
# plugins-offline-copy = Offline. This is the copy from { $when }.
# plugins-repo-stale = { $name } did not answer. Its copy is from { $when }.
# plugins-no-description = No description
# plugins-no-readme = The author wrote no description
# plugins-not-stated = Not stated
# plugins-about = About
# plugins-changes = { $count ->
#     [0] Changes
#    *[other] Changes { $count }
#     }
# plugins-settings = Settings
# plugins-size = Size
# plugins-license = License
# plugins-source = Source
# plugins-support = Author
# plugins-can = What it can do
# plugins-looks = Looks / { $count }
# plugins-needs-app = Needs Impulse { $version }, this is { $current }
# plugins-needs-app-older = Version { $version } of this plugin still works here.
# plugins-withdrawn = { $repo } withdrew { $version } on { $date }
# plugins-withdrawn-reason = Its reason: { $reason }. Impulse turned it off here.
# plugins-two-repos = Two repositories have it
# plugins-follow = Use this one
# plugins-followed = Followed
# plugins-download-progress = { $done } of { $size }
# plugins-next-theme = Installed. Its look is not on yet
# plugins-next-place = Installed. Impulse's own { $place } is still in place
# plugins-next-tables = { $name } works now
# plugins-use = Use it
# plugins-show-where = Show me where
# plugins-not-now = Not now
# plugins-fail-network = Nothing was downloaded
# plugins-fail-hash = The file is not the one the repository listed
# plugins-fail-manifest = Its manifest has a mistake
# plugins-report = Report to copy
# plugins-tab-installed = Installed
# plugins-tab-places = Places
# plugins-tab-repos = Repositories
# plugins-tab-authors = For authors
# plugins-add = Add
# plugins-update = Update
# plugins-count-themes = { $count ->
#         [one] One theme
#        *[other] { $count } themes
#     }
# plugins-looking = Looking at what is there
# plugins-looking-hint = Impulse reads the list from { $host }. Nothing about you is sent.
# plugins-reading = Reading { $name }
# plugins-open = Open
# plugins-off = Turn off
# plugins-older = Install { $version }
# plugins-needs = Needs { $version }
# plugins-not-linux = Not on Linux
# plugins-not-windows = Not on Windows
# plugins-withdrawn-label = Withdrawn
# plugins-stale = Its repository did not answer
# plugins-offline = No connection
# plugins-offline-detail = Installed plugins work as they are. New ones and updates wait for the network.
# plugins-empty-catalog = No plugins in these repositories
# plugins-clear-search = Clear the search
# plugins-by-link = Add by link
# plugins-grid-back = All themes
# plugins-percent = { $count } %
# plugins-away = { $host } did not answer.
# plugins-interrupted = The download stopped at { $done }. Nothing was installed.
# plugins-no-space = No room on drive { $drive }
# plugins-space = It needs { $needed }, { $free } is free.
# plugins-bad-file = Impulse threw it away. Nothing was installed. The author may have replaced it a moment ago.
# plugins-again = Read the repository again
# plugins-failed = The plugin was not installed
# plugins-notes = The same settings are in Settings, Plugins, { $name }.
# plugins-yours = Yours
# plugins-next-fill = One thing to fill in before it works
# plugins-came-from = Comes from
# plugins-from-installed = { $from }, installed { $installed }
# plugins-from-checked = { $from }, installed { $installed }, checked { $checked }
# plugins-other-hint = Using the other one installs its copy of this plugin. You approve it first, and keep your settings.
# plugins-none-here = Nothing here works on this PC
# plugins-details = Details
# plugins-nothing-read = No repository answered
# plugins-next-use = Use in place of Impulse's own
# plugins-no-date = Date not stated
# plugins-support-link = Support
# plugins-no-readme-hint = What it adds and what it can do is shown above.

# plugins-own = Impulse's own
# plugins-repo-skipped = { $count ->
#         [one] One entry cannot be read
#        *[other] { $count } entries cannot be read
#     }
# plugins-repo-line-skipped = { $line }. { $count ->
#         [one] One entry cannot be read:
#        *[other] { $count } entries cannot be read:
#     }
# plugins-repo-why = see why
# plugins-file-at = { $file }, line { $line }, column { $column }
# plugins-field = { $field } is not a field.
# plugins-field-hint = { $field } is not a field. Did you mean { $near }?

# plugins-trying = Trying { $name }
# plugins-trying-hint = Yours comes back unless you keep this one
# plugins-try-keep = Keep
# plugins-try-back = Back to { $look }
# look-in-use = In use
# look-yours = Yours
# look-more = More themes
# look-effects = Its effects move with Motion, now { $motion }. Reduced keeps them still, None takes them away.
# look-by-impulse = Impulse
# look-browse = In Browse

# plugins-none-hint = A plugin adds to Impulse or takes the place of a part of it: a look, a home, maps, a search for tables. You see what it can do before it is installed.
# plugins-add-file = Add from a link or a file
# plugins-updates = { $count ->
#         [one] One update
#        *[other] { $count } updates
#     }
# plugins-updates-ask = { $count ->
#         [one] One asks for more access
#        *[other] { $count } ask for more access
#     }
# plugins-check = Check now
# plugins-checked = Checked { $when }
# plugins-update-all = Update all
# plugins-review = Review
# plugins-out = { $version } is out. Nothing new in access
# plugins-out-asks = { $version } is out and asks for more access
# plugins-updating = { $count ->
#         [one] Updating one plugin
#        *[other] Updating { $count } plugins
#     }
# plugins-updated = { $count } updated
# plugins-updated-row = Updated to { $version } just now
# plugins-whats-new = What's new
# plugins-on-not-in-place = On, but Impulse's own { $place } is in place
# plugins-one-at-a-time = One at a time
# plugins-one-hint = Turning one on turns the other off
# plugins-order = Order
# plugins-approved-on = You approved this on { $date }
# plugins-saved = Saved data
# plugins-clear-off = Turn it off to clear
# plugins-files = Files
# plugins-open-folder = Open the folder
# plugins-other-repos = Other repositories
# plugins-remove-title = Remove { $name }?
# plugins-remove-body = Its files go from this PC, { $size }.
# plugins-remove-keep = Keep its settings and saved data
# plugins-remove-keep-hint = { $size }. They are there if you install it again.
# plugins-stopped = Stopped after { $count } failures in a row, { $when }
# plugins-stopped-title = It stopped after { $count } failures in a row
# plugins-turn-on-again = Turn on again
# plugins-write-author = Write to the author
# plugins-changed = Its files are not the ones you approved
# plugins-reinstall = Install { $version } again
# plugins-safe-title = This start runs without plugins
# plugins-safe-hint = The last start did not finish. { $name } was starting when Impulse closed, so it may be the reason.
# plugins-safe-rest = Turn { $name } off, start the rest
# plugins-safe-all = Start all
# plugins-waits = Waits for the next start
# plugins-offline-hint = Installed plugins work. Last checked { $when }.
# plugins-on-pc = On this PC
# plugins-page = Its page
# plugins-part-position = { $place }, { $position } of { $count }
# plugins-no-update = Up to date
# plugins-always = Always
# plugins-see = See plugins
# plugins-no-start = The last start did not finish. You can start the plugins again here.
# plugins-save-first = It asks what to do with its settings and saved data
# plugins-faults = What failed
# plugins-disabled = Not running
# plugins-copy = Copy
# plugins-offline-label = Offline
# plugins-moving = position
# plugins-mods = Mods
# plugins-more-menu = More actions
# plugins-update-wait = Waiting to update
# plugins-home-help = The library and the game page
# plugins-session-help = The card beside the map
# plugins-found-help = What counts as found while you play
# plugins-page-help = Under the map, left to right
# plugins-overlay-help = Top right, downwards
# plugins-status-help = After the state
# plugins-checked-never = Not checked yet
# plugins-on-off = { $name }: on or off

# plugins-add-title = Add a plugin or a repository
# plugins-add-link = Link
# plugins-add-placeholder = owner/name, a GitHub link or an index.json
# plugins-add-look = Look
# plugins-add-looking = Looking at { $host }
# plugins-add-hint = Impulse looks what is there and tells you before it adds anything.
# plugins-add-local = From this PC
# plugins-drop = or drop one on the window
# plugins-drop-now = Drop to add { $file }
# plugins-found-repo = { $name }, a repository
# plugins-found-trust = Whoever runs it decides what it offers. Each plugin still asks you before it is installed.
# plugins-add-repo = Add repository
# plugins-found-one = One plugin, not a repository. Impulse looks at this address for its updates.
# plugins-see-page = See its page
# plugins-found-none = Nothing for Impulse there
# plugins-found-none-hint = The address answers, but it has no index.json and no manifest.json.
# plugins-not-address = This is not an address. Try owner/name, a GitHub link or the address of an index.json.
# plugins-repo-line = { $count ->
#         [one] One plugin
#        *[other] { $count } plugins
#     }, read { $when }
# plugins-repo-silent = Did not answer since { $date }. { $count ->
#         [one] One plugin in the last copy
#        *[other] { $count } plugins in the last copy
#     }
# plugins-repo-moved = It moved to { $address }
# plugins-repo-remove = Remove { $name }?
# plugins-repo-remove-body = { $count ->
#         [one] One plugin from it is installed. It stays and works, and gets no more updates.
#        *[other] { $count } plugins from it are installed. They stay and work, and get no more updates.
#     }
# plugins-direct = Plugins followed by their own address
# plugins-reloaded = Reloaded at { $time }, in { $ms } ms
# plugins-not-loaded = This save did not load: { $count ->
#         [one] one mistake
#        *[other] { $count } mistakes
#     }
# plugins-not-loaded-hint = The save from { $time } keeps running. Impulse tries again on the next save.
# plugins-log = Log
# plugins-check-folder = Check a plugin
# plugins-guide = The author's guide
# plugins-drop-detail = You see what it can do before it is installed.
# plugins-repo-add = Add a repository
# plugins-repo-add-hint = A link to it is enough
# plugins-repo-intro = A repository is a list of plugins at an address. Whoever runs it decides what it offers. Impulse reads it when it checks for updates, and keeps the last copy for when it cannot.
# plugins-repo-known = This repository is already on the list.
# plugins-repo-reread = Read again
# plugins-repo-move = Follow the new address
# plugins-repo-problem = { $entry }, line { $line }: { $why }
# plugins-repo-unread = Not read yet
# plugins-start-rest = Start the rest
# plugins-watch-access = Access you approved
# plugins-guide-hint = The parts a plugin can add, the widgets, six small examples
# plugins-publish-hint = A GitHub repository with an index.json is a repository of plugins. The guide has the file.
# plugins-check-hint = Reads the manifest and says what is wrong. Runs nothing.
# plugins-ok = Nothing to fix
# plugins-show-how = Show me how
# plugins-log-all = All
# plugins-log-warnings = Warnings
# plugins-log-errors = Errors
# plugins-log-clear = Clear
# plugins-level-info = info
# plugins-level-warn = warn
# plugins-level-error = error
# plugins-reloads = Reloads
# plugins-slowest = Slowest draw
# plugins-problems = Problems
# plugins-stay = Stay stopped
# plugins-resume = Review and go on
# plugins-browse-search = Search the repositories you have
# plugins-install-file = Install this file
# plugins-install-local = Impulse does not check for updates to a plugin from a file or folder.

# plugins-publish = Publish
# plugins-slow = { $part }, { $ms } ms of { $max }
# plugins-log-empty = No messages
# plugins-watch-ended = Stopped at { $time }

# plugins-find-copy = From the repository
# plugins-file-listed = The repositories also list a plugin with this ID. Install from there to get updates. The files may differ.
# plugins-not-installed = No changes were made.

# plugins-check-app = Check for app updates
# plugins-see-space = See what takes space
# plugins-my-draft = It is my draft
# plugins-source-stale = You see the copy from { $when }. Installing needs the site back.
# plugins-failed-update = { $version } was not installed. Your version still works.
# plugins-page-missing = This plugin is no longer listed.
# plugins-looks-short = { $count } looks
# plugins-was-starting = Was starting when Impulse closed
# plugins-next-dock = Its dock is in the overlay
# plugins-next-dock-hint = It shows over a running game, in the top right corner.
# plugins-next-panel = Its panel is on the game page
# plugins-next-panel-hint = It shows under the map, for the games it knows.
# plugins-next-status = Its line is in the status bar
# plugins-next-status-hint = It shows at the bottom, after the state.
# plugins-next-settings = Its page is in Settings
# plugins-next-settings-hint = It has a tab of its own there.
# plugins-next-maps = { $count ->
#         [one] One of your games has a map now
#        *[other] { $count } of your games have a map now
#     }
# plugins-next-map-open = Open the map of { $game }
# plugins-next-save = Save and start
# plugins-place-it = Place it
# plugins-where-empty = It has nothing to show there now.


# your-tables-change-failed = The table list could not be changed.
# your-tables-save-failed = The table list could not be saved. The changes are here until you close Impulse.
# your-tables-moved = { $count ->
#     [one] Moved one table
#    *[other] Moved { $count } tables
# }
# your-tables-held = { $name }: stop the running trainer first.
# your-tables-removed = { $name } removed from this game
# your-tables-use-many = { $name } is used now, the others wait in the game's list
# your-tables-reading = Reading
# your-tables-mods-imported = { $mods }, { $when }
# your-tables-mods-code = { $mods }, code { $code }
# your-tables-find-more = Choose from your tables
# discovery-site-unavailable = Unavailable
# discovery-site-searching = Searching…
# discovery-site-until = Busy until { $time }
# discovery-not-table = Not a table
# discovery-games = { $count ->
#     [one] One game
#    *[other] { $count } games
# }

# discovery-by = by { $author }
# discovery-not-said = Not said
# discovery-keep = Keep looking
# discovery-open-page = Open its page
# discovery-short = Search for { $name }
# discovery-dropped = A table you find in the browser can be dropped on this window.
# discovery-runs = Cheat Engine will run it with the game, hidden.
# discovery-pending = Searching, { $count } so far
# discovery-next = More files
# discovery-too-long = This name is too long. Try a shorter name.
# discovery-no-site = Nothing for this game
# discovery-stopped = Stopped
# your-tables-clear = Clear
# your-tables-actions = Actions for { $name }
# your-tables-description = Mods: { $mods }. Code: { $code }. Used by: { $usage }.
# your-tables-in-group = in { $group }
# your-tables-out-of = { $count } of { $total }
# your-tables-delete-linked = { $used ->
#     [one] One of them serves
#    *[other] { $used } of them serve
#     } { $count ->
#     [one] one game
#    *[other] { $count } games
#     }: { $games }.
# your-tables-not-changed = Not changed: { $why }
# your-tables-choose-game = Choose a game
# your-tables-in-progress = { $file }: { $stage }
# your-tables-loading = Reading { $file }…
# your-tables-deleting = Deleting tables…
# your-tables-delete-unused = None of them serve a game now.
# plugins-next-find = Find tables for a game
# plugins-see-approved = See what it could do
# plugins-turned-off = Turned off
# access-data-game = the open game
# access-data-games = your list of games
# access-data-run = session activity
# access-data-sheet = mods and collections
# access-data-values = your mod values
# access-data-map = map progress
# access-data-player = your position in the game
# access-data-settings = banner and trainer filter settings
# access-data-pins = pin activity
# access-data-table = the game name you search for
# access-data-query = your searches
# plugins-next-finder-hint = Type a game's name in the finder to look for tables.
# plugins-numbered = { $name } / { $count }
# plugins-in-place = In place
# plugins-waiting-network = { $version } is known, and waits for the network
# plugins-awaiting-review = { $name } waits for your review
# plugins-no-connections = Connects to nothing
# plugins-changed-detail = { $count } of { $total } files changed on this PC. Impulse does not run them. Your settings stay.
# plugins-watch-kept = The save from { $time } keeps running until you decide or close Impulse.
# plugins-load-failed-at = Not loaded at { $time }
# plugins-read-again = Look again
# plugins-group-removed = Access no longer requested
# plugins-new-parts = New parts
# plugins-watch-changed = Watching stopped: the draft changed
# plugins-watch-id = The draft has a different plugin ID.
