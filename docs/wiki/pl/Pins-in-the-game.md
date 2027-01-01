## Zobacz pierwszą pinezkę
<!-- en: see-your-first-pin 49e06376 outdated -->

1. Uruchom grę z Impulse, używając trainera pokazującego twoją pozycję. Wczytaj zapis. [Brak trainera lub mapy?](Pins-in-the-game.md#which-way-fits-my-game)
2. Naciśnij **Ctrl+Shift+O**, żeby otworzyć nakładkę. Otwórz **Mapa**, kliknij **Pinezki w świecie** obok kart map i wybierz **Włącz**.
3. Wróć do gry i obracaj kamerą przez kilka sekund.
4. Otwórz mapę ponownie i wybierz **⋯ > Przypnij tutaj**. Wróć do gry, przejdź kilka kroków i spójrz za siebie.

![Pinezki mapy nad doliną w Death Stranding 2](images/world-pins.webp)

W tym samym panelu sprawdzisz wygląd, odległość i liczbę pinezek albo klikniesz **Zobacz w grze**, żeby przetestować zmiany na żywo.

## Jak to działa
<!-- en: how-it-works 2e137f46 outdated -->

**Co trzyma pinezkę w miejscu?** Impulse dopasowuje punkt na mapie do miejsca w grze, na przykład wejścia na most. Musi też wiedzieć, gdzie jest kamera gry i w którą stronę patrzy. Gdy się obracasz, Impulse rysuje pinezkę dokładnie tam, gdzie na ekranie widać teraz wejście na most.

**Dlaczego trzeba obracać kamerą?** Gra może trzymać kilka kopii tego samego widoku. Obracanie przez kilka sekund pomaga Impulse znaleźć tę, która aktualizuje się pierwsza. Możesz stać w miejscu, ale nieruchomy obraz nie daje wskazówki, a menu może korzystać z innej kamery. Impulse zapamiętuje, jak ją znaleźć, dopóki coś się nie zmieni, na przykład po aktualizacji gry.

**Dlaczego zaczynać z trainerem?** Mapa z katalogu i kamera gry mogą używać innych jednostek albo różnie wyznaczać północ. Impulse porównuje pozycję z trainera z pozycją kamery, żeby je dopasować. Zapisuje to dopasowanie, więc następnym razem śledzi cię już bez trainera. W widoku trzecioosobowym obracanie kamery wokół postaci pomaga ustalić, gdzie przed nią stoisz.

**Dlaczego zaznaczać dwa miejsca?** Na mapie bez śledzenia pierwsze miejsce mówi aplikacji, gdzie na mapie leży jeden punkt z gry. Drugie wskazuje, w którą stronę mapa jest obrócona i jak daleko przesuwa cię na niej jeden krok. Wybierz dwa odległe punkty orientacyjne, na przykład przeciwległe końce długiego mostu. Wtedy drobny błąd na jednym z końców ma mniejsze znaczenie.

![Znacznik gracza obok elementów sterowania mapą](images/world-place.webp)

**Dlaczego część pinezek nie ma wysokości?** Kropka na mapie może oznaczać most albo drogę pod nim. Jeśli mapa nie podaje wysokości, Impulse pomija taką pinezkę, chyba że włączysz **Pinezki bez wysokości** i aplikacja zna twoją wysokość. Wtedy pinezka unosi się i opada razem z tobą, nawet jeśli most jest wysoko nad tobą.

**Po co tryb „W grze”?** Tylko [nakładka „W grze”](Overlay.md#which-mode-should-i-use) rysuje pinezki 3D prosto w obrazie gry. Może też odczytać głębię obrazu, więc wie, jak daleko znajduje się dana powierzchnia. Dzięki temu Impulse wie, kiedy przygasić pinezkę za ścianą i gdzie postawić pinezkę na skale, na którą patrzysz.

**Czy to zmienia grę?** Wyświetlanie pinezek tylko dokłada je do obrazu. Nie zmienia świata gry ani zapisu. Używaj Impulse wyłącznie w grze jednoosobowej, nawet bez trainera.

## Który sposób pasuje do mojej gry?
<!-- en: which-way-fits-my-game 3c23116b -->

| Co masz | Co zrobić |
| --- | --- |
| Mapę z katalogu i śledzenie z trainera | Za pierwszym razem wybierz **Gra + trainer**. Graj, aż zobaczysz pinezki w grze. |
| Tę samą mapę następnym razem | Żeby grać bez trainera, wybierz **⋯ > Uruchom bez modów** na stronie gry. |
| Mapę bez śledzenia | Wybierz **Pokaż mnie na tej mapie** i zaznacz, gdzie stoisz, przy dwóch odległych punktach orientacyjnych. |
| Brak mapy | Wybierz **Dodaj własną mapę** na stronie gry, żeby zacząć od pustej siatki. |
| Brak trainera | Kliknij **Graj** na stronie gry. Użyj własnej mapy albo takiej, na której zaznaczysz dwa punkty orientacyjne. |

## Używaj pinezki bez otwierania mapy
<!-- en: use-a-pin-without-opening-the-map 584e8eb0 -->

Wyceluj w pinezkę, żeby wykonać na niej akcję. Klawisze pojawiają się przy pinezce i są też w **Ustawienia > Skróty**, razem z **Przypnij tam, gdzie patrzysz**.

![Koło akcji nad pinezką w grze](images/world-wheel.webp)

## Gdy coś jest nie tak
<!-- en: when-something-is-off 5615acac -->

<details>
<summary>Dlaczego po włączeniu nie widać pinezek?</summary>
<!-- en: why-are-there-no-pins-after-i-turn-them-on 44fec69a outdated -->

Impulse mógł trafić na kamerę menu zamiast twojej. Aktualizacja gry też potrafi zmienić sposób wyszukiwania kamery. Wczytaj zapis, zamknij menu gry i kliknij **Znajdź ponownie** w **Pinezki w świecie**. Rozejrzyj się w grze.

</details>

<details>
<summary>Dlaczego pinezki coraz bardziej uciekają od swoich miejsc, gdy idę?</summary>
<!-- en: why-do-pins-get-farther-from-their-places-as-i-walk ebfb3992 outdated -->

Jeśli jeden punkt orientacyjny był zaznaczony niedokładnie, mapa może wyglądać dobrze przy drugim, ale być lekko obrócona lub rozciągnięta. Otwórz **⋯ > Popraw moją pozycję** na mapie i sprawdź oba miejsca względem punktów orientacyjnych.

Jeśli mapę ustawił trainer, uruchom go i wybierz **Znajdź ponownie** w **Pinezki w świecie**. Impulse sprawdzi wtedy ponownie dopasowanie mapy do kamery.

</details>

<details>
<summary>Dlaczego pinezka wylądowała pod wodą albo za szybą?</summary>
<!-- en: why-did-my-pin-land-under-water-or-behind-glass 8e34ec8d -->

Gra może rysować wodę albo szkło, ale zwracać głębię powierzchni za nimi. Wyceluj w coś stałego, na przykład skałę na brzegu.

</details>
