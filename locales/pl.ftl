## Shared

off = Wył.
on = Wł.
decrease = Zmniejsz
increase = Zwiększ
reveal = Pokaż hasło
previous = Poprzedni
next = Następny
close = Zamknij
clear-filter = Wyczyść filtr
cancel = Anuluj
done = Gotowe
stop-first = Najpierw zatrzymaj trainer.
# today = Today
# yesterday = Yesterday
# The same inside a sentence: read today, 14:02.
# lately-today = today, { $time }
# lately-yesterday = yesterday
# spent-hours = { $hours } h { $minutes } min
# spent-minutes = { $minutes } min
day = { $day } { $month ->
    [1] sty
    [2] lut
    [3] mar
    [4] kwi
    [5] maj
    [6] cze
    [7] lip
    [8] sie
    [9] wrz
    [10] paź
    [11] lis
   *[12] gru
} { $year }
# A number's marks: between thousands, before decimals.
number-group = { " " }
number-decimal = ,

## Tray: Windows menu words

tray-open = Otwórz Impulse
tray-stop = Zatrzymaj wszystkie trainery
tray-overlay = Nakładka
tray-quit = Zakończ

## Failures: a kind's words fit after "It could not be loaded:"

failure-offline = brak połączenia
failure-server = serwer nie wysłał pliku: spróbuj ponownie później
failure-no-browser = nie zainstalowano Microsoft Edge WebView2 Runtime
failure-signed-out = wylogowano
failure-full = brak miejsca
failure-not-found = nie znaleziono
failure-unsupported = na razie brak obsługi
failure-setup-needed = brakuje ustawienia: sprawdź Ustawienia → Źródła
failure-game-not-found = nie znaleziono gry
failure-launch-failed = launcher nie mógł uruchomić gry: szczegóły w logu
failure-not-started = gra nie uruchomiła się na czas: sprawdź jej launcher i spróbuj ponownie
failure-not-running = gra nie została uruchomiona na czas: uruchom ją i spróbuj ponownie
failure-external-launch = ten trainer działa tylko z grą uruchomioną przez ciebie: uruchom ją, potem naciśnij Podłącz
failure-game-exited = gra została zamknięta, zanim trainer się do niej dostał
failure-refused = odrzucono
failure-elevated = gra działa jako administrator: uruchom Impulse ponownie jako administrator
failure-protected = zabezpieczenia gry blokują trainery
failure-needs-64 = trainer wymaga 64-bitowej wersji gry: uruchom ją
failure-needs-32 = trainer wymaga 32-bitowej wersji gry: uruchom ją
failure-load-failed = nie udało się załadować trainera do gry: szczegóły w logu
failure-trainer-failed = trainer nie uruchomił się w grze: szczegóły w logu
failure-restart = gra jest już uruchomiona: zamknij ją, a potem uruchom stąd
failure-internal = coś poszło nie tak: szczegóły w logu
failure-place = { $why }: sprawdź Ustawienia → Źródła

## Page

catalog-failed-tag = [ Brak katalogu ]
catalog-failed = Katalog gier niedostępny
catalog-failed-body = Nie udało się pobrać katalogu: { $why }. Impulse spróbuje ponownie przy następnym uruchomieniu.
trouble-network-blocked-title = Impulse ma zablokowany dostęp do internetu
trouble-network-blocked = Blokuje go zapora lub antywirus (błąd Windows 10013). Dodaj tam wyjątek dla Impulse.exe, a potem uruchom Impulse ponownie.
library-filter = filtruj gry
picker-filter = nazwa gry
picker-find-filter = gra, ustawienie lub akcja
page-search-everything = szukaj wszędzie
page-search-key = Ctrl K
page-add-game = Dodaj grę
page-get-on = Zdobądź na { $store }
page-add-manually = Dodaj grę ręcznie...
# home-desktop = Desktop
# home-open = Open { $name }
# home-hold = Hold
# home-key-open = Enter
# home-key-back = Esc
# home-key-x = Ctrl Enter
# home-key-y = Shift Enter
page-admin = Działa jako administrator: gry uruchomione jako administrator też się podłączą
page-overlay = Nakładka
page-process = Proces
page-overlay-mode = Tryb nakładki
page-hotkeys = Skróty
page-inherited = { $value } · Domyślnie
page-star = Dodaj do ulubionych
page-unstar = Usuń z ulubionych
page-hide = Ukryj na liście
page-unhide = Pokaż na liście
page-hidden = Ukryto { $name } na liście
page-folder = Otwórz folder gry
page-launcher = Otwórz w { $launcher }
page-source = Opcje gry
page-menu-game = Gra
page-game-source = Źródło gry
page-engines = Silniki
page-tab-none = Brak
page-tab-mods = { $count ->
    [one] { $count } mod
    [few] { $count } mody
    [many] { $count } modów
   *[other] { $count } moda
}
page-tables = Tabele
page-tables-yours = Twoje tabele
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
page-table-import = Importuj tabelę…
page-table-all = Wszystkie tabele
page-table-settings = Ustawienia
page-table-remove = Usuń z tej gry
page-table-none = Brak tabeli
page-table-yours = Twój plik
page-table-removed = Usunięto { $name } z tej gry
page-undo = Cofnij
page-table-mods = { $count ->
    [one] { $count } mod
    [few] { $count } mody
    [many] { $count } modów
   *[other] { $count } moda
}
page-table-wait = { $count ->
    [one] { $count } czeka
    [few] { $count } czekają
    [many] { $count } czeka
   *[other] { $count } czeka
}
page-as-settings = Jak w ustawieniach
page-custom = .exe
page-live = W grze
page-active = { $active }/{ $total } wł.
page-idle = Wył.
page-log = Log
page-hotkeys-on = Skróty wł.
page-hotkeys-off = Skróty wył.
disclaimer-title = Zanim zaczniesz
disclaimer-lead = Impulse to nieoficjalna aplikacja dla twojego konta { $sources }, nietworzona ani niezatwierdzona przez { $sources }.
disclaimer-does = Co robi Impulse
disclaimer-does-sign-in = Loguje się na twoje konto.
disclaimer-does-ask = Pobiera twoje gry, trainery i mapy z { $sources }.
disclaimer-does-download = Pobiera brakujące składniki Wand tylko po naciśnięciu Pobierz.
disclaimer-does-local = Zapisuje logowanie i ustawienia na tym komputerze.
disclaimer-not = Czego Impulse nie robi
disclaimer-not-password = Nie zapisuje hasła i nie wysyła go nigdzie poza { $sources }.
disclaimer-not-change = Nie zmienia twojego konta ani aplikacji { $sources }.
disclaimer-not-analytics = Nie zbiera statystyk ani nie wysyła o tobie żadnych danych twórcom.
disclaimer-ban-risk = Trainery i tabele mogą skutkować banem w grach sieciowych. Tabele są przeznaczone tylko do trybu dla jednego gracza. Używasz ich na własne ryzyko.
disclaimer-everyone = Dla wszystkich
disclaimer-account = Twoje konto { $sources }
disclaimer-turn-off = Wyłącz
disclaimer-understand = Rozumiem
first-step-engines = Silniki
first-step-agree = Zgoda
first-step-setup = Konfiguracja
engines-title = Co ma uruchamiać Impulse?
engines-body = Wybierz jeden silnik lub oba. Zmienisz to później w Ustawieniach (Źródła); wyłączony silnik niczego nie pobiera ani nie wyświetla.
engines-needs = Wymaga
first-overlay = Mody, mapy i powiadomienia prosto w grze, bez Alt+Tab. Włączysz to lub wyłączysz później w Ustawieniach → Nakładka.
first-overlay-needs = mały plik DLL, który Impulse pobiera i ładuje do twoich gier. Antywirus może o niego zapytać.
engines-both = Oba: dla każdej gry możesz przełączać silnik
first-setup-title = Konfiguracja
first-continue = Dalej
first-back = Wstecz
first-finish = Zakończ
first-finish-without = Zakończ bez tego
first-folder-pick = Wybierz folder...
first-folder-change = Wybierz inny folder...
first-sign-in = Zaloguj się do { $sources }
first-signed-in = Zalogowano jako { $name }
disclaimer-accept = Zgadzam się
disclaimer-exit = Wyjdź
signed-out-title = Błąd logowania
signed-out-body = Nie udało się zalogować do { $sources }. Przed ponowną próbą sprawdź połączenie z internetem i upewnij się, że aplikacja jest zainstalowana na tym komputerze i ma aktywną sesję. Bez logowania Impulse nie może wczytać trainerów.
signed-out-no-browser = Impulse łączy się z { $sources } przez Microsoft Edge WebView2 Runtime, którego nie ma na tym komputerze. Zainstaluj je i spróbuj ponownie. Bez tego trainery się nie wczytają.
signed-out-get-browser = Pobierz WebView2
signed-out-retry = Ponów próbę
signed-out-why = Powód: { $why }
signed-out-trying = Logowanie…
signed-out-close = Zamknij
signed-out-form-title = Zaloguj się
signed-out-unofficial = Nieoficjalne logowanie
signed-out-form-body = Impulse nie jest tworzone przez { $sources }. Hasło trafia wyłącznie do { $sources } i nie jest zapisywane.
signed-out-login = E-mail lub nazwa użytkownika
signed-out-password = Hasło
signed-out-sign-in = Zaloguj się
signed-out-confirm = Potwierdź w małym oknie, że jesteś człowiekiem
signed-out-no-account = Nie masz konta?
signed-out-sign-up = Załóż konto
signed-out-reset = Nie pamiętasz hasła?
signed-out-adopt = Użyj logowania { $sources } z tego komputera
signed-out-or-off = Lub wyłącz go w Ustawieniach
setup-title = Składniki
setup-title-missing = Brakujące
setup-body = Impulse potrzebuje ich do logowania i uruchamiania trainerów.
setup-missing = Brak na tym komputerze
setup-download = Pobierz
setup-update = Zaktualizuj do { $version }
setup-cancel = Anuluj
setup-retry = Spróbuj ponownie
setup-why = Powód: { $why }
setup-installing = Instalowanie…
setup-progress = { $done } z { $total } MB
setup-progress-open = { $done } MB
setup-checking = Sprawdzanie…
setup-version = Wersja
setup-here = Na tym komputerze
page-minimize = Minimalizuj
page-maximize = Maksymalizuj
page-restore = Przywróć

## Library

library-favorites = Ulubione
library-games = Gry
library-hidden = Ukryte
library-show-hidden = Pokaż ukryte gry
library-no-match = Brak wyników
library-filtered = { $shown } z { $total }
library-no-trainers = Ukryte przez filtr trainerów
library-show-all = Pokaż wszystkie gry
library-add = Dodaj
library-add-game = Dodaj grę
library-resize = Zmień rozmiar listy gier
library-live = W grze
library-waiting = Oczekiwanie
library-outdated = Może nie działać
library-no-trainer = Brak trainera
library-engine-count = { $engine } { $count }
library-menu = Opcje listy
library-actions = Akcje gry
library-sort = Sortuj
library-sort-played = Ostatnio grane
library-played-on = Ostatnia gra: { $date }
library-sort-most = Najczęściej grane
library-sort-name = Nazwa A-Z
library-sort-name-back = Nazwa Z-A
library-trainer-only = Tylko gry z trainerem
library-scanning-tag = [ Szukanie ]
library-scanning = Szukanie zainstalowanych gier
library-scanning-body = Impulse sprawdza katalog gier i zainstalowane launchery.
library-empty-tag = [ Brak gier ]
library-empty = Nie znaleziono zainstalowanych gier
library-empty-body = Impulse szuka w Steam, Epic, GOG, Ubisoft, Xbox, Rockstar, EA i Amazon Games gier, do których ma trainery.
library-source-own = Własny .exe
library-source-show = Pokaż w folderze
library-source-add = Dodaj .exe
library-source-change = Zmień .exe
library-source-remove = Usuń .exe
library-source-trainer = Zmień trainer...
library-source-own-trainer = Własny trainer
library-source-import = Importuj: { $name }...
library-import-pick = Wybierz plik
library-imported = { $name } jest teraz trainerem tej gry
library-held = korzysta z tego uruchomiona gra
import-title = Importowanie { $name }
import-replace-title = Zastąpić { $name }?
import-done = Zaimportowano { $name }
import-unlinked = Zaimportowano { $name }, nie ustawiono jako trainera tej gry
import-failed = Nie zaimportowano
import-replace-failed = Nowy plik nie został użyty
import-copied = { $done } z { $total }
import-holds = Co zawiera
import-wait-hint = do ustawienia po włączeniu skryptu
import-hotkeys = { $count ->
    [one] 1 skrót z pliku
    [few] { $count } skróty z pliku
    [many] { $count } skrótów z pliku
   *[other] { $count } skrótu z pliku
}
import-hotkeys-hint = zmienisz je jak w każdym trainerze
# outdated, English now: Single-player only: tables write into the game's memory.
import-single = Tylko dla jednego gracza: zapisuje dane w pamięci gry.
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
import-checked = Sprawdzono plik { $file }.
import-mods = Mody
import-added = Dodano: { $count }
import-removed = Usunięto: { $count }
import-kept = Zachowano: { $count }
import-yours = Twoje
import-yours-kept = Skróty, pinezki i kolekcje zachowanych modów zostają
import-serves = { $count ->
    [one] Obsługuje 1 grę
    [few] Obsługuje { $count } gry
    [many] Obsługuje { $count } gier
   *[other] Obsługuje { $count } gry
}
import-replace = Zastąp
import-replaced = Zastąpiono { $name }
import-stays = { $name } pozostaje bez zmian.
import-another = Wybierz inny plik
import-more = { $names } i jeszcze { $count }
sources-tables-empty = Brak tabel
# outdated, English now: Import .CT files, several at once if you like, or drop them here. A table can be used for any of your games.
sources-tables-empty-hint = Zaimportuj tabelę z karty Cheat Engine wybranej gry lub upuść plik .CT na okno.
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
sources-table-serves = obsługuje: { $games }
sources-table-serves-none = nie obsługuje teraz żadnej gry
sources-table-replace = Zastąp nowszym plikiem
sources-table-show = Pokaż plik
sources-table-delete = Usuń
sources-table-delete-title = Usunąć { $name }?
sources-table-delete-serves = { $count ->
    [one] Obsługuje { $games }.
    [few] Obsługuje { $count } gry: { $games }.
    [many] Obsługuje { $count } gier: { $games }.
   *[other] Obsługuje { $count } gry: { $games }.
}
sources-table-delete-serves-none = Nie obsługuje teraz żadnej gry.
sources-table-delete-goes = Przypięcia, skróty i kolekcje znikną razem z nią. Plik na dysku zostaje.
sources-table-not-deleted = Nie usunięto: { $why }
# outdated, English now: Trusted
sources-table-code-trusted = Kod zaufany
# outdated, English now: Off
sources-table-code-off = Kod wyłączony
# sources-table-code-none = None
sources-table-code-trust = Zaufaj kodowi
sources-table-code-keep-off = Zostaw kod wyłączony
sources-table-code-failed = Nie zmieniono: { $why }
code-title = Ta tabela uruchamia własny kod
code-cheats = Wpisy, które go uruchamiają
code-more = i jeszcze { $count }
code-hint = Pytanie pojawia się raz na tabelę. Jeśli zostaną wyłączone, będą oznaczone jako nieobsługiwane. Zmienisz to w Ustawieniach → Źródła.
code-keep-off = Zostaw wyłączone
code-trust = Zaufaj tej tabeli
library-source-version = Wersja
library-version-current-latest = Najnowsza
library-version-newest = { $date } (najnowsza)
library-version-undated = Bez daty
library-version-loading = Ładowanie...
library-version-none = Brak wersji na liście
library-version-reset = Pojawił się nowszy trainer: zresetowano wybraną wersję

## Picker

picker-title = Dodaj grę
picker-owned = Pasuje kilka gier: która to?
picker-unowned = Nie rozpoznano gry. Szukaj w katalogu po nazwie.
picker-in-library = { $store }  W bibliotece
picker-prompt = Wybierz plik .exe gry
picker-trainer-title = Wybierz trainer
picker-trainer = Najpierw inne sklepy, potem wg nazwy: trainer do innej wersji może nie pasować
picker-in-use = W użyciu
picker-find-title = Szukaj
picker-find = Gry, ustawienia i akcje · ↑ ↓ aby wybrać, Enter aby otworzyć
picker-switch = Przełącz na: { $engine }
picker-recent = Ostatnie
picker-none = Nic nie znaleziono
add-program = Program
add-trainer = Trainer
add-change = Zmień
add-yes = Dodaj
add-named-catalog = Nazwa z katalogu: { $name }
add-named-folder = Nazwa z folderu: { $name }
add-match-name = { $engine }: { $name }
add-match = dopasowanie z katalogu
add-no-trainer = brak trainera
add-in-library = w twojej bibliotece
add-find = Znajdź w katalogu...
add-find-hint = brak dopasowań: wybierz po nazwie
add-import-hint = pobrany przez ciebie plik { $files }
add-none = Na razie bez trainera
add-none-hint = dodasz go później na stronie gry

## Drop

drop-import = Upuść, aby zaimportować
drop-import-for = { $kind } dla { $game }
drop-open = Najpierw otwórz grę
drop-busy = Najpierw zatrzymaj trainer
drop-open-for = Potem upuść tutaj: { $kind }
drop-add = Upuść, aby dodać grę
drop-refused = Upuść jeden plik: { $types }

## Cheats

cheats-failed-tag = [ Brak danych ]
cheats-failed = Nie pobrano listy modów
cheats-failed-body = Nie udało się pobrać listy modów: { $why }. Impulse spróbuje ponownie przy kolejnym otwarciu gry.
cheats-filter = szukaj modów, ścieżek lub skrótów
cheats-all = Wszystkie
cheats-layout = Wyświetlanie
cheats-auto = Auto
cheats-list = Lista
cheats-grid = Tabela
cheats-collection = Kolekcja
cheats-toggle = Przełącznik
cheats-reveal = Pokaż na liście
cheats-match = { $name } { $count }
cheats-state = Wartość / stan
cheats-filter-key = Ctrl F
cheats-pinned = Przypięte
cheats-kept = Pobrana lista modów zostaje na dysku.
cheats-notes = Przeczytaj przed grą
cheats-no-trainer-tag = [ Brak trainera ]
cheats-no-trainer = Brak trainera: { $game }
cheats-no-trainer-body = Do tej gry nie ma jeszcze trainera. Gdy się pojawi, Impulse oznaczy grę w bibliotece.
cheats-unread = Brak trainera dla tej kopii: { $game }
cheats-unread-body = Trainer istnieje, ale w folderze gry brakuje pliku { $file } albo nie da się go odczytać. Sprawdź pliki gry w launcherze.
cheats-unread-linux = Trainer wymaga wersji na Windows, ale w folderze gry brakuje pliku { $file } albo nie da się go odczytać. Jeśli masz natywną wersję na Linuksa, otwórz w Steam Właściwości > Kompatybilność gry, wymuś Impulse lub inne narzędzie Proton i pozwól Steam pobrać grę ponownie. Jeśli już używasz Protona, sprawdź pliki gry.
cheats-other-store = Dla tego sklepu jeszcze go nie ma, ale wersja z { $store } ma trainer. Wersje mogą się różnić między sklepami, więc może nie pasować do twojej.
cheats-use-trainer = Użyj trainera z { $store }
cheats-other-trainer = Inny trainer...
cheats-not-installed = Niezainstalowana · dodaj grę, aby używać jej modów
cheats-loading-tag = [ Ładowanie ]
cheats-loading = Ładowanie listy modów
# Optional selector: $count
cheats-shown = { $count ->
    [one] { $shown } mod
    [few] { $shown } mody
    [many] { $shown } modów
   *[other] { $shown } moda
}
cheats-filtered = { $shown } z { $total } modów
cheats-hidden = Opcje listy · ukryte: { $count }
cheats-clashes = { $count ->
    [one] Opcje listy · 1 konflikt skrótów
    [few] Opcje listy · { $count } konflikty skrótów
    [many] Opcje listy · { $count } konfliktów skrótów
   *[other] Opcje listy · { $count } konfliktu skrótów
}
cheats-all-hidden = Wszystkie kategorie są ukryte
cheats-no-visible-match = Brak wyników w widocznych kategoriach
cheats-no-match = Brak wyników
cheats-no-pinned = Brak pasujących przypiętych modów
cheats-no-active = Brak pasujących aktywnych modów
cheats-no-saved = Brak pasujących zapisanych modów
cheats-retired = Nieaktualizowany trainer
cheats-retired-body = Nie otrzymuje już aktualizacji i może działać tylko ze starszymi wersjami gry.
cheats-refused = { $count ->
    [one] 1 mod nie zadziałał: trainer może nie pasować do tej wersji gry
    [few] { $count } mody nie zadziałały: trainer może nie pasować do tej wersji gry
    [many] { $count } modów nie zadziałało: trainer może nie pasować do tej wersji gry
   *[other] { $count } moda nie zadziałało: trainer może nie pasować do tej wersji gry
}
cheats-refused-body = Oznaczono je poniżej na czas tej sesji.
cheats-refused-show = Pokaż je
cheats-refused-all = Pokaż wszystkie
cheats-set = Ustaw
cheats-add = Dodaj
cheats-apply = Ustaw
cheats-choose = Wybierz…
cheats-set-done = OK
cheats-send = Wyślij
cheats-actions = Akcje
cheats-sent = Wysłano
cheats-game = Gra
cheats-game-tip = W grze: { $value }
cheats-sent-tip = Wysłano: { $value }
cheats-value = wartość
cheats-text = tekst
cheats-bytes = bajty hex
cheats-not-applied = Nie zastosowano
cheats-execute = Wykonaj
cheats-execute-done = OK
cheats-save = Zapisz
# Optional selector: $count
cheats-saved = Zapisano { $saved }
cheats-save-tip = Mody aktywne pod koniec sesji włączą się ponownie na początku następnej.
cheats-unsaved = Trainer nie pozwala zachować tego moda opcją „Zapisz”.
cheats-never-save = Nigdy nie zapisuj
cheats-never-saved = Wykluczono ten mod z opcji „Zapisz”.
cheats-unsave = Usuń z zapisanych
cheats-reset = Reset
cheats-reset-all = Resetuj wszystko
cheats-clear-saved = Wyczyść zapisane
cheats-menu = Opcje listy
cheats-menu-categories = Kategorie
cheats-menu-keyboard = Klawiatura
cheats-menu-numpad = Przenieś klawisze numpada na Alt + cyfry
cheats-numpad-moved = { $count ->
    [one] Przeniesiono { $count } skrót z numpada
    [few] Przeniesiono { $count } skróty z numpada
    [many] Przeniesiono { $count } skrótów z numpada
   *[other] Przeniesiono { $count } skrótu z numpada
}
cheats-menu-reset-hotkeys = Resetuj skróty
cheats-menu-reset-filters = Pokaż wszystkie kategorie
cheats-reset-hotkeys-ask = Wszystkie przypisane klawisze dla { $name } wrócą do domyślnych trainera.
cheats-menu-unset-hotkeys = Usuń wszystkie skróty
cheats-unset-hotkeys-ask = Żaden klawisz dla { $name } nie pozostanie przypisany, również domyślne trainera.
cheats-collection-empty = Pusta: kliknij moda prawym przyciskiem, aby go dodać, lub naciśnij Edytuj
cheats-edit = Edytuj
cheats-delete = Usuń
cheats-name-field = nazwa
cheats-cancel = Anuluj
cheats-name = Nazwa
cheats-icon = Ikona
cheats-color = Kolor
cheats-look = Kolor i ikona
cheats-create = Utwórz
cheats-collect-live = { $count ->
    [one] Dodaj włączony mod
    [few] Dodaj { $count } włączone mody
    [many] Dodaj { $count } włączonych modów
   *[other] Dodaj { $count } włączonego moda
}
cheats-collection-with = { $count ->
    [one] Z { $count } modem
    [few] Z { $count } modami
    [many] Z { $count } modami
   *[other] Z { $count } moda
}
cheats-edited = { $count ->
    [one] { $count } mod · bez zmian w grze
    [few] { $count } mody · bez zmian w grze
    [many] { $count } modów · bez zmian w grze
   *[other] { $count } moda · bez zmian w grze
}
cheats-take = Pobierz z gry
cheats-take-tip = Obecnie włączone mody wraz z ich wartościami
cheats-done = Gotowe
cheats-only-shown = tylko na liście
cheats-activate = Włącz
cheats-turn-off = Wyłącz
cheats-start-first = Najpierw uruchom grę
cheats-delete-collection = Usuń kolekcję
cheats-delete-collection-ask = Usunąć kolekcję { $name }? Jej mody pozostaną bez zmian.
cheats-collections = Kolekcje
cheats-several = { $name } ({ $count })
cheats-leave = Usuń z: { $name }
cheats-new-collection = Nowa kolekcja
cheats-new-collection-of = Nowa kolekcja…
cheats-pin = Przypnij
cheats-unpin = Odepnij
cheats-waits = Najpierw włącz: { $name }
cheats-unsupported = Nieobsługiwany
cheats-on = { $count } wł.
cheats-unsupported-fold = { $count ->
    [one] { $count } nieobsługiwany: { $kinds }
    [few] { $count } nieobsługiwane: { $kinds }
    [many] { $count } nieobsługiwanych: { $kinds }
   *[other] { $count } nieobsługiwanego: { $kinds }
}
cheats-unsupported-count = { $count ->
    [one] { $count } nieobsługiwany
    [few] { $count } nieobsługiwane
    [many] { $count } nieobsługiwanych
   *[other] { $count } nieobsługiwanego
}
cheats-table-title = Brak tabeli dla { $game }
cheats-table-drop = lub upuść plik na okno
cheats-table-imported = zaimportowano { $day }
cheats-table-work = { $count ->
    [one] { $count } działa
    [few] { $count } działają
    [many] { $count } działa
   *[other] { $count } działa
}
cheats-table-wait = { $count ->
    [one] { $count } czeka na skrypt
    [few] { $count } czekają na skrypt
    [many] { $count } czeka na skrypt
   *[other] { $count } czeka na skrypt
}

## Hotkeys

hotkeys-press-keys = Ustaw skrót
hotkeys-off = Wył.
hotkeys-in-game = W grze
hotkeys-global = Wszędzie
hotkeys-enabled = Skróty
hotkeys-enabled-hint = skróty klawiszowe trainera w trakcie sesji
hotkeys-works-in = Gdzie działają
hotkeys-works-in-hint = „W grze” oznacza, że skróty działają tylko w aktywnym oknie gry
hotkeys-bind-hint = Esc anuluj · Bksp domyślny · Del usuń
hotkeys-bind-hint-required = Esc anuluj · Bksp domyślny
hotkeys-clash-tip = Uruchamia też: { $names } · Kliknij prawym, aby naprawić
hotkeys-also-fires = Uruchamia też: { $names }
hotkeys-conflict = Skróty: konflikt
hotkeys-special = Skróty: blokowanie lub przytrzymanie
hotkeys-conflict-special = Skróty: konflikt · blokowanie lub przytrzymanie
hotkeys-menu = Skrót
hotkeys-change = Zmień klawisze
hotkeys-unset = Usuń
hotkeys-default = Domyślny: { $keys }
hotkeys-none = brak
hotkeys-unset-other = Usuń: { $name }
hotkeys-block = Nie przekazuj do gry
hotkeys-blocked-tip = Gra nie otrzymuje tego naciśnięcia
hotkeys-hold = Tylko przy przytrzymaniu
hotkeys-held-tip = Włączony tylko podczas przytrzymania
hotkeys-blocked-held-tip = Włączony tylko podczas przytrzymania · Gra nie otrzymuje tego naciśnięcia
hotkeys-app = Skróty aplikacji
hotkeys-app-hint = klawisze nakładki i mapy
hotkeys-group-pins = Pinezki na mapie
hotkeys-pin-here-hint = stawia pinezkę w miejscu, w którym stoisz
hotkeys-pin-shot-hint = stawia pinezkę w miejscu, w którym stoisz, ze zrzutem ekranu
hotkeys-pin-there-hint = pokazuje, gdzie trafi pinezka, aż naciśniesz ponownie
# outdated, English now: puts the pin where the ring is
hotkeys-pin-put-hint = stawia pinezkę w miejscu pierścienia; gra nie otrzymuje tego naciśnięcia
hotkeys-reset-app = Resetuj skróty aplikacji
hotkeys-reset-app-ask = Wszystkie skróty aplikacji wrócą do ustawień domyślnych.
hotkeys-unset-app = Usuń skróty aplikacji
hotkeys-unset-app-ask = Żaden skrót aplikacji poza nakładką nie pozostanie przypisany.
hotkeys-button = Skróty
hotkeys-set-to = Ustaw na { $value }
hotkeys-toggle-values = Przełącz { $first } ↔ { $second }
hotkeys-second-value = Druga wartość
hotkeys-add-value = Dodaj klawisz wartości
hotkeys-remove = Usuń
hotkeys-bind-hint-value = Esc anuluj · Del usuń

## Trainer

trainer-none = Brak trainera
trainer-mods = { $count ->
    [one] { $count } mod
    [few] { $count } mody
    [many] { $count } modów
   *[other] { $count } moda
}
trainer-from = Trainer { $store }
trainer-from-tip = Zrobiony dla wersji z { $store }. Wersje różnią się między sklepami, więc może nie pasować do twojej.
trainer-version = v{ $version }
trainer-version-unknown = Nieznana wersja
trainer-not-installed = Niezainstalowana
trainer-outdated = Trainer może być nieaktualny
trainer-outdated-body = Nie pasuje do twojej wersji gry, ale może mimo to działać. Aktualizacje trainera wydaje { $provider }, a Impulse pobiera je sam.
trainer-sessions = { $count ->
    [one] { $count } sesja
    [few] { $count } sesje
    [many] { $count } sesji
   *[other] { $count } sesji
}
trainer-played-min = { $count } min gry
# Optional selector: $count
trainer-played-hours = { $hours } h gry

## Run

run-conflict-title = Użyć obu trainerów?
run-conflict-body = Mody zmieniające to samo mogą kolidować. Włączaj tylko jedną wersję każdego moda.
run-incompatible = Te silniki nie mogą działać jednocześnie.
run-first-only = Uruchom ten trainer jako pierwszy. Musi sam uruchomić grę.
run-needs-launch = Ten trainer musi sam uruchomić grę. Nie działa to na Linuksie.
run-switching = silnik jest włączany lub wyłączany, spróbuj za chwilę
run-preparing = Przygotowanie trainera
run-launching = Uruchamianie gry
run-waiting = Czekanie na grę
run-waiting-for = Czekanie na { $exe }
run-process-choose = Wybierz proces
run-process-auto = Auto
run-process-running = Uruchomione
run-process-none = Brak programów z oknem
run-attaching = Ładowanie trainera
run-stopping = Zatrzymywanie trainera
run-stop = Stop
run-launch = Gra + trainer
run-play = Graj
run-play-alone = Uruchom bez modów
run-attach = Podłącz
run-start-game = Uruchom grę
run-start-first = Uruchom grę, potem Podłącz
run-quit-first = Zakończ Impulse, uruchom grę, a potem otwórz Impulse, gdy gra działa
run-running = { $exe } działa
run-enter = Enter
run-session = Sesja
run-last-session = Ostatnia sesja
run-active = Aktywne
run-hotkeys = Skróty
run-idle = Trainer wył. · mody dostępne po starcie
run-unconfirmed-title = Nowa wersja gry
run-unconfirmed-body = Trainer nie obsługuje jeszcze tej wersji gry. Do czasu aktualizacji trainera mody mogą nie działać. Uruchomić mimo to?
run-unconfirmed-skip = Zawsze uruchamiaj
run-ask-cancel = Anuluj
run-unconfirmed-play = Uruchom mimo to
run-unconfirmed-ask = Pytaj po aktualizacji gry
run-unconfirmed-ask-hint = pytaj przed uruchomieniem, gdy wersja gry jest nowsza niż obsługiwana przez trainer
run-elevate-title = Gra działa jako administrator
run-elevate-body = Impulse też musi działać jako administrator, żeby się do niej podłączyć, razem ze skrótami i nakładką.
run-elevate-restart = Uruchom ponownie jako administrator
run-restart-title = Najpierw zamknij grę
run-restart-body = Ten trainer działa tylko wtedy, gdy grę uruchamia Impulse. Zamknij ją i uruchom stąd.
run-risk-title = Ta gra ma system anti-cheat
run-risk-body = Jego pliki są w folderze gry. Impulse odczytuje pamięć gry, a nakładka może rysować w obrazie gry: anti-cheat może za to zbanować twoje konto. Graj tylko offline. Kontynuować na własne ryzyko?
run-rival-wait = Czekanie na zamknięcie { $app }
run-rival-close = Zamknij { $app }
run-rival-elevated = { $app } działa jako administrator: zamknij ręcznie, a potem uruchom ponownie
run-unstopped = Mody mogą zostać włączone do ponownego uruchomienia gry
run-ended = Sesja zatrzymana: { $why }

## Map

teleport-failed = Błąd teleportu: { $why }
map-failed-tag = [ Brak mapy ]
map-failed = Mapa niedostępna
map-failed-body = Nie udało się jej wczytać: { $why }.
map-title = Mapa
map-none = Brak interaktywnej mapy tej gry
map-link = Powiąż mapę
map-unlink = Odłącz mapę
map-own-name = Mapa { $number }
map-own-add = Dodaj własną mapę
map-own-about = Pusta siatka na własne pinezki. Zaczyna się tam, gdzie stoisz w grze.
map-own-create = Dodaj mapę
map-own-edit = Kliknij prawym, aby zmienić nazwę lub usunąć
map-own-rename = Nazwa mapy
map-own-save = Zapisz
map-own-delete = Usuń mapę…
map-own-delete-title = Usuń mapę
map-own-delete-ask = Usunąć mapę { $name } wraz ze wszystkimi pinezkami?
map-own-waits = Mapa zaczyna się tam, gdzie stoisz: wejdź do gry z uruchomionym Impulse
map-tie = Pokaż mnie na tej mapie
map-tie-start = Uruchom grę
map-tie-look = Wejdź do gry i rozejrzyj się
map-tie-put = Przeciągnij mnie tam, gdzie stoisz
map-tie-told = Niedokładnie? Przeciągnij numer. Potem odejdź dalej
map-tie-walk = Odejdź z tego miejsca
map-tie-walked = { $n } z { $far } m
map-tie-next = Wystarczy. Przeciągnij mnie tam, gdzie teraz stoisz
map-tie-check = To ty. Nie tu? Przeciągnij znacznik
map-tie-loose = Jeden punkt nie pasuje. Przeciągnij jego numer we właściwe miejsce
map-tie-mend = Popraw moją pozycję
map-untie = Nie pokazuj mnie na tej mapie
map-here = Jestem tutaj
map-here-hint = Stoisz przy tej pinezce: kilka takich miejsc i mapa pokaże twoją pozycję
map-link-title = Powiąż mapę
map-link-caption = Który tytuł pasuje do tej gry?
map-link-empty = Nie znaleziono gry o tej nazwie w katalogach map.
map-refresh = Odśwież
map-tour = Przewodnik po mapie
map-data = Dane
map-download-media = Pobierz media pinezek…
map-download-title = Media pinezek
map-download-region = Pobierz ten region…
map-download-whole = Cała mapa
map-download-pictures = Miniatury i oryginały
map-download-videos = Wideo
map-download-cached = W cache
map-download-missing = Niedostępne: { $count }
map-download-budget = Dostępne
map-download-estimate = Szac. rozmiar
map-download-unknown = Nieznany
map-download-rate = Prędkość
map-download-eta = Pozostało
map-download-parallel = Równoległe pobierania
map-download-volume = { $size } / ~{ $total }
map-download-speed = { $size }/s
map-download-seconds = ~{ $n } s
map-download-minutes = ~{ $n } min
map-download-hours = ~{ $n } h
map-download-empty = Brak mediów pinezek do pobrania
map-download-progress = Pliki: { $done } / { $total }
map-download-percent = { $percent }%
map-download-failed = Nie udało się pobrać: { $count }
map-download-full = Osiągnięto limit pobierania. Przed wznowieniem sprawdź dostępne miejsce w cache.
map-download-hint = Nie zamykaj mapy. Możesz wznowić później.
map-import-from = Importuj z { $source }
map-loading-tag = [ Ładowanie ]
map-loading = Ładowanie mapy
map-loading-body = Po pierwszym wczytaniu pinezki i kafelki mapy zostają na dysku.
map-search = szukaj miejsca, grupy lub słowa
map-search-in = szukaj tutaj
map-search-key = Ctrl F
map-search-clear = Wyczyść wyszukiwanie
map-unfinished = Mapa wciąż powstaje. Niektórych pinezek może brakować, a ich położenie może się zmienić.
map-view = Widok
map-view-everything = Wszystko
map-view-nothing = Nic
map-view-custom = Własny
map-view-count = { $view } ({ $count })
map-my-views = Moje widoki
map-view-save-current = Zapisz bieżący jako widok…
map-view-rename = Zmień nazwę
map-view-delete = Usuń
map-view-changed = Zmieniono ten widok
map-view-reset = Resetuj
map-view-update = Zaktualizuj
map-view-save-new = Zapisz jako nowy…
map-view-show-only = Pokaż tylko to
map-view-show-all = Pokaż wszystko
map-view-save = Zapisz widok
map-view-rename-title = Zmień nazwę widoku
map-view-name = Nazwa
map-view-cancel = Anuluj
map-view-keeps = Co zapisuje
map-view-groups = Grupy na mapie
map-view-found = Filtr znalezionych
map-view-all = Wszystkie
map-view-none = Brak
map-view-some = { $names } ({ $shown } z { $all })
map-view-kept = Zapisywane osobno dla każdej mapy, na tym komputerze.
map-found = Znaleziona
map-found-count = Znalezione
map-found-in = Znalezione · { $group }
map-found-percent = · { $percent }%
map-mark-found = Oznacz jako znalezioną
map-mark-all-found = Oznacz wszystkie jako znalezione
map-clear-found = Wyczyść znalezione
map-bulk-mark = Oznaczyć { $name } jako znalezione?
map-bulk-clear = Wyczyścić oznaczenia znalezionych w: { $name }?
map-results-groups = Grupy
map-results-list = Miejsca
map-manage-groups = Pokaż ukryte i puste grupy
map-results-only = Pokaż tylko pasujące grupy
map-unfound = Nieznalezione
map-back = Wróć do wszystkich grup
map-on-map = Na mapie
map-teleport = Teleportuj
map-teleportable-only = Tylko z teleportem
map-teleport-here = Teleportuj tutaj
map-autofind = Automatycznie oznaczaj znalezione
map-autofind-help = Uwzględnia też wysokość. Przy pinezce bez znanej wysokości zaczekaj 2 sekundy. Własne pinezki oznaczasz ręcznie
map-autofind-within = Odległość
map-teleport-height = Wysokość teleportu
map-teleport-height-hint = Dodawana do wysokości teleportu do pinezek i punktów mapy, w jednostkach gry
map-pin-here = Przypnij tutaj
map-pin-shot = Przypnij ze zrzutem
map-pin-there = Przypnij tam, gdzie patrzysz
map-pin-put = Postaw tam pinezkę
map-confirm-teleport = Potwierdź teleport
map-delete-pin = Usuń pinezkę
map-delete-pin-hint = Usuwa ją z Moich pinezek
map-confirm-delete = Potwierdź usunięcie
map-confirm-delete-hint = Naciśnij ponownie, aby usunąć na stałe
map-add-pin = Dodaj moją pinezkę tutaj
map-my-pin = Moja pinezka
map-my-pins = Moje pinezki
# Optional selector: $count
map-pin-name = Moja pinezka { $number }
map-name-field = nazwij pinezkę
map-note-field = notatka
map-no-pins = Aby dodać pinezkę, kliknij mapę prawym przyciskiem myszy.
map-group = Grupa
map-group-none = Brak grupy
map-group-pick = Wybierz grupę
map-group-search = Szukaj grupy
map-built-in = Wbudowane
map-my-map = Moja mapa
map-mine = Moja
map-group-new-in = Nowa grupa w: { $category }…
map-category-new = Nowa kategoria…
map-group-new = Nowa grupa
map-group-name = Nazwa
map-group-category = Kategoria
map-category-name = Nazwa nowej kategorii
map-group-color = Kolor
map-group-color-follows = Kolor kategorii
map-group-cancel = Anuluj
map-group-save = Zapisz grupę
map-icon = Ikona
map-icon-pick = Wybierz ikonę
map-icon-search = Szukaj ikony
map-icon-default = Domyślna
map-icon-upload = Prześlij…
map-my-icons = Moje ikony
map-my-icon = Moja ikona
map-regions = Regiony
map-layer-regions = Regiony
# Optional selector: $count
map-places = { $count ->
    [one] { $places } miejsce
    [few] { $places } miejsca
    [many] { $places } miejsc
   *[other] { $places } miejsca
}
map-no-matches = Brak wyników. Spróbuj wpisać nazwę grupy lub krótsze słowo.
map-empty-view = Brak miejsc pasujących do tego widoku.
map-show-more = Pokaż jeszcze { $count }
map-nearby = W pobliżu
map-copy = Kopiuj
map-copied = Skopiowano
map-hide-group = Ukryj całą grupę { $group } na mapie
map-hide-group-hint = Użyj ikony oka w zakładce Grupy, aby pokazać ukryte grupy
map-this-pin = Ta pinezka
map-pin-hide = Ukryj tę pinezkę
map-pin-hide-hint = Znika z mapy i z liczników
map-pin-unhide = Pokaż tę pinezkę
map-pin-unhide-hint = Wraca na mapę i do liczników
map-pin-copy = Utwórz własną kopię
map-pin-copy-hint = Ukrywa oryginał i dodaje twoją kopię do tej grupy
map-add-media = Dodaj media
map-media-remove = Usuń
map-hidden-pins = Ukryte pinezki
map-pin-drag = Alt + przeciągnij, by przenieść
map-video = Wideo
map-video-no-av1 = Windows wymaga darmowego rozszerzenia do odtwarzania wideo AV1
map-video-get-av1 = Pobierz AV1 Video Extension
map-photo = Zdjęcie
map-layer-labels = Nazwy miejsc
map-layer-clusters = Łącz sąsiednie pinezki
map-layer-mini-clusters = Także na minimapie
map-layer-rises = Wysokości w pobliżu
map-axis-x = X
map-axis-y = Y
map-axis-z = Z
map-open = Otwórz mapę
map-sidebar = Przełącz pasek boczny
map-media = Media
map-follow = Śledź gracza
map-zoom-in = Przybliż
map-zoom-out = Oddal
map-layers = Warstwy
map-style = Styl mapy
map-show-on-map = Pokaż na mapie
map-player = Gracz
map-player-accent = Akcent motywu
map-player-size = Rozmiar
map-player-small = Mały
map-player-medium = Średni
map-player-large = Duży
map-player-shape = Kształt
map-player-crosshair = Celownik
map-player-arrow = Strzałka
map-player-dot = Kropka
map-player-cone = Stożek kierunku
map-player-cone-off = Wył.
map-player-cone-short = Krótki
map-player-cone-long = Długi
map-more = Więcej
map-keys-game = W aktywnym oknie gry
map-pin-off = Uruchom grę, żeby przypiąć swoją pozycję
map-follow-off = Uruchom grę, żeby śledzić
map-teleport-off = Uruchom grę, żeby teleportować
map-teleport-no-height = Trainer nie podał jeszcze twojej wysokości
map-this-spot = To miejsce
map-pin-name-new = Moja pinezka { $number }
map-teleported = Teleportowano
map-pin-deleted = Usunięto pinezkę
map-imported = Zaimportowano
map-import-counts = Znalezione: { $found } · nowe pinezki: { $added } · zaktualizowane: { $updated }
map-import-failed = Nie zaimportowano: { $why }
map-pack-export = Eksportuj paczkę…
map-pack-import = Importuj paczkę…
map-pack-export-title = Eksportuj paczkę
map-pack-import-title = Importuj paczkę
map-pack-name = Nazwa
map-pack-author = Autor
map-pack-description = Opis
map-pack-holds = Co zawiera
map-pack-counts = Pinezki: { $pins } · grupy: { $groups } · kategorie: { $categories } · ukryte: { $hidden }
map-pack-size = Rozmiar ok. { $size }
map-pack-with-progress = Z moim postępem
map-pack-with-views = Z moimi widokami ({ $count })
map-pack-views = Widoki: { $count }
map-pack-take-progress = Z postępem z paczki (tylko dodaje znalezione)
map-pack-save = Eksportuj…
map-pack-take = Importuj
map-pack-restore = Przywróć
map-pack-cancel = Anuluj
map-pack-pick = Wybierz paczkę
map-pack-file = Paczka mapy
map-pack-saved = Wyeksportowano paczkę
map-pack-not-saved = Nie wyeksportowano: { $why }
map-pack-taken = Zaimportowano paczkę
map-pack-restored = Przywrócono Moją mapę
map-pack-unreadable = To nie jest paczka albo plik jest uszkodzony
map-pack-by = Autor: { $author } · wersja { $revision }
map-pack-revision = Wersja { $revision }
map-pack-elsewhere = Ta paczka jest do mapy { $map }: otwórz tamtą mapę, żeby ją zaimportować.
map-pack-own = Twoja własna mapa: Moja mapa wróci do tej wersji.
map-pack-newer = Aktualizuje paczkę, którą już masz (wersja { $revision }).
map-pack-older = Starsza niż ta, którą już masz (wersja { $revision }).
map-pack-same = Masz już tę wersję.
map-pack-remove = Usuń paczkę
map-pack-remove-again = Naciśnij ponownie, aby usunąć
map-pack-not-removed = Nie usunięto: { $why }
map-pack-pin-copy-hint = Możesz ją edytować; ta zostaje w swojej paczce
map-pin-show-anyway = Pokaż mimo to
map-pin-show-anyway-hint = Wraca na mapę, mimo że paczka ją ukrywa
map-pin-hidden-by = Ukryta przez: { $who }
map-hidden-by-you = ciebie
map-actions = Akcje
map-group-new-here = Nowa grupa tutaj…
map-show-all = Pokaż wszystkie
map-hide-all = Ukryj wszystkie
map-group-show = Pokaż na mapie
map-group-hide = Ukryj na mapie
map-mark-unfound = Oznacz jako nieznalezioną
map-group-edit = Edytuj grupę…
map-group-edit-title = Edytuj grupę
map-group-delete = Usuń grupę…
map-group-delete-title = Usuń grupę
map-group-delete-ask = Usunąć grupę { $name }? Jej pinezki zostaną w Moich pinezkach.
map-category-edit = Edytuj kategorię…
map-category-new-title = Nowa kategoria
map-category-edit-title = Edytuj kategorię
map-category-save = Zapisz kategorię
map-category-delete = Usuń kategorię…
map-category-delete-title = Usuń kategorię
map-category-delete-ask = Usunąć kategorię { $name } i jej grupy? Ich pinezki zostaną w Moich pinezkach.
map-pin-delete = Usuń pinezkę…
map-pin-delete-ask = Usunąć pinezkę { $name } na stałe?
map-delete = Usuń
map-pack-turn-on = Włącz
map-pack-turn-off = Wyłącz
map-pack-remove-menu = Usuń paczkę…
map-pack-remove-ask = Usunąć paczkę { $name }? Twoje oznaczenia znalezionych pinezek zostaną.
map-pack-remove-yes = Usuń
map-fold-all = Zwiń wszystko
map-unfold-all = Rozwiń wszystko
map-new = Nowe
map-list-which = Które pinezki
map-list-all = Wszystkie
map-list-from-packs = Z paczek
map-pack-details = Szczegóły…
map-pack-compare = Porównaj na mapie
map-compare-original = Oryginał
map-compare-with-packs = Z paczkami
map-pack-changes = Co zmienia ta paczka
map-pack-added = Dodane
map-pack-hidden = Ukryte
map-pack-replaced = Zastąpione kopiami z paczki
map-pack-files = Pliki
map-pack-in-group = { $category } / { $group }
map-pack-groups-pins = { $groups ->
    [one] 1 grupa
    [few] { $groups } grupy
    [many] { $groups } grup
   *[other] { $groups } grupy
} · { $pins ->
    [one] 1 pinezka
    [few] { $pins } pinezki
    [many] { $pins } pinezek
   *[other] { $pins } pinezki
}
map-pack-pins = { $count ->
    [one] 1 pinezka
    [few] { $count } pinezki
    [many] { $count } pinezek
   *[other] { $count } pinezki
}
map-pack-files-count = { $icons ->
    [one] 1 ikona
    [few] { $icons } ikony
    [many] { $icons } ikon
   *[other] { $icons } ikony
} · { $media ->
    [one] 1 plik multimedialny
    [few] { $media } pliki multimedialne
    [many] { $media } plików multimedialnych
   *[other] { $media } pliku multimedialnego
}
map-with-key = { $name } ({ $key })
map-keys-map = Na mapie
map-find = Szukaj
map-sidebar-key = Ctrl B
map-follow-key = F
map-found-key = M
map-teleport-key = T
map-media-turn = Przełącz media
map-media-turn-key = Shift ← →
map-turn = Obróć mapę
map-turn-key = Q E · Ctrl lub przeciągnij kółkiem
map-north = Północ na górze
map-north-key = N
map-route-track = Śledź
map-route-track-key = R
map-route-stop-tracking = Przestań śledzić
map-route-next = Następna nieznaleziona
map-route-nearest = Śledź najbliższą nieznalezioną
map-sort = Sortuj
map-sort-default = Domyślnie
map-sort-nearest = Najbliższe
map-route-stop = Stop
map-route-off = Uruchom grę, żeby śledzić.
map-route-waiting = Oczekiwanie na twoją pozycję
map-side-n = Pn
map-side-ne = PnW
map-side-e = W
map-side-se = PdW
map-side-s = Pd
map-side-sw = PdZ
map-side-w = Z
map-side-nw = PnZ

## Overlay

overlay-dock-mods = Mody
overlay-dock-map = Mapa
overlay-dock-session = Sesja
overlay-dock-minimap = Minimapa
overlay-dock-nearby = W pobliżu
overlay-dock-toasts = Powiadomienia
# overlay-dock-hide = { $dock }: hide
overlay-dock-full = Pełny ekran
overlay-dock-restore = Wyjdź z pełnego ekranu
overlay-nearby-sample-name = Przykładowa pinezka
overlay-nearby-sample-group = Jej grupa
overlay-nearby-sample-note = Tutaj pojawia się opis pinezki, maksymalnie dwie linie.
overlay-nearby-picture = Pokaż zdjęcie
overlay-nearby-description = Pokaż opis
overlay-nearby-hotkey = Pokaż skróty
overlay-nearby-hide-after = Ukryj okienko po
overlay-nearby-never = Nigdy
overlay-nearby-seconds = { $n } s
overlay-nearby-radius = Promień
overlay-nearby-metres = ~{ $n } m
overlay-minimap-tag = [ Minimapa ]
overlay-no-live-map = Brak pozycji
overlay-no-live-map-hint = Minimapa śledzi pozycję gracza w grach z mapą, jeśli uruchomiony trainer potrafi odczytać tę pozycję.
overlay-ready = Nakładka gotowa
overlay-ready-open = Naciśnij, aby otworzyć
overlay-pin-saved = Zapisano pinezkę
overlay-mod-changed = Zmiana moda
world-focus = Pinezka na celowniku
# outdated, English now: Moving a pin
world-editing = Przenoszenie pinezki - pojedyncze klawisze
world-found = Oznacz jako znalezioną
world-unfound = Odznacz
world-track = Śledź
world-edit = Przenieś
world-left = W lewo
world-right = W prawo
world-up = Wyżej
world-down = Niżej
world-far = Dalej
world-near = Bliżej
world-fast = Szybciej
world-save = Zapisz
world-confirm = Naciśnij ponownie, aby usunąć
world-deleted = Usunięto pinezkę
world-retry = Mapa nie jest gotowa. Spróbuj ponownie
world-found-help = oznacza pinezkę na celowniku jako znalezioną; drugie naciśnięcie cofa
world-track-help = śledzi pinezkę na celowniku; drugie naciśnięcie zatrzymuje
world-travel-help = przenosi do pinezki na celowniku
world-edit-help = przenosi własną pinezkę bez otwierania mapy
world-on-map-help = otwiera mapę nakładki na pinezce na celowniku
world-side-help = o 10 cm
world-height-help = o 10 cm
world-depth-help = o 10 cm wzdłuż podłoża
world-fast-help = przytrzymaj, aby przesuwać co 1 m
world-save-help = zapisuje nowe miejsce
world-cancel-help = zostawia pinezkę tam, gdzie była
world-delete-help = naciśnij dwukrotnie
world-sidebar-key = Ctrl P
world-off = Wyświetlaj pinezki z mapy prosto w grze, z nazwą i odległością.
world-turn-on = Włącz
world-show = Pokaż pinezki
world-show-help = pokazuje lub ukrywa pinezki w grze
world-style = Wygląd
world-style-round = Okrągły
world-style-flag = Flaga
world-style-icon = Ikona
world-style-diamond = Romb
world-solid = 3D
world-solid-medal = Medalion
world-solid-beacon = Słup światła
world-solid-chevrons = Szewrony
world-size = Rozmiar
world-dynamic = Mniejsze wraz z odległością
world-grouping = Grupuj pinezki
world-walls = Za ścianami
world-walls-help = Widoczność pinezki. 100% wyłącza zanikanie
world-menus = Ukryj w menu
world-density = Gęstość
world-few = Mało
world-normal = Normalnie
world-everything = Wszystko
world-shortcuts = Klawisze przy pinezce
world-game = Ta gra
world-distant = Daleki
world-medium = Średni
world-tracked = Śledzony
world-camp = Obóz
world-look = Zobacz w grze
world-look-back = Wróć do nakładki
world-names = Etykiety
world-names-sights = Na celowniku
world-names-near = W pobliżu
world-names-all = Wszystkie
world-brief = Tylko odległość
world-keys-bar = Pasek
world-keys-wheel = Koło
world-wheel = Koło pinezki
world-wheel-help = przytrzymaj nad pinezką, wskaż akcję i puść
world-hold = Tylko podczas przytrzymania CTRL+SHIFT
world-moving = Przenosisz { $name }
world-moved = { $along } m w poziomie, { $up } m w pionie
world-names-help = W pobliżu oznacza do 20 m
world-level-help = Stoją na twojej wysokości
world-aim-help = Jeśli postać zasłania środek ekranu
world-behind-help = Tryb auto sam to wykrywa, gdy stoisz w miejscu i się rozglądasz. Ustaw ręcznie, jeśli strzałka jest przesunięta
overlay-world = Pinezki w świecie
overlay-world-radius = Promień
overlay-world-most = Maks. pinezek naraz
overlay-world-heightless = Pinezki bez wysokości
overlay-world-aim = Celuj powyżej środka
overlay-world-behind = Kamera za tobą
overlay-world-behind-auto = auto
overlay-world-behind-told = Kamera { $n } m za tobą
overlay-world-find = Znajdź ponownie
overlay-world-needs = Kamera: wymaga trainera lub mapy pokazującej twoją pozycję
overlay-world-waits = Kamera: czeka na grę
overlay-world-looks = Kamera: szukanie
overlay-world-sees = Kamera: znaleziono
overlay-world-unfound = Nie znaleziono kamery
overlay-world-off = Pinezki w świecie są wyłączone
overlay-world-unfound-help = { $key } → Mapa → Pinezki w świecie
overlay-world-turn = Rozejrzyj się przez kilka sekund
overlay-world-found = Znaleziono kamerę
overlay-world-tie = Pokaż, gdzie stoisz
overlay-tie-far = Wystarczy
overlay-world-aiming = { $key } anuluje
overlay-world-nowhere = Nie ma tam czego przypiąć
overlay-world-inside = Wymaga trybu nakładki „W grze”
overlay-world-no-depth = Nie działa w tej grze
overlay-mod-refused = Nie zastosowano
overlay-collection-on = { $count ->
    [one] { $count } mod wł.
    [few] { $count } mody wł.
    [many] { $count } modów wł.
   *[other] { $count } moda wł.
}
overlay-toasts-show-for = Wyświetlaj przez
overlay-toasts-sample-map = Przykładowa mapa
overlay-toasts-sample-mod = Przykładowy mod
overlay-mods-numbers = Pokaż numery
overlay-mods-hotkeys = Pokaż skróty
overlay-mode = Tryb
overlay-mode-hint = w grze nakładka jest rysowana w obrazie gry, jeśli gra na to pozwala, a gra zachowuje fokus
overlay-mode-over = Na wierzchu
overlay-mode-in-game = W grze
overlay-dll = Nakładka w grze
overlay-dll-downloading = pobieranie...
overlay-dll-missing = pobierze się przy pierwszym użyciu w grze
overlay-dll-failed = nie pobrano, { $why }
overlay-dll-downloaded = Pobrano nakładkę
overlay-dll-updated = Nowa wersja nakładki
overlay-dll-note = Antywirus może o to zapytać
overlay-unavailable = Nakładka w grze niedostępna
overlay-unavailable-body = Wygląda na to, że nakładka w grze nie działa dla tej gry pod Proton. Użyj zamiast tego panelu zdalnego: na telefonie albo w przeglądarce nakładki Steam (Shift+Tab).
overlay-other-gpu = Impulse i gra działają na różnych kartach graficznych. Aby używać trybu „W grze”, wybierz kartę gry dla Impulse w ustawieniach grafiki Windows.
overlay-unavailable-off = Wyłącz nakładkę dla tej gry
overlay-unavailable-ok = OK
overlay-hotkey = Skrót
# outdated, English now: keyboard or mouse, only while the game is in front
overlay-hotkey-hint = połączenie klawiszy takich jak Ctrl, Shift lub Alt z jednym innym klawiszem, nieużywane przez inne aplikacje ani mody; skrót jest zajęty tylko w aktywnym oknie gry
overlay-minimap-hotkey = Skrót minimapy
overlay-minimap-hotkey-hint = pokazuje lub ukrywa minimapę; skrót jest zajęty tylko w aktywnym oknie gry
overlay-zoom-in-hotkey = Przybliż minimapę
overlay-zoom-in-hotkey-hint = przybliża minimapę; skrót jest zajęty tylko w aktywnym oknie gry
overlay-zoom-out-hotkey = Oddal minimapę
overlay-zoom-out-hotkey-hint = oddala minimapę; skrót jest zajęty tylko w aktywnym oknie gry
overlay-mark-nearby-hotkey = Oznacz pobliską jako znalezioną
overlay-mark-nearby-hotkey-hint = oznacza pobliską pinezkę jako znalezioną
overlay-show-nearby-hotkey = Pokaż pobliską na mapie
overlay-show-nearby-hotkey-hint = otwiera mapę nakładki na pobliskiej pinezce
overlay-teleport-nearby-hotkey = Teleportuj do pobliskiej
overlay-teleport-nearby-hotkey-hint = przenosi do pobliskiej pinezki, jeśli trainer na to pozwala
overlay-teleport-back-hotkey = Teleportuj z powrotem
overlay-teleport-back-hotkey-hint = cofa w miejsce sprzed ostatniego teleportu
overlay-track-next-hotkey = Śledź kolejną nieznalezioną
overlay-track-next-hotkey-hint = śledzi najbliższą nieznalezioną pinezkę, a przy kolejnym naciśnięciu następną
overlay-dock-tracking = Śledzenie
overlay-tracking-sample = Kliknij „Śledź tę pinezkę”, aby ją tu śledzić
overlay-teleported-back = Poprzednie miejsce
overlay-back = Wróć
overlay-settings = Ustawienia nakładki
overlay-heading-up = Minimapa obraca się z tobą
overlay-minimap-nearby = Wyróżnij pobliską pinezkę
overlay-exclusive-title = Wyłączny pełny ekran
overlay-exclusive-body = W trybie wyłącznego pełnego ekranu nakładka może się nie pojawić, a gra może się zminimalizować. Nakładka działa najlepiej w trybie okna bez ramek. Można go włączyć w ustawieniach obrazu w grze.
overlay-exclusive-chip = Wyłączny pełny ekran: wybierz okno bez ramek
overlay-exclusive-skip = Nie pokazuj więcej
overlay-exclusive-ok = OK
overlay-exclusive-ask-hint = pytaj, gdy nakładka otwiera się nad grą w trybie wyłącznego pełnego ekranu

## Settings

settings = Ustawienia
settings-find = Szukaj w ustawieniach
settings-find-none = Brak pasujących ustawień
settings-appearance = Wygląd
settings-sources = Źródła
settings-overlay = Nakładka
settings-hotkeys = Skróty
settings-app = Ogólne
settings-resources = Zasoby
settings-sync = Synchronizacja
settings-plugins = Wtyczki
settings-about = Info
sources-account = Konto
sources-signed-in = Zalogowano
sources-signed-out = Nie zalogowano
sources-signed-out-hint = Wymagane do trainerów i map.
sources-signing-in = Logowanie...
sources-sign-out = Wyloguj się
sources-sign-out-failed = Nie wylogowano, { $why }
sources-off-kept = Po wyłączeniu jego trainery znikają ze wszystkich gier. Zapisane z nimi dane zostają.
sources-last-on = Jeden silnik musi zostać włączony
sources-held = Najpierw zatrzymaj sesję
accent = Akcent
accent-hint = Wyróżnia zaznaczenia i aktywne kontrolki
sidebar = Pasek boczny
sidebar-hint = co wyświetlać obok nazwy gry
sidebar-number = Numer
sidebar-thumbnail = Miniatura
badges = Znaczniki
badges-hint = trainery gry przy dwóch włączonych silnikach
badges-text = Tekst
badges-dots = Kropki
badges-hidden = Ukryte
panels = Panele
panels-hint = mapa i sesja nad modami lub obok nich
panels-top = Góra
panels-side = Bok
banner = Baner gry
banner-hint = Grafika gry za jej tytułem
language = Język
language-hint = język interfejsu Impulse
language-system = Systemowy
language-option = { $name } ({ $percent }%)
language-override = Nadpisano
language-folder = Otwórz folder
language-folder-tip = Otwórz folder locales z plikami tłumaczeń
language-export = Eksportuj
language-export-tip = Zapisz plik tego języka, żeby przetłumaczyć brakujące teksty bez nadpisywania
language-reload = Przeładuj
language-reload-tip = Przeładuj pliki tłumaczeń z dysku
close-to-tray = Do zasobnika
close-to-tray-hint = zamknięcie okna nie wyłącza Impulse; opcja „Zakończ” jest w menu ikony obok zegara
hide-from-capture = Ukryj w nagraniach
hide-from-capture-hint = okna Impulse nie widać na zrzutach ekranu, nagraniach ani streamach
hide-from-capture-inside = ukrywa tylko okno: nakładka w grze nadal się nagrywa
proxy = Proxy
proxy-hint = dla pobrań, aktualizacji i Drive; puste używa ustawień systemu
proxy-placeholder = host:port
proxy-refused = Nieprawidłowy adres proxy: w użyciu zostaje poprzedni
folder-path = ścieżka folderu
folder-select = Wybierz folder
folder-choices = Znalezione foldery
settings-sounds = Dźwięki
sounds-toggle-on = Włączenie
sounds-toggle-on-hint = dźwięk o rosnącej wysokości po włączeniu moda
sounds-toggle-off = Wyłączenie
sounds-toggle-off-hint = dźwięk o opadającej wysokości po wyłączeniu moda
sounds-slider = Suwaki
sounds-slider-hint = krótki klik przy każdym kroku suwaka, także podczas przeciągania
sounds-number = Liczby
sounds-number-hint = krótki klik przy zmianie wartości
sounds-button = Przyciski
sounds-button-hint = klik po użyciu moda uruchamianego przyciskiem
sounds-selection = Wybór
sounds-selection-hint = dźwięk po wybraniu innej opcji
sounds-rejected = Nie zastosowano moda
sounds-rejected-hint = dźwięk, gdy trainer odrzuci zmianę
sounds-listen = Odsłuchaj
sounds-choose = Ustaw własny dźwięk z pliku WAV
sounds-reset = Przywróć domyślny dźwięk
sounds-refused = to nie jest plik WAV albo jest większy niż 1 MB
sounds-prompt = Wybierz plik WAV

## Look

look-preset = Szablony
look-preset-hint = Wczytaj lub zapisz wygląd
look-preset-default = Domyślny
look-preset-hud = Acid HUD
look-preset-web = Web
look-preset-winter = Nowy Rok
look-name = Nazwa
look-save = Zapisz
look-rename = Zmień nazwę
look-delete = Usuń
look-refused-name = Podaj nazwę
look-refused-full = Za dużo zapisanych wyglądów: usuń jeden
look-refused-big = Za duży, żeby zapisać
look-accent-auto = Auto
look-mode = Tryb
look-mode-hint = Ciemny lub jasny
look-mode-dark = Ciemny
look-mode-light = Jasny
look-style = Styl
look-style-hint = Miękki albo wersaliki i ramki w stylu HUD
look-style-soft = Miękki
look-style-hud = HUD
look-surface = Powierzchnia
look-surface-hint = Jak panele układają się na stronie
look-surface-flat = Płaska
look-surface-subtle = Subtelna
look-surface-glass = Szklana
look-stage = Tło
look-stage-hint = Co znajduje się pod wszystkim
look-stage-plain = Jednolite
look-stage-clean = Czyste
look-stage-noisy = Ziarniste
look-stage-grid = Siatka
look-stage-image = Obraz
look-stage-video = Wideo
look-stage-snow = Śnieg
look-media = Plik
look-media-none = Brak pliku
look-media-choose = Wybierz plik
look-blur = Rozmycie
look-blur-hint = Na obrazie, w px
look-fps = Maks. fps
look-fps-hint = Klatki na sekundę rysowanego wideo
look-dim = Przyciemnienie
look-dim-hint = Ile koloru strony je przykrywa
look-density = Gęstość
look-density-hint = Ile miejsca zajmują kontrolki
look-density-compact = Kompaktowa
look-density-comfortable = Wygodna
look-density-spacious = Przestronna
look-motion = Ruch
look-motion-hint = Jak dużo elementów interfejsu się porusza
look-motion-none = Brak
look-motion-reduced = Ograniczony
look-motion-full = Pełny
look-speed = Prędkość przewijania
look-speed-hint = Skok kółka myszy. 100% to ustawienie z Windows
look-smooth = Płynne przewijanie
look-smooth-hint = Łagodne przewijanie kółkiem myszy przy opcji „Pełny” (0 = wył.)
look-theme = Motyw
look-layout = Układ
look-color = Kolor
look-details = Szczegóły
look-advanced = Zaawansowane
look-lightness = Jasność akcentu
look-lightness-hint = Jak jasny jest wybrany kolor
look-chroma = Nasycenie akcentu
look-chroma-hint = Jak żywy jest kolor
look-hue = Odcień akcentu
look-hue-hint = Położenie na kole barw
look-contrast = Kontrast
look-contrast-hint = Jak wyraźnie odcinają się tekst i obramowania
look-ground = Podkład
look-ground-hint = Jasność tła strony
look-lift = Uniesienie
look-lift-hint = Jak mocno panele odróżniają się od strony
look-pop-lift = Uniesienie okienek
look-pop-lift-hint = To samo dla menu i okien dialogowych
look-tint = Zabarwienie
look-tint-hint = Domieszka odcienia akcentu w szarościach
look-veil = Krycie
look-veil-hint = Własny kolor panelu nad tym, co pod spodem
look-frost = Matowienie
look-frost-hint = Rozmycie pod panelem, w px
look-pop-veil = Krycie okienek
look-pop-veil-hint = To samo dla menu i okien dialogowych
look-pop-frost = Matowienie okienek
look-pop-frost-hint = Oraz ich rozmycie
look-lens = Soczewka
look-lens-hint = Jak mocno krawędź załamuje obraz pod spodem
look-radius = Zaokrąglenie
look-radius-hint = Promień zaokrąglenia rogów, w px
look-text = Rozmiar tekstu
look-text-hint = Tekst główny, w px
look-nose = Wskaźnik
look-nose-hint = Okienko wskazuje swój cel
look-font = Czcionka interfejsu
look-mono = Czcionka mono
look-font-default = Domyślna
look-font-list = Zainstalowane czcionki
look-colors = Kolory
look-colors-hint = #RRGGBB, puste wylicza automatycznie
look-color-page = Strona
look-color-text = Tekst
look-color-success = Sukces
look-color-warning = Ostrzeżenie
look-color-danger = Błąd
look-color-info = Info
look-color-unset = Wyliczany
look-file = Plik motywu
look-file-hint = Wygląd jako JSON
look-copy = Kopiuj JSON
look-paste = Wklej JSON
look-reset = Resetuj

## Remote

remote = Panel zdalny
remote-open = Panel zdalny: sterowanie Impulse z telefonu
remote-switch = Dostęp z telefonu
remote-hint = sterowanie Impulse z telefonu w tej samej sieci
remote-map-media = Udostępniaj zdjęcia z mapy
remote-map-media-hint = pozwala sparowanym urządzeniom wyświetlać zdjęcia własnych pinezek i tych z paczek
remote-address = Adres
remote-address-hint = wystarczy zeskanować kod aparatem telefonu; kod jest jednorazowy i zmienia się co pięć minut
remote-copy-link = skopiuj link parowania
remote-failed = brak adresu sieciowego dla panelu
remote-network = Sieć
remote-network-hint = ta, z której korzysta telefon
remote-network-auto = Automatycznie
remote-network-auto-on = Automatycznie ({ $network })
remote-network-adapter = { $adapter } · { $address }
remote-network-lost = Teraz niedostępna na tym komputerze
remote-network-lost-on = Teraz niedostępna na tym komputerze: działa w sieci { $network }
remote-devices = Urządzenia
remote-devices-hint = sparowane telefony i przeglądarki; po cofnięciu dostępu urządzenie od razu się rozłącza
remote-no-devices = brak sparowanych urządzeń
remote-device = urządzenie { $number }
# $client: the app or browser it paired through, by its own name (Chrome, Impulse).
remote-device-via = { $client } · urządzenie { $number }
remote-unknown-device = Przeglądarka
remote-revoke = Cofnij
remote-trust = Panel działa przez nieszyfrowane HTTP. Każdy w tej sieci może podejrzeć przesyłane dane, dlatego z panelu należy korzystać tylko w zaufanej sieci.
remote-blocked = Zapora Windows blokuje telefony
remote-blocked-body = Zezwól Impulse w sieciach prywatnych: Windows poprosi o uprawnienia administratora.
remote-allow = Zezwól w zaporze
remote-allowing = Czekanie na Windows
remote-allow-failed = Nie dodano reguły zapory: szczegóły w logu.
remote-public = Ta sieć jest publiczna
remote-public-body = Windows blokuje telefony w sieci publicznej: zmień ją na prywatną, jeśli jej ufasz.
remote-network-settings = Ustawienia sieci
remote-app = Impulse na Androida
remote-app-body = Skanuje kod i utrzymuje włączony ekran
remote-app-get = Pobierz aplikację
remote-tips = Gdy telefon się nie łączy
remote-tip-network = Telefon i komputer muszą być w tej samej sieci. Połączenie nie zadziała przez dane komórkowe, sieć Wi-Fi dla gości ani VPN.
remote-tip-firewall = Zapora Windows może zablokować Impulse bez ostrzeżenia, zwłaszcza w sieci publicznej. Zmień profil sieci na prywatny albo dodaj Impulse do wyjątków: Zabezpieczenia Windows → Zapora i ochrona sieci → Zezwalaj aplikacji na dostęp przez zaporę.
remote-tip-isolation = Niektóre routery blokują połączenia między urządzeniami Wi-Fi (izolacja AP lub klientów). Wyłącz tę opcję albo użyj innej sieci.
remote-tip-tailscale = Gdy Tailscale działa na obu urządzeniach, wybierz jego adres w sekcji Sieć.
remote-note-changed = Lista się zmieniła. Spróbuj ponownie.
remote-note-not-live = Najpierw uruchom grę.
remote-note-unsaved = Ustawienie mapy się zmieniło, ale nie udało się go zapisać na komputerze. Spróbuj ponownie.
remote-note-busy = Trwa inna sesja albo trainer jeszcze nie działa.
remote-start-busy = Trwa inna sesja.
remote-start-not-installed = Nie zainstalowano na tym komputerze.
remote-start-no-trainer = Trainer nie jest jeszcze wczytany.
remote-start-not-running = Najpierw uruchom grę na komputerze.
remote-run-ended = Sesja zatrzymana: { $why }. Mody mogą zostać włączone do ponownego uruchomienia gry.

## Plugins

plugins-install = Instaluj
plugins-install-hint = folder lub archiwum .zip z plikiem manifest.json; przed instalacją trzeba zatwierdzić listę dozwolonych adresów
# outdated, English now: Choose a folder
plugins-folder = Folder
# outdated, English now: Choose a .zip
plugins-zip = ZIP
plugins-pick-folder = Wybierz folder wtyczki
plugins-pick-zip = Wybierz .zip wtyczki
# plugins-safe = Plugins are off for this start
# plugins-access = Permissions
# plugins-items = Contributions
# plugins-upgrade = Made for another version of Impulse
# plugins-upgrade-hint = Install it again to get one that works here. Your settings stay.
# outdated, English now: No plugins yet
plugins-none = brak zainstalowanych wtyczek
plugins-approve-title = Zainstalować { $name } { $version }?
plugins-replaces = zastępuje wersję { $version }
plugins-hosts = Pobiera z
plugins-links = Otwiera linki do
plugins-no-hosts = brak
plugins-new = Nowy
# outdated, English now: Check the requested access. A plugin can send data it reads to the listed hosts. Install only plugins you trust.
plugins-sandbox = Wtyczka działa w izolacji i ma dostęp tylko do wymienionych adresów. Warto instalować wyłącznie zaufane wtyczki.
plugins-approve = Zatwierdź
plugins-cancel = Anuluj
plugins-version = wersja { $version }, zajmuje { $size }
plugins-remove = Usuń
# plugins-storage = Saved data: { $size }. Disable the plugin to clear its data.
# plugins-clear-storage = Clear
# plugins-first = Move to front
plugins-value = wartość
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

media-pictures = Obrazy
media-pictures-hint = grafiki gier i zdjęcia przypisane do pinezek
media-tiles = Kafelki map
media-tiles-hint = podkłady wczytanych map
media-videos = Wideo
media-videos-hint = nagrania przypisane do pinezek
resources-reading = Sprawdzanie rozmiaru…
resources-in-use = Zajęte miejsce
resources-in-use-hint = wszystkie dane zapisane przez Impulse na tym komputerze
resources-clear = Wyczyść
resources-on-restart = Po restarcie
resources-clears-on-restart = Do usunięcia po restarcie
resources-clear-caches = Wyczyść cache
resources-clear-caches-hint = dane z sekcji poniżej nie zostaną usunięte
resources-clear-all = Wyczyść wszystko
resources-limit = Limit mediów
resources-limit-hint = po przekroczeniu limitu najpierw znikają pliki, których najdłużej nie używano
resources-limit-500m = 500 MB
resources-limit-1g = 1 GB
resources-limit-2g = 2 GB
resources-limit-5g = 5 GB
resources-limit-10g = 10 GB
resources-limit-none = Brak
resources-kept = Bez zmian
resources-progress = Postęp na mapach
resources-progress-hint = znalezione i własne pinezki
resources-synced = zsynchronizowane
resources-hotkeys = Skróty
resources-hotkeys-hint = przypisane skróty klawiszowe
resources-logs = Logi
resources-logs-hint = do dwóch plików; ich zawartość widać w panelu „Log”
resources-reset = Resetuj
resources-reset-title = Zresetuj skróty
resources-reset-ask = Wszystkie przypisane klawisze wrócą do domyślnych ustawień trainera.
resources-data-folder = Folder danych
resources-open = Otwórz
resources-map-delete = Usuń
resources-map-shown = Na ekranie
resources-delete-title = Usunąć dane tej mapy?
resources-delete-ask = { $name }: twój postęp, własne pinezki, grupy i paczki znikną z tego komputera.
resources-unused = Nieużywane zdjęcia i klipy
resources-unused-hint = żadna pinezka ich nie używa
resources-clean-up = Wyczyść
resources-bytes = { $size } B
resources-kilobytes = { $size } KB
resources-megabytes = { $size } MB
resources-gigabytes = { $size } GB
resources-terabytes = { $size } TB
uninstall-title = Odinstaluj Impulse
uninstall-hint = aplikacja i wszystko, co przechowuje na tym komputerze
uninstall = Odinstaluj
uninstall-body = Impulse zamknie się i usunie razem ze wszystkim, co przechowuje na tym komputerze. Tego nie można cofnąć.
uninstall-data = Twoje mapy, skróty, ustawienia, logowania i pobrane pliki
uninstall-app = Aplikacja
uninstall-rule = Usuń regułę zapory dla panelu zdalnego
uninstall-rule-hint = Windows poprosi o zgodę.
uninstall-drive = Wyczyść kopię na Google Drive
uninstall-drive-hint = Synchronizacja zatrzyma się też na innych twoich komputerach. To, co już tam jest, zostanie.
uninstall-stays = Twoje gry, ich zapisy i Wand pozostaną nietknięte.
uninstall-step-copy = Przygotowywanie...
uninstall-step-rule = Oczekiwanie na Windows...
uninstall-step-drive = Czyszczenie Google Drive...
uninstall-denied = Windows nie pozwala Impulse usunąć własnego pliku. Uruchom Impulse jako administrator i spróbuj ponownie.
uninstall-failed = Nie udało się rozpocząć usuwania Impulse. Z tego komputera nic nie usunięto.
uninstall-rule-declined = Reguła zapory wymaga twojej zgody. Spróbuj ponownie albo odznacz ją, aby została.
uninstall-rule-failed = Nie udało się usunąć reguły zapory. Odznacz ją, aby została.
uninstall-drive-failed = Google Drive nie został całkowicie wyczyszczony. Spróbuj ponownie albo usuń zaznaczenie, aby zostawić resztę.
uninstall-in-use = Coś nadal używa pliku Impulse. Zamknij gry, w które grasz z Impulse, i naciśnij Ponów próbę. Anuluj zostawi resztę na miejscu.

## Log

log-title = Log
log-error = Błąd
log-warn = Uwaga
log-info = Info
log-debug = Debug
log-filter = filtruj log
log-follow = Śledź
log-copy-all = Kopiuj wszystko
log-copy = Kopiuj { $count }
log-copied = Skopiowano
log-clear = Wyczyść
log-folder = Folder
log-detail-empty = Kliknij wpis, aby zobaczyć i zaznaczyć całą treść

## About

about-version = Wersja { $version }
about-tagline = Darmowy i open source
about-intro = Impulse tworzy jedna osoba w wolnym czasie. Jest darmowy i ma otwarty kod. Gwiazdka, zgłoszenie błędu albo kawa pomagają go rozwijać.
about-github = GitHub
about-github-hint = czytaj kod, śledź wydania i zostaw gwiazdkę, żeby inni łatwiej go znaleźli
about-star = Gwiazdka
about-discord = Discord
about-discord-hint = zadaj pytanie, poproś o grę lub funkcję, porozmawiaj z innymi użytkownikami
about-join = Dołącz
about-bug = Znaleziono błąd?
about-bug-hint = otwórz zgłoszenie i opisz, co się stało i co miało się stać; pomaga Log z paska stanu
about-report = Zgłoś
about-support = Wesprzyj Impulse
about-support-hint = darmowy i z otwartym kodem; kawa płaci za czas poświęcony każdej aktualizacji
about-coffee = Postaw kawę
about-contact = Kontakt
about-contact-hint = w każdej innej sprawie lub w prywatnej: { $address }
about-email = E-mail

## Updates

update-title = Aktualizacje
update-state-idle = wersja { $version }
update-state-current = masz najnowszą wersję, { $version }
update-state-checking = sprawdzanie aktualizacji...
update-state-available = dostępna jest wersja { $version }
update-state-available-unreached = dostępna jest wersja { $version }, ale nie udało się połączyć z listą wydań
update-state-downloading = pobieranie wersji { $version }...
update-state-ready = wersja { $version } jest gotowa: uruchom Impulse ponownie, aby ją zainstalować
update-state-permission = Wersja { $version } jest gotowa. Naciśnij „Uruchom ponownie”, a Windows poprosi o zgodę na instalację.
update-check-failed = nie udało się połączyć z listą wydań
update-install-failed = nie udało się zainstalować aktualizacji
update-check = Sprawdź
update-changelog = Zmiany
update-channel = Kanał aktualizacji
update-channel-hint = wersje wstępne pojawiają się wcześniej i bywają niestabilne; powrót do stabilnych nigdy nie cofa wersji
update-channel-stable = Stabilny
update-channel-pre = Wstępny
update-auto = Sprawdzaj aktualizacje
update-auto-hint = przy starcie i co kilka godzin; pobierana jest tylko lista wydań, nic o tobie nie jest wysyłane
update-title-available = Dostępna aktualizacja
update-title-new = Co nowego w { $version }
update-from-to = z { $current } na { $latest }
update-later = Później
update-restart = Uruchom ponownie
update-close = Zamknij
update-busy = trainer jest uruchomiony: aktualizacja zainstaluje się po zamknięciu Impulse
update-at-quit = aktualizacja zainstaluje się po zakończeniu działania Impulse
update-no-notes = brak opisu wydania
update-chip-available = Aktualizacja { $version }
update-chip-downloading = Pobieranie...
update-ask-title = Uruchomić ponownie, aby zaktualizować do { $version }?
update-ask = W przeciwnym razie aktualizacja zainstaluje się po zamknięciu Impulse.
update-ask-permission = Folder z Impulse może zmieniać tylko administrator, więc Windows poprosi o zgodę. Przenieś Impulse.exe do innego folderu, a aktualizacje będą instalować się same.
update-changelog-hint = co zmieniło się w każdej wersji
update-open = Otwórz

## Help

help = Pomoc
help-filter = szukaj w pomocy
help-tour = Przewodnik
help-no-match = Brak wyników: zapytaj na Discordzie
tour-next = Dalej
tour-done = Gotowe
tour-back = Wstecz
tour-skip = Pomiń krok
tour-exit = Zakończ przewodnik
tour-missing = Tego elementu nie ma teraz na ekranie: pomiń krok lub zakończ przewodnik.
tour-onboarding-title = Pierwsze kroki
tour-onboarding-keywords = start początek podstawy przegląd gdzie przewodnik powitanie
tour-onboarding-search = Tutaj znajdziesz dowolną grę z trainerem albo wciśnij Ctrl K w dowolnym miejscu.
tour-onboarding-search-own = Tutaj znajdziesz swoje gry albo wciśnij Ctrl K w dowolnym miejscu.
tour-onboarding-add = Brakuje gry na liście? Dodaj ją tutaj, wskazując jej plik wykonywalny.
tour-onboarding-links = Dołącz na naszego Discorda po nowości, zgłaszaj błędy na GitHub lub wesprzyj rozwój Impulse.
tour-onboarding-log = Coś poszło nie tak? Log tutaj pokaże dlaczego. Dołącz go przy zgłaszaniu błędu.
tour-onboarding-hotkey = Kliknij pole skrótu, aby przypisać klawisz. Ikona klawiatury otwiera więcej przypisań.
tour-onboarding-hotkeys = Skróty działają podczas gry. Kliknij pole skrótu prawym przyciskiem, aby otworzyć opcje.
tour-onboarding-settings = Otwórz Ustawienia, żeby skonfigurować nakładkę, skróty, dźwięki, język i wygląd Impulse.
tour-onboarding-remote = Steruj modami z telefonu albo z przeglądarki w nakładce Steam.
tour-onboarding-help = Nie wiesz, co dalej? Przewodniki i odpowiedzi są tutaj, otworzysz je też klawiszem F1.
tour-map-title = Mapa
tour-map-view = Tutaj wybierasz, co widać na mapie. Ustawione filtry możesz też zapisać jako widok i wracać do nich jednym kliknięciem. Paczki również mogą zawierać własne widoki.
tour-map-menus = Kliknij wiersz prawym przyciskiem myszy, żeby pokazać tylko tę grupę, oznaczyć wszystkie jej pinezki jako znalezione albo edytować własną grupę. Kliknij prawym przyciskiem na mapę, żeby dodać tam własną pinezkę lub teleportować się, jeśli trainer na to pozwala.
tour-map-pins = Pinezki z mapy mogą pojawiać się w samej grze. Ten przycisk otwiera ich ustawienia, tak samo jak Ctrl P.
tour-map-pins-on = Włącz je tutaj. Potem w tym panelu ustawisz też ich wygląd i odległość.
tour-map-layers = Zmień styl mapy i wybierz, co ma pokazywać.
tour-map-more = W tym menu znajdziesz przypinanie w miejscu gracza, paczki i skróty mapy. Otwórz je, żeby przejść dalej.
tour-map-pin-here = Gdy gra działa, postaw pinezkę w miejscu, w którym stoisz, od razu ze zrzutem ekranu lub bez. Obie opcje mają też skróty działające w grze.
tour-map-packs = Mapa jest nieaktualna albo brakuje na niej szczegółów? Paczka od innego gracza dodaje jego pinezki, ukrywa te usunięte z gry i przesuwa te, które zmieniły miejsce. Tutaj ją zaimportujesz albo wyeksportujesz własną, żeby się nią podzielić. Paczkę możesz w każdej chwili wyłączyć, a twoje własne pinezki zostają bez zmian.
tour-map-again = Stąd możesz w każdej chwili uruchomić ten przewodnik ponownie.

## Wand

wand-store-maps = Mapy
wand-store-maps-hint = pinezki, regiony i ikony
wand-store-catalog = Katalog
wand-store-catalog-hint = lista gier i nazwa konta
wand-store-trainers = Trainery
wand-store-trainers-hint = listy modów
wand-store-trainer-files = Pliki trainerów
wand-store-trainer-files-hint = pliki DLL trainerów z CDN
wand-store-browser = Przeglądarka
wand-store-browser-hint = cache WebView2
wand-engine = Trainery Wand
wand-mod-broken = Ten mod jest oznaczony jako niedziałający dla tego trainera.
wand-engine-hint = Trainery z katalogu Wand uruchamiane przez środowisko Wand. Wymaga konta Wand i jego składników.
wand-engine-tag = Wand
wand-engine-about = Trainery z katalogu Wand do tysięcy gier, z opisem zmian, sprawdzaniem wersji gry i mapami z twoją pozycją.
wand-engine-needs-account = twoje konto Wand
wand-engine-needs-parts = składniki Wand, pobierane po naciśnięciu Pobierz
wand-folder = Folder Wand
wand-folder-hint = stąd Impulse wczytuje pliki trainerów
wand-folder-empty = w tym folderze nie ma plików trainerów Wand
wand-folder-unset = brakuje plików trainerów Wand
wand-folder-real = Zainstalowany Wand
wand-folder-ours = Własna kopia Impulse
wand-part-files = Pliki trainerów
wand-part-files-site = Lub zainstaluj Wand z jego strony
wand-part-files-about = Pliki Wand do uruchamiania trainerów, ok. 70 MB
wand-part-files-real = Odczytywane z zainstalowanego Wand, który sam się aktualizuje
wand-part-files-ours = Przechowywane i aktualizowane przez Impulse
wand-part-browser = WebView2 Runtime
wand-part-browser-about = Przeglądarka Microsoft do logowania, ok. 300 MB
tables-name = Tabele Cheat Engine
tables-kind = Tabela Cheat Engine
tables-kind-about = Tabela to plik .CT udostępniany przez graczy. Uruchamia ją w tle twój własny Cheat Engine; nie zawsze pasuje do każdej wersji gry.
tables-kind-off = Wyłączenie przywraca kod gry, a nie wartości zapisane przez moda
tables-engine = Tabele CE
tables-engine-hint = Tabele importowane przez ciebie lub z wtyczek, uruchamiane w tle przez twój własny Cheat Engine. Wymaga zainstalowanego Cheat Engine.
tables-engine-tag = CE
tables-engine-about = Tabele udostępniane przez graczy (pliki .CT) do gier spoza katalogu lub jako lepsze trainery. Uruchamia je w tle twój własny Cheat Engine.
tables-engine-needs-install = zainstalowany przez ciebie Cheat Engine
tables-engine-needs-tables = pobrane przez ciebie tabele albo wtyczka, która je dostarcza
tables-folder = Folder Cheat Engine
tables-folder-hint = stąd kopiowany jest Cheat Engine dla tabel
tables-folder-empty = w tym folderze nie ma Cheat Engine
tables-folder-ours = to własna kopia Impulse, wybierz folder z zainstalowanym Cheat Engine
tables-folder-old = Cheat Engine { $version } jest za stary, tabele wymagają wersji { $oldest } lub nowszej
tables-part-about = uruchamia tabele Cheat Engine, ok. 90 MB
tables-part-site = Pobierz ze strony twórcy
tables-read-failed = Cheat Engine nie mógł odczytać tej tabeli
tables-start-failed = Cheat Engine się nie uruchomił
tables-get-changed = pobrany instalator nie jest instalatorem Cheat Engine znanym Impulse
tables-get-unfinished = instalator Cheat Engine nie ukończył instalacji
tables-not-a-table = to nie jest tabela Cheat Engine
tables-step-checked = Sprawdzono plik
tables-step-checked-detail = tabela Cheat Engine, { $count ->
    [one] 1 wpis
    [few] { $count } wpisy
    [many] { $count } wpisów
   *[other] { $count } wpisu
}
tables-step-copying = Kopiowanie Cheat Engine dla Impulse
tables-step-copying-detail = jednorazowo, tylko przy pierwszym użyciu
tables-step-reading = Odczytywanie tabeli
tables-step-reading-detail = około sekundy
tables-taken = Ten plik to już tabela { $name }
tables-changed = Tabela zmieniła się od czasu sprawdzenia pliku
tables-ce-closed = Zamknięto Cheat Engine
tables-set-refused = Tabela może nie pasować do tej wersji gry
tables-unreached = Jeszcze niedostępne: graj dalej i spróbuj ponownie
tables-text-long = { $count ->
    [one] Maksymalnie 1 znak
    [few] Maksymalnie { $count } znaki
    [many] Maksymalnie { $count } znaków
   *[other] Maksymalnie { $count } znaku
}
tables-bytes-long = { $count ->
    [one] Maksymalnie 1 bajt
    [few] Maksymalnie { $count } bajty
    [many] Maksymalnie { $count } bajtów
   *[other] Maksymalnie { $count } bajtu
}
tables-bytes-bad = Bajty hex, np. 90 90 ??
tables-ungrouped = Ogólne
tables-freeze = Zamroź
tables-unsupported-lua = Lua
tables-unsupported-other = inny typ
tables-lua-about = { $count ->
    [one] Jeden wpis tabeli { $name } uruchamia Lua
    [few] { $count } wpisy tabeli { $name } uruchamiają Lua
    [many] { $count } wpisów tabeli { $name } uruchamia Lua
   *[other] { $count } wpisu tabeli { $name } uruchamia Lua
}. Lua może zrobić na tym komputerze wszystko to, co ty. Zaufaj tej tabeli tylko wtedy, gdy ufasz jej źródłu.
tables-lua-about-start = { $count ->
    [0] { $name } uruchamia Lua przy starcie
    [one] { $name } uruchamia Lua przy starcie, podobnie jak jeden wpis
    [few] { $name } uruchamia Lua przy starcie, podobnie jak { $count } wpisy
    [many] { $name } uruchamia Lua przy starcie, podobnie jak { $count } wpisów
   *[other] { $name } uruchamia Lua przy starcie, podobnie jak { $count } wpisu
}. Lua może zrobić na tym komputerze wszystko to, co ty. Zaufaj tej tabeli tylko wtedy, gdy ufasz jej źródłu.
tables-trust-changed = Ta tabela zmieniła się w międzyczasie
wand-files-unsigned = pobrany plik nie ma podpisu WeMod
wand-files-in-use = w użyciu, najpierw zatrzymaj trainer
wand-browser-unfinished = instalator WebView2 nie ukończył instalacji
wand-category-challenge = Wyzwania
wand-category-enemies = Wrogowie
wand-category-game = Gra
wand-category-inventory = Ekwipunek
wand-category-physics = Fizyka
wand-category-player = Gracz
wand-category-stats = Statystyki
wand-category-teleport = Teleport
wand-category-vehicles = Pojazdy
wand-category-weapons = Broń
wand-signed-out = sesja Wand wygasła: zaloguj się ponownie
wand-not-installed = nie zalogowano w Wand
wand-login-refused = błędny e-mail, nazwa użytkownika lub hasło
wand-login-unchecked = weryfikacja zabezpieczeń nie została zaakceptowana, spróbuj ponownie
wand-login-unfinished = weryfikacja zabezpieczeń nie została ukończona, spróbuj ponownie
wand-form-google = Konto utworzone przez Google nie ma jeszcze hasła: zresetuj je, żeby ustawić własne.
wand-form-wine = Albo skopiuj %APPDATA%\wemod z komputera Windows zalogowanego do Wand do ~/.local/share/impulse/Roaming/wemod i uruchom ponownie.
wand-probe-failed = test połączenia z Wand też się nie powiódł. Sprawdź połączenie i ustawienia VPN lub proxy
wand-probe-ok = test połączenia z Wand się powiódł, ale żądanie do API nie powiodło się z nieznanej przyczyny
wand-proxy-missing = w folderze Wand nie ma pliku GameLauncher.exe, zaktualizuj Wand lub ustaw jego bieżący folder
wand-proxy-failed = nie udało się przygotować gry do uruchomienia bez jej systemu anti-cheat
wand-proxy-restart = system anti-cheat gry jest uruchomiony: zamknij grę i uruchom ją z trainerem
wand-service-silent = Usługa Wand nie odpowiedziała, zaktualizuj Wand lub ustaw jego bieżący folder
wand-service-blocked = Coś na tym komputerze blokuje połączenia lokalne. Sprawdź antywirusa, VPN lub AdGuard
wand-service-taken = W grze wciąż działa inny trainer: uruchom ją ponownie i spróbuj jeszcze raz
wand-activate-unsupported = ten trainer wymaga własnego sposobu ładowania Wand, który nie jest jeszcze obsługiwany
wand-trainer-file-missing = nie znaleziono pliku trainera (404): otwórz grę ponownie lub uruchom trainer raz w Wand

## Panel

panel-drawer-close = Zamknij
panel-enter-fullscreen = Pełny ekran
panel-exit-fullscreen = Wyjdź z pełnego ekranu
panel-search-clear = Wyczyść wyszukiwanie
panel-link-open = Online
panel-link-connecting = Łączenie
panel-link-lost = Offline
panel-connection-title = Połączenie
panel-connection-pairing = Aby sparować kolejne urządzenie, kliknij ikonę telefonu na pasku tytułu Impulse i zeskanuj kod QR tym urządzeniem.
panel-connection-follows = Panel używa tego samego języka i motywu co Impulse.
panel-connection-address = PC
panel-connection-link = Status
panel-connection-since = Od
panel-link-lost-body = Utracono połączenie. Mody poczekają, aż Impulse znów odpowie.
panel-placeholder-refused = Nie udało się sparować urządzenia
panel-placeholder-refused-body = Kod został już użyty, stracił ważność albo przekroczono limit prób. Zeskanuj ponownie kod QR z Impulse.
panel-placeholder-outdated = Odśwież stronę
panel-placeholder-outdated-body = Impulse jest już w nowszej wersji. Odśwież stronę, by wczytać aktualny panel.
panel-placeholder-reload = Odśwież
panel-placeholder-offline = Brak połączenia
panel-offline-step-1 = Otwórz Impulse na komputerze.
panel-offline-step-2 = Kliknij ikonę telefonu na pasku tytułu.
panel-offline-step-3 = Włącz dostęp z telefonu i zeskanuj kod QR.
panel-offline-step-4 = Zostaw to urządzenie w tej samej sieci.
panel-placeholder-connecting = Łączenie z Impulse
panel-placeholder-pick = Wybierz grę
panel-placeholder-pick-body = Nie otwarto żadnej gry. Grę można wybrać z biblioteki.
panel-placeholder-browse = Otwórz bibliotekę
panel-library-title = Biblioteka
panel-library-count = { $count ->
    [one] { $count } gra
    [few] { $count } gry
    [many] { $count } gier
   *[other] { $count } gry
}
panel-library-search = Szukaj gier
panel-library-playing = W grze
panel-library-favorites = Ulubione
panel-library-all = Wszystkie gry
panel-library-live = W grze
panel-library-no-match = Brak gier dla „{ $query }”
panel-library-empty = Biblioteka jest pusta.
panel-game-start = Uruchom grę i trainer
panel-game-stop = Zatrzymaj trainer
panel-game-favorite = Dodaj do ulubionych
panel-game-unfavorite = Usuń z ulubionych
panel-run-idle = Trainer wył.
panel-run-starting = Uruchamianie
panel-run-live = Trainer wł.
panel-run-stopping = Zatrzymywanie
panel-run-failed = Błąd
panel-run-start = Start
panel-run-attach = Podłącz
panel-run-stop = Stop
panel-session = Sesja
panel-session-on = { $on }/{ $toggles } wł.
panel-sheet-none = Brak trainera
panel-sheet-none-body = Do tej gry nie ma jeszcze trainera. Gdy się pojawi, Impulse oznaczy grę w bibliotece.
panel-sheet-pending = Ładowanie listy modów
panel-sheet-failed = Nie pobrano listy modów
panel-sheet-search = Szukaj modów
panel-sheet-start-first = Mody będą dostępne po uruchomieniu gry.
panel-sheet-no-match = Brak modów dla „{ $query }”
panel-sheet-refused = { $count ->
    [one] 1 mod nie zadziałał: trainer może nie pasować do tej wersji gry
    [few] { $count } mody nie zadziałały: trainer może nie pasować do tej wersji gry
    [many] { $count } modów nie zadziałało: trainer może nie pasować do tej wersji gry
   *[other] { $count } moda nie zadziałało: trainer może nie pasować do tej wersji gry
}
panel-sheet-refused-body = Oznaczono je poniżej na czas tej sesji.
panel-sheet-matches = { $count ->
    [one] { $count } wynik
    [few] { $count } wyniki
    [many] { $count } wyników
   *[other] { $count } wyniku
}
panel-section-mods = { $count ->
    [one] { $count } mod
    [few] { $count } mody
    [many] { $count } modów
   *[other] { $count } moda
}
panel-section-unsupported = { $count ->
    [one] { $count } nieobsługiwany: { $kinds }
    [few] { $count } nieobsługiwane: { $kinds }
    [many] { $count } nieobsługiwanych: { $kinds }
   *[other] { $count } nieobsługiwanego: { $kinds }
}
panel-section-unsupported-found = { $count ->
    [one] { $count } nieobsługiwany
    [few] { $count } nieobsługiwane
    [many] { $count } nieobsługiwanych
   *[other] { $count } nieobsługiwanego
}
panel-cheat-pin = Przypnij { $name }
panel-cheat-unpin = Odepnij { $name }
panel-cheat-keys = Skróty: { $keys }
panel-cheat-collections = Kolekcje: { $names }
panel-off = Wył.
panel-on = Wł.
panel-cheat-waits = Najpierw włącz: { $name }
panel-cheat-unsupported = Nieobsługiwany
panel-cheat-refused = Nie zastosowano
panel-cheat-sent = Wysłano: { $value }
panel-cheat-game = Gra: { $value }
panel-actions-reset = Reset
panel-collections-all = Wszystkie
panel-collections-activate = Włącz
panel-collections-off = Wyłącz
panel-collections-empty = Nie ma tu jeszcze modów
panel-reset-title = Wyłączyć wszystkie mody?
panel-reset-body = Wszystkie mody zostaną teraz wyłączone. Przypięcia i kolekcje zostają.
panel-cancel = Anuluj
panel-control-press = Wykonaj
panel-control-apply = Ustaw
panel-control-add = Dodaj
panel-control-choose = Wybierz…
panel-control-send = Wyślij
panel-control-value-placeholder = wartość
panel-control-text-placeholder = tekst
panel-control-bytes-placeholder = bajty hex
panel-control-staged = Nie zastosowano
panel-control-value = { $name }: wartość
panel-control-decrease = Zmniejsz { $name }
panel-control-increase = Zwiększ { $name }
panel-control-no-options = Brak opcji
panel-notes = Powiadomienia
panel-note-dismiss = Zamknij
panel-scan = Skanuj kod QR
panel-map = Mapa
panel-map-loading = Ładowanie mapy
panel-map-failed = Nie można wczytać mapy
panel-map-retry = Spróbuj ponownie
panel-map-missing = Brakuje niektórych kafelków
panel-map-browse = Miejsca
panel-map-search = Szukaj miejsc i grup
panel-map-search-in = Szukaj w tej grupie
panel-map-view = Widok
panel-map-view-count = { $view } ({ $count })
panel-map-built-in = Wbudowane
panel-map-my-views = Moje widoki
panel-map-everything = Wszystko
panel-map-nothing = Nic
panel-map-custom = Własny
panel-map-unlisted = Zapisany widok
panel-map-changed = Zmieniono
panel-map-found = Znalezione
panel-map-unfound = Nieznalezione
panel-map-found-in = Znalezione · { $group }
panel-map-progress = { $done } / { $total } · { $percent }%
panel-map-on-map = Na mapie
panel-map-show-only = Pokaż tylko to
panel-map-teleportable = Tylko z teleportem
panel-map-my-pins = Moje pinezki
panel-map-pack-pins = Pinezki z paczek
panel-map-manage = Pokaż ukryte i puste grupy
panel-map-matches = Pokaż tylko pasujące grupy
panel-map-layers = Warstwy
panel-map-style = Styl mapy
panel-map-labels = Nazwy miejsc
panel-map-regions = Regiony
panel-map-clusters = Łącz sąsiednie pinezki
panel-map-groups = Grupy
panel-map-empty = Brak pasujących miejsc
panel-map-zoom-in = Przybliż
panel-map-zoom-out = Oddal
panel-map-tilt = Nachylenie
panel-map-fit = Resetuj widok
panel-map-card-failed = Nie można wczytać szczegółów
panel-map-photo = Zdjęcie
panel-map-photo-failed = Nie można wczytać zdjęcia
panel-map-mine = Moja pinezka
panel-map-above = Nad ziemią
panel-map-below = Pod ziemią
panel-map-stack = Miejsca tutaj
panel-map-next = Następny
panel-map-previous = Poprzedni
panel-map-track = Śledź
panel-map-stop = Stop
panel-map-follow = Śledź gracza
panel-map-unfollow = Przestań śledzić
panel-map-teleport = Teleportuj
panel-map-teleport-confirm = Teleportować do: { $name }?
panel-map-start = Trainer nie działa
panel-map-teleport-done = Teleportowano
panel-map-no-fix = Oczekiwanie na pozycję gracza
panel-map-no-height = Wysokość gracza niedostępna
panel-map-refused = Nie udało się wykonać akcji. Sprawdź mapę na komputerze.

## Android app

android-pair-title = Sparuj z komputerem
android-pair-body = W Impulse na komputerze kliknij ikonę telefonu na pasku tytułu i zeskanuj kod QR.
android-scan = Skanuj kod QR
android-scan-prompt = Skieruj aparat na kod QR w Impulse
android-scan-wrong = To nie jest kod QR z Impulse
android-connecting = Łączenie z Impulse
android-unreachable-title = Nie można połączyć z Impulse
android-unreachable-body = Sprawdź, czy Impulse jest otwarty, dostęp z telefonu włączony i oba urządzenia są w tej samej sieci.
android-retry = Ponów próbę
android-camera-off-title = Brak dostępu do aparatu
android-camera-off-body = Zezwól na dostęp do aparatu w ustawieniach, aby zeskanować kod QR.
android-network-off-title = Brak dostępu do sieci lokalnej
android-network-off-body = Zezwól na dostęp do urządzeń w pobliżu w ustawieniach, aby połączyć się z komputerem.
android-settings = Otwórz ustawienia
android-webview-old-title = Zaktualizuj Android System WebView
android-webview-old-body = Ta wersja jest zbyt stara, aby wyświetlić panel.
android-update = Aktualizuj
android-app-update = Dostępna jest nowa wersja aplikacji
android-app-update-failed = Aktualizacja nie powiodła się
android-close = Zamknij

## SYNC
sync-title = Twoje mapy na każdym komputerze
sync-intro = Zaloguj się przez Google raz. Znalezione i własne pinezki pojawią się na każdym komputerze z Impulse.
sync-connect = Połącz z Google Drive
sync-reconnect = Połącz ponownie
sync-waiting = Dokończ logowanie w przeglądarce.
sync-open-again = Otwórz przeglądarkę ponownie
sync-cancel = Anuluj
sync-refused = Nie połączono konta.
sync-not-connected = Logowanie się nie powiodło. Spróbuj ponownie.
sync-unreachable = Nie udało się połączyć z Google Drive.
sync-note-folder = Tylko ukryty folder Impulse na twoim Drive. Pozostałe pliki pozostają niedostępne.
sync-note-newest = Wygrywa najnowsza zmiana, pinezka po pinezce. Bez żadnych pytań.
sync-note-disconnect = Możesz rozłączyć się w dowolnej chwili. Zsynchronizowane dane zostaną na tym komputerze.
sync-kept = Synchronizowane
sync-kind-maps = Postęp na mapach i pinezki
sync-kind-maps-hint = znalezione pinezki, twoje pinezki, grupy, ikony
sync-kind-files = Zdjęcia i klipy
sync-kind-files-hint = multimedia przypisane do pinezek
sync-kind-keys = Skróty
sync-kind-keys-hint = klawisze aplikacji i każdego trainera
sync-connected = Google Drive, połączono
sync-disconnect = Rozłącz
sync-state-synced = Zsynchronizowano
sync-state-synced-now = Zsynchronizowano przed chwilą
sync-state-synced-minutes = Zsynchronizowano { $n } min temu
sync-state-synced-hours = Zsynchronizowano { $n } h temu
sync-state-syncing = Synchronizowanie
sync-state-unchecked = Jeszcze nie zsynchronizowano
sync-state-offline = Offline
sync-state-signed-out = Zaloguj się ponownie
sync-state-full = Google Drive jest pełny
sync-state-failed = Ostatnia synchronizacja nie powiodła się
sync-about-synced = sprawdza co kilka minut i po każdej zmianie
sync-about-manual = automatyczna synchronizacja jest wyłączona
sync-about-checking = sprawdzanie Google Drive
sync-about-progress = mapa { $done } z { $of }
sync-about-files = zdjęcia i klipy, { $done } z { $of }
sync-about-writing = zapisywanie na Google Drive
sync-about-offline = zmiany czekają tutaj na powrót połączenia
sync-about-offline-manual = naciśnij „Synchronizuj teraz”, gdy wróci połączenie
sync-about-failed = kolejna próba za kilka minut
sync-about-failed-manual = naciśnij „Synchronizuj teraz”, aby spróbować ponownie
sync-about-unchecked = naciśnij „Synchronizuj teraz”, aby wysłać lokalne zmiany
sync-about-pending = pierwsze sprawdzanie jeszcze się nie odbyło
sync-signed-out-title = Google nie akceptuje już zapisanego logowania.
sync-signed-out-hint = Nic nie zginęło: zmiany czekają na tym komputerze.
sync-full-title = Google Drive jest pełny.
sync-full-hint = Synchronizacja nie ruszy, dopóki nie zwolnisz miejsca.
sync-files-full-hint = Zdjęcia i klipy czekają na miejsce. Postęp i pinezki nadal się synchronizują.
sync-now = Synchronizuj teraz
sync-in-drive = Na Google Drive
sync-in-drive-hint = wszystko, co przechowuje tam Impulse
sync-in-drive-of = wszystko, co przechowuje tam Impulse, z twoich { $size }
sync-auto = Synchronizuj automatycznie
sync-auto-hint = po zmianie, przy starcie i co kilka minut
sync-stays = Zostaje na każdym komputerze: kamera i widok, instalacje, okno.
sync-privacy = Polityka prywatności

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
