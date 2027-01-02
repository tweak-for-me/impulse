## O Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Jak działa Impulse? Czy to łatka do Wand?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

Nie. Impulse to osobna aplikacja. Nie łata ani nie zmienia Wand i działa bez aplikacji Wand.

Impulse nie tworzy trainerów. Uruchamia trainery innych autorów i daje ci listę modów, skróty, nakładkę oraz mapy. Trainery pochodzą z dwóch niezależnych źródeł:

- **Trainery Wand** pochodzą z internetowego katalogu Wand. Impulse loguje się na twoje konto Wand, pobiera trainer do gry i go uruchamia.
- **Tabele CE** to pliki `.CT`, które znajdujesz i importujesz samodzielnie. Impulse uruchamia je przez Cheat Engine zainstalowany na twoim komputerze.

W obu przypadkach trainer ładuje się do uruchomionej gry i zmienia w jej pamięci na przykład zdrowie albo wytrzymałość. Jeśli wyłączysz jedno źródło, znikną tylko jego trainery. Drugie dalej działa.

</details>

<details>
<summary>Czy to legalne? Łatacie albo łamiecie zabezpieczenia?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

Niczego nie łatamy ani nie łamiemy. Impulse nie zmienia plików i robi dla twojego konta to samo, co oficjalny klient. To niezależny projekt niezwiązany z żadnym wydawcą. Nie jest to porada prawna.

</details>

<details>
<summary>Czy mogę uruchomić Impulse na Linuxie?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

Tak, eksperymentalnie, przez Steam i Protona. [Przewodnik dla Linuxa](Linux.md) opisuje uruchamianie przez Steam i podłączanie do działającej gry.

</details>

<details>
<summary>Czy jest limit czasu albo płatna wersja?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

Nie. Impulse nie ma limitów czasu ani płatnych funkcji. Gry i dostawcy trainerów mają własne wymagania.

</details>

<details>
<summary>Czy potrzebuję aplikacji lub konta Wand?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

Aplikacja Wand nie jest potrzebna. Konto Wand jest wymagane, ale tylko do trainerów Wand.

„Wand” może tu oznaczać trzy różne rzeczy:

| | Czy jest potrzebne? |
|---|---|
| **Aplikacja Wand** na komputerze | **Nie.** Impulse pobiera kilka plików potrzebnych do uruchamiania trainerów Wand. Jeśli aplikacja jest zainstalowana, Impulse korzysta z jej plików i ich nie zmienia. Gdy używasz trainera Wand w Impulse, trzymaj aplikację Wand zamkniętą. |
| **Konto Wand** | **Tak, do trainerów Wand.** Pochodzą z serwerów Wand, które wymagają konta. |
| **Trainery Wand** w Impulse, w **Ustawienia > Źródła** | **Tak, do trainerów Wand.** Ten przełącznik to nie aplikacja Wand, tylko źródło trainerów. Jeśli go wyłączysz, wszystkie znikną z Impulse. |

Jeśli używasz tylko tabel Cheat Engine, nie potrzebujesz niczego z Wand. Potrzebujesz jedynie zainstalowanego Cheat Engine.

</details>

<details>
<summary>Co działa bez internetu?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** lokalne tabele działają z zainstalowanym Cheat Engine. Skrypty samej tabeli mogą wymagać internetu.
- **Wand:** uruchom trainer raz w sieci. Samo otwarcie listy modów nie pobiera trainera. Nowa wersja może wymagać ponownego pobrania.
- **Mapy:** wcześniej otwórz potrzebne obszary i poziomy powiększenia. [Zdjęcia i wideo pinezek](Maps.md#download-pin-media) pobierasz osobno.
- **Pomoc:** naciśnij **F1**, żeby czytać wiki offline. Obrazki wymagają połączenia.

Przed wyjazdem sprawdź wszystko bez sieci. Sama gra albo launcher nadal mogą wymagać internetu.

</details>

<details>
<summary>Czy spowolni moją grę?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

Zmierzyliśmy około 50-60 MB pamięci RAM w spoczynku na Windows. Mapy, wideo i nakładka mogą zużywać więcej. Jeśli spadnie liczba klatek, [wyłącz nakładkę dla tej gry](Overlay.md#turn-off-the-overlay) i porównaj tę samą scenę.

</details>

<details>
<summary>Antywirus oznaczył Impulse. Czy jest bezpieczny?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

Trainery zmieniają pamięć działającej gry, co może wywołać ostrzeżenie. Nie zakładaj z góry, że to fałszywy alarm. Sprawdź, który plik został oznaczony, i [zweryfikuj pobieranie](Troubleshooting.md#verify-your-download), zanim cokolwiek uruchomisz. Nie wyłączaj antywirusa.

</details>

## Gry i trainery
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Jakie gry obsługuje Impulse?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

Poszukaj [trainera Wand](Games-and-trainers.md#pick-a-wand-trainer) albo tabeli Cheat Engine pasującej do twojej gry, sklepu i wersji. Nie tworzymy trainerów i nie przyjmujemy próśb o nowe. Możesz [używać nakładki i map bez trainera](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>Czy można używać w trybie wieloosobowym?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Używaj Impulse tylko w grach jednoosobowych. Nawet bez modów system anti-cheat może zablokować nakładkę albo zbanować konto.

</details>

<details>
<summary>Czym jest plik .CT? Czy każda tabela zadziała?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Tabela Cheat Engine to plik z przełącznikami, wartościami i skryptami do gry. Impulse uruchamia ją przez Cheat Engine. Niektóre wpisy wymagają wcześniejszego włączenia innego wpisu albo zaufanego kodu Lua, a część nie jest obsługiwana. [Zaimportuj tabelę](Cheat-Engine-tables.md)

</details>

<details>
<summary>Czy mogę uruchomić Wand i plik .CT razem?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

Tak. W Impulse [najpierw uruchom trainer Wand, a potem podłącz tabelę](Cheat-Engine-tables.md#use-a-table-alongside-wand). Nie zmieniaj tej samej wartości w obu naraz.

</details>

<details>
<summary>Mod przestał działać. Kto może go naprawić?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Sprawdź ten sam trainer w Wand albo tę samą tabelę w Cheat Engine bez Impulse. Jeśli tam też nie działa, skontaktuj się z autorem. Jeśli zawodzi tylko w Impulse, [zgłoś problem z logiem](Troubleshooting.md#report-a-bug).

</details>

## Mapy i telefony
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>Czy moja gra ma interaktywną mapę?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

Poszukaj podglądu mapy na stronie gry. Mapy pochodzą od dostawców, w tym z Wand i z [wtyczek](Plugins.md). Sam trainer nie gwarantuje mapy, pozycji na żywo ani teleportu. Jeśli nie ma mapy, możesz [zrobić własną](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>Czy mogę zachować postęp na mapie z Wand?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

Tak. Otwórz mapę i wybierz **⋯ > Importuj z Wand**. To [jednokierunkowy import](Map-progress.md), a nie automatyczna synchronizacja.

</details>

<details>
<summary>Możecie poprawić nieaktualną mapę albo pinezkę?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

Oryginał utrzymuje dostawca. Możesz [przenieść własną kopię pinezki](Maps.md#fix-a-misplaced-pin) albo zaimportować poprawki innego gracza. Jeśli znacznik jest poprawny u źródła, a błędny w Impulse, [zgłoś to](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>Czy mogę używać map na Androidzie lub iPhonie?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

Tak. Otwórz [panel zdalny](Remote-panel.md) w przeglądarce mobilnej albo w aplikacji na Androida i stuknij **Mapa**. Gra i używany trainer nadal działają na komputerze.

</details>

<details>
<summary>Czym są wtyczki i skąd je wziąć?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

Wtyczki dodają źródła treści. [Impulse Maps Extended](Plugins.md) dodaje mapy z MapGenie. Obsługa wtyczek jest w wersji alfa.

</details>

## Ustawienia i wsparcie
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>Jak znaleźć ustawienie albo powtórzyć samouczek?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

Naciśnij **Ctrl+K** w głównym oknie, żeby znaleźć gry, ustawienia, akcje i pytania z wiki. Naciśnij **F1**, żeby przeszukać cały tekst albo powtórzyć przewodnik. [Zobacz przykład](Search-and-help.md)

</details>

<details>
<summary>Gdzie Impulse trzyma moje dane?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

W `%LOCALAPPDATA%\Impulse` na Windows i `~/.local/share/impulse/Local/Impulse` na Linuxie. Aby otworzyć folder, wejdź w **Ustawienia > Zasoby > Folder danych** i kliknij **Otwórz**.

Znajdziesz tam ustawienia, skróty, tabele, postęp na mapach i logi. Usunięcie `Impulse.exe` ich nie kasuje. Aby zrobić kopię zapasową, zamknij Impulse i skopiuj ten folder. Na innym komputerze trzeba będzie się zalogować ponownie.

Aby usunąć też dane lokalne, użyj **Ustawienia > Zasoby > Odinstaluj Impulse** na Windows.

</details>

<details>
<summary>Jak wyłączyć nakładkę?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

Ustaw **Ustawienia > Nakładka > Tryb** na **Wył.** Aby zmienić to [tylko dla jednej gry](Overlay.md#turn-off-the-overlay), użyj **⋯ > Tryb nakładki** na jej stronie.

</details>

<details>
<summary>Czy mogę zmienić motyw?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

Tak. Wejdź w [Ustawienia > Wygląd](Appearance.md), żeby wybrać gotowy motyw albo zapisać własny.

</details>

<details>
<summary>Czy możecie dodać mój język?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

Na razie nie dodajemy nowych języków. Możesz [przetłumaczyć interfejs lokalnie](Localization.md), biorąc angielski jako punkt wyjścia.

</details>

<details>
<summary>Jak mogę wesprzeć projekt?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[Daj gwiazdkę repozytorium albo przekaż wsparcie](https://github.com/tweak-for-me/impulse#support), pomóż komuś na [Discord](https://discord.gg/kVZX6EBWwx) albo wyślij [zgłoszenie błędu](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml), które damy radę odtworzyć.

</details>
