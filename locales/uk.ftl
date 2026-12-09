## Shared

off = Вимк
on = Увімк
decrease = Зменшити
increase = Збільшити
reveal = Показати пароль
previous = Назад
next = Далі
close = Закрити
cancel = Скасувати
# A number's marks: between thousands, before decimals.
number-group = { " " }
number-decimal = ,

## Tray: Windows menu words

tray-open = Відкрити Impulse
tray-stop = Зупинити трейнер
tray-overlay = Оверлей
tray-quit = Вийти

## Failures: a kind's words fit after "It could not be loaded:"

failure-offline = немає з'єднання
failure-no-browser = не встановлено Microsoft Edge WebView2 Runtime
failure-signed-out = ви не ввійшли
failure-full = немає вільного місця
failure-not-found = не знайдено
failure-unsupported = ще не підтримується
failure-setup-needed = не все налаштовано — перевірте вкладку «Програма» в налаштуваннях
failure-game-not-found = гру не знайдено
failure-launch-failed = лаунчер не зміг запустити гру: деталі в розділі «Лог»
failure-not-started = гра не запустилася вчасно: перевірте її лаунчер і спробуйте знову
failure-not-running = гру не запустили вчасно: запустіть її самі й спробуйте знову
failure-external-launch = цей трейнер працює лише з грою, запущеною вами: запустіть її, потім натисніть Гра + трейнер
failure-game-exited = гра закрилася раніше, ніж трейнер під'єднався
failure-refused = відмовлено
failure-elevated = гру запущено від імені адміністратора: перезапустіть Impulse від імені адміністратора
failure-protected = захист гри не пускає трейнери
failure-needs-64 = трейнеру потрібна 64-бітна збірка гри: запустіть її
failure-needs-32 = трейнеру потрібна 32-бітна збірка гри: запустіть її
failure-load-failed = не вдалося завантажити трейнер у гру: деталі в розділі «Лог»
failure-trainer-failed = трейнер не запустився в грі: деталі в розділі «Лог»
failure-restart = гру вже запущено: закрийте її, потім запустіть звідси
failure-internal = щось пішло не так: деталі в розділі «Лог»
failure-place = { $why } — перевірте вкладку «Програма» в налаштуваннях

## Page

catalog-failed-tag = [ Без каталогу ]
catalog-failed = Каталог ігор недоступний
catalog-failed-body = Не вдалося завантажити каталог: { $why }. Impulse спробує ще раз під час наступного запуску.
trouble-network-blocked-title = Impulse заблоковано доступ до інтернету
trouble-network-blocked = Його блокує брандмауер або антивірус (помилка Windows 10013). Дозвольте Impulse.exe в їхніх налаштуваннях і перезапустіть Impulse.
library-filter = пошук ігор
picker-filter = назва гри
# Optional selector: $count
page-search = { $count ->
    [one] пошук серед { $trainers } трейнера
    [few] пошук серед { $trainers } трейнерів
    [many] пошук серед { $trainers } трейнерів
   *[other] пошук серед { $trainers } трейнера
}
page-search-none = пошук трейнерів
page-search-key = Ctrl K
page-add-game = Додати гру
page-get-on = Отримати в { $store }
page-add-manually = Додати гру вручну...
page-signed-out = Ви не ввійшли
page-admin = Запущено від імені адміністратора: ігри, запущені так само, теж підключаться
page-overlay = Оверлей
page-star = Додати до обраного
page-unstar = Прибрати з обраного
page-folder = Відкрити папку гри
page-launcher = Відкрити в { $launcher }
page-source = Параметри гри
page-overlay-default = Оверлей: як у налаштуваннях
page-overlay-in-game = Оверлей: у грі
page-overlay-over = Оверлей: поверх гри
page-overlay-off = Оверлей: вимкнено
page-custom = Вручну
page-live = У грі
page-active = { $active }/{ $total } активно
page-idle = Очікує
page-log = Лог
page-binding = Натисніть клавіші · Esc скасувати · Bksp скинути
page-binding-unbind = Натисніть клавіші · Esc скасувати · Bksp скинути · Del стерти
page-hotkeys-on = Клавіші увімк
page-hotkeys-off = Клавіші вимк
disclaimer-title = Перед початком
disclaimer-lead = Impulse є неофіційною програмою для вашого облікового запису { $sources }. Розробники { $sources } не створювали й не схвалювали її.
disclaimer-does = Що робить Impulse
disclaimer-does-sign-in = Входить у ваш обліковий запис.
disclaimer-does-ask = Отримує ваші ігри, трейнери й карти з { $sources }.
disclaimer-does-download = Завантажує відсутні компоненти, лише коли ви натискаєте «Завантажити».
disclaimer-does-local = Зберігає дані входу й налаштування на цьому ПК.
disclaimer-not = Чого Impulse не робить
disclaimer-not-password = Не зберігає ваш пароль і нікуди його не надсилає, крім { $sources }.
disclaimer-not-change = Не змінює ваш обліковий запис і програму { $sources }.
disclaimer-not-analytics = Не збирає аналітику й не надсилає жодних даних про вас своїм розробникам.
disclaimer-risk = За трейнери в мережевих іграх можуть заблокувати. Використовуйте їх на власний ризик.
disclaimer-accept = Погоджуюся
disclaimer-exit = Вийти
signed-out-title = Не вдалося увійти
signed-out-body = Impulse не зміг увійти в { $sources }. Поки вхід не вдасться, трейнери не завантажаться. Перевірте, чи цю програму встановлено на ПК, чи ви в неї ввійшли та чи є інтернет. Потім спробуйте ще раз.
signed-out-no-browser = Impulse звертається до { $sources } через Microsoft Edge WebView2 Runtime, але його не встановлено на цьому ПК. Установіть його й спробуйте ще раз. Без цього трейнери не завантажаться.
signed-out-get-browser = Завантажити WebView2
signed-out-retry = Ще раз
signed-out-why = Причина: { $why }
signed-out-trying = Вхід…
signed-out-close = Закрити
signed-out-form-title = Вхід
signed-out-unofficial = Неофіційний вхід
signed-out-form-body = Impulse не є програмою { $sources }. Ваш пароль передається лише в { $sources } і не зберігається.
signed-out-login = Пошта або логін
signed-out-password = Пароль
signed-out-sign-in = Увійти
signed-out-confirm = Підтвердьте в невеликому вікні, що ви людина
signed-out-no-account = Немає облікового запису?
signed-out-sign-up = Створити
signed-out-reset = Забули пароль?
setup-title = Компоненти
setup-title-missing = Бракує компонентів
setup-body = Вони потрібні Impulse для входу й запуску трейнерів.
setup-missing = Немає на цьому ПК
setup-download = Завантажити
setup-update = Оновити до { $version }
setup-cancel = Скасувати
setup-retry = Спробувати ще раз
setup-why = Причина: { $why }
setup-installing = Установлення…
setup-progress = { $done } з { $total } МБ
setup-progress-open = { $done } МБ
setup-check = Перевірити оновлення
setup-checking = Перевірка…
setup-current = Усе актуальне
setup-open = Відкрити
page-minimize = Згорнути
page-maximize = Розгорнути
page-restore = Відновити

## Library

library-favorites = Обране
library-games = Ігри
library-no-match = Ігор не знайдено
library-add = + Додати
library-add-game = Додати гру
library-resize = Змінити розмір списку ігор
library-live = У грі
library-scanning-tag = [ Пошук ]
library-scanning = Шукаємо встановлені ігри
library-scanning-body = Звіряємо ігри у ваших лаунчерах із каталогом.
library-empty-tag = [ Немає ігор ]
library-empty = Встановлених ігор не знайдено
library-empty-body = Impulse перевіряє, чи є у вас ігри з трейнерами в Steam, Epic, GOG, Ubisoft, Xbox, Rockstar та EA.
library-source-exe = EXE  { $file }
library-source-add = + Додати .exe
library-source-change = Змінити .exe
library-source-remove = Відв'язати .exe
library-source-trainer = Змінити трейнер...
library-source-own-trainer = Свій трейнер
# library-source-import = Import { $name }...
# library-import-title = Import a trainer
# library-import-warning = { $name } files write into the game's memory. Use them in single-player only.
# library-import-pick = Choose file
# library-imported = { $name } is this game's trainer now
# library-import-failed = Not imported: { $why }
library-source-version = Версія
library-version-row = { $date } · { $count ->
    [one] { $count } мод
    [few] { $count } моди
    [many] { $count } модів
   *[other] { $count } мода
}
library-version-latest = { $date } · { $count ->
    [one] { $count } мод
    [few] { $count } моди
    [many] { $count } модів
   *[other] { $count } мода
} · остання
library-version-loading = Завантаження...
library-version-none = Версій не вказано

## Picker

picker-title = Додати гру
picker-owned = Знайдено кілька ігор. Виберіть свою
picker-unowned = У каталозі немає збігів. Пошукайте за назвою
picker-in-library = { $store }  У бібліотеці
picker-prompt = Виберіть .exe гри
picker-trainer-title = Оберіть трейнер
picker-trainer = Спочатку інші магазини, потім за назвою: трейнер для іншої версії може не підійти
picker-in-use = Використовується
picker-find-title = Знайти гру
picker-find = Усі трейнери за назвою · ↑ ↓ обрати, Enter відкрити

## Cheats

cheats-failed-tag = [ Немає даних ]
cheats-failed = Список читів не завантажено
cheats-failed-body = Не вдалося завантажити список: { $why }. Impulse спробує ще раз, коли ви знову відкриєте гру.
cheats-filter = пишіть для пошуку модів
cheats-filter-key = Ctrl F
cheats-pinned = Закріплені
cheats-kept = Після першого завантаження список залишиться на диску.
cheats-notes = Прочитайте перед грою
cheats-no-trainer-tag = [ Без трейнера ]
cheats-no-trainer = Для { $game } ще немає трейнера
cheats-no-trainer-body = Для цієї гри ще немає трейнера. Щойно він з'явиться, Impulse позначить гру в бібліотеці.
cheats-other-store = Для цього магазину трейнера ще немає, але він є у версії з { $store }. Версії в різних магазинах можуть відрізнятися, тож він може не підійти.
cheats-use-trainer = Використати трейнер { $store }
cheats-other-trainer = Інший трейнер...
cheats-not-installed = Не встановлена · додайте гру, щоб користуватися модами
cheats-loading-tag = [ Завантаження ]
cheats-loading = Завантажуємо список читів
# Optional selector: $count
cheats-shown = { $count ->
    [one] { $shown } мод
    [few] { $shown } моди
    [many] { $shown } модів
   *[other] { $shown } мода
}
cheats-no-match = Модів не знайдено
cheats-updated = Гру оновлено
cheats-updated-body = Трейнер ще не підтримує цю версію гри. Деякі моди можуть не працювати, доки трейнер не оновлять.
cheats-set = Задати
cheats-set-done = OK
cheats-execute = Виконати
cheats-execute-done = Готово
cheats-save = Зберегти
# Optional selector: $count
cheats-saved = Збережено { $saved }
cheats-save-tip = Моди, які залишаться ввімкненими наприкінці сесії, автоматично ввімкнуться наступного разу.
cheats-reset = Скинути
cheats-no-collections = Немає колекцій
cheats-collect-tip = Збережіть у колекцію моди, які зараз увімкнено.
cheats-edit = Змінити
cheats-delete = Видалити
cheats-name-field = назва
cheats-cancel = Скасувати
cheats-name = Назва
cheats-icon = Значок
# Optional selector: $count
cheats-collection-mods = { $count ->
    [one] { $mods } мод
    [few] { $mods } моди
    [many] { $mods } модів
   *[other] { $mods } мода
}
cheats-edit-collection = Змінити колекцію
cheats-new-collection = Нова колекція
cheats-pin = Закріпити
cheats-unpin = Відкріпити
# cheats-waits = Turn on { $name } first
# cheats-unsupported = Not supported

## Hotkeys

hotkeys-press-keys = Натисніть клавіші
hotkeys-off = Вимк
hotkeys-in-game = У грі
hotkeys-global = Усюди
hotkeys-enabled = Гарячі клавіші
hotkeys-enabled-hint = гарячі клавіші трейнера під час гри
hotkeys-works-in = Де діють
hotkeys-works-in-hint = у режимі «У грі» клавіші діють, лише коли вікно гри активне
hotkeys-bind-hint = Esc скасувати · Bksp скинути · Del стерти
hotkeys-clash = { $keys } уже зайнято: { $name }
hotkeys-clash-overlay = { $keys } зарезервовано для оверлея
hotkeys-keep = Залишити обидва
hotkeys-rebind = Перепризначити
hotkeys-shared-tip = інший мод теж має цю гарячу клавішу: спрацюють обидва

## Trainer

trainer-none = Немає трейнера
trainer-mods = { $count ->
    [one] { $count } мод
    [few] { $count } моди
    [many] { $count } модів
   *[other] { $count } мода
}
trainer-from = Трейнер { $store }
trainer-version = v{ $version }
trainer-version-unknown = Версія невідома
trainer-not-installed = Не встановлена
trainer-update-pending = Оновлення ще немає
trainer-sessions = { $count ->
    [one] { $count } сесія
    [few] { $count } сесії
    [many] { $count } сесій
   *[other] { $count } сесії
}
trainer-played-min = { $count } хв у грі
# Optional selector: $count
trainer-played-hours = { $hours } год у грі

## Run

run-no-cheats = список читів не завантажено
run-preparing = Підготовка трейнера
run-launching = Запуск гри
run-waiting = Чекаємо на гру
run-attaching = Підключення трейнера
run-stopping = Зупинка трейнера
run-stop = Стоп
run-launch = Гра + трейнер
run-enter = Enter
run-session = Сесія
run-last-session = Остання сесія
run-active = Активно
run-hotkeys = Клавіші
run-idle = Запустіть трейнер, щоб користуватися модами
run-unconfirmed-title = Гру оновлено
run-unconfirmed-body = Трейнер ще не підтримує цю версію гри. Деякі моди можуть не працювати, доки трейнер не оновлять. Однаково запустити?
run-unconfirmed-skip = Запускати завжди
run-ask-cancel = Скасувати
run-unconfirmed-play = Однаково запустити
run-unconfirmed-ask = Питати після оновлення гри
run-unconfirmed-ask-hint = питати перед запуском, якщо версія гри новіша за ту, що підтримує трейнер
run-outside-title = Запустіть гру самі
run-outside-body = Цей трейнер підключається лише до гри, запущеної поза Impulse, а гру не запущено. Запустіть її, дочекайтеся завантаження, потім натисніть Гра + трейнер.
run-outside-start = Запустити гру
run-elevate-title = Гру запущено від імені адміністратора
run-elevate-body = Щоб підключитися до гри разом із гарячими клавішами та оверлеєм, Impulse теж потрібно запустити від імені адміністратора.
run-elevate-restart = Перезапустити від імені адміністратора
run-rival-wait = Чекаємо на закриття { $app }
run-rival-close = Закрити { $app }
run-rival-elevated = Програму { $app } запущено від імені адміністратора: закрийте її самі й запустіть гру знову
# run-unstopped = Mods may stay on until the game restarts
# run-refused = { $name } was not applied

## Map

teleport-failed = Телепорт не вдався: { $why }
map-failed-tag = [ Без карти ]
map-failed = Карта недоступна
map-failed-body = Не вдалося завантажити карту: { $why }.
map-title = Карта
map-none = Для цієї гри немає інтерактивної карти
map-link = Прив'язати карту
map-unlink = Відв'язати карту
map-link-title = Прив'язати карту
map-link-caption = Виберіть свою гру зі списку
map-link-empty = Не знайшли карт для гри з такою назвою.
map-refresh = Оновити
map-tour = Огляд карти
map-data = Дані
map-import-from = Імпортувати з { $source }
map-loading-tag = [ Завантаження ]
map-loading = Завантажуємо карту
map-loading-body = Після першого завантаження мітки й тайли залишаться на диску.
map-search = місце, група або ключове слово
map-search-in = пошук тут
map-search-key = Ctrl F
map-search-clear = Очистити пошук
map-unfinished = Карту ще доповнюють: деяких міток може бракувати, а їхнє розташування може змінитися.
map-view = Показ
map-view-everything = Усе
map-view-nothing = Нічого
map-view-custom = Вибране
map-view-count = { $view } ({ $count })
map-my-views = Мої види
map-view-save-current = Зберегти поточний як вид…
map-view-rename = Перейменувати
map-view-delete = Видалити
map-view-changed = Ви змінили цей вид
map-view-reset = Скинути
map-view-update = Оновити
map-view-save-new = Зберегти як новий…
map-view-show-only = Показати лише це
map-view-show-all = Показати все
map-view-save = Зберегти вид
map-view-rename-title = Перейменувати вид
map-view-name = Назва
map-view-cancel = Скасувати
map-view-keeps = Що зберігається
map-view-groups = Групи на карті
map-view-found = Фільтр знайденого
map-view-all = Усі
map-view-none = Немає
map-view-some = { $names } ({ $shown } з { $all })
map-view-kept = Зберігається окремо для кожної карти на цьому ПК.
map-found = Знайдено
map-found-count = Знайдено
map-found-in = Знайдено · { $group }
map-found-percent = · { $percent }%
map-mark-found = Позначити як знайдену
map-mark-all-found = Позначити всі як знайдені
map-clear-found = Очистити знайдені
map-unfound = Незнайдені
map-back = Назад до всіх груп
map-on-map = На карті
map-teleport = Телепорт
map-teleportable-only = Лише з телепортом
map-teleport-here = Телепорт сюди
map-teleport-height = Висота телепорту
map-teleport-height-hint = Додається до висоти телепорту до міток і місць карти, в одиницях гри
map-pin-here = Мітка тут
map-pin-shot = Мітка тут зі знімком
map-confirm-teleport = Підтвердити телепорт
map-delete-pin = Видалити мітку
map-delete-pin-hint = Прибирає її з «Моїх міток»
map-confirm-delete = Підтвердити видалення
map-confirm-delete-hint = Натисніть ще раз, щоб видалити назавжди
map-add-pin = Додати свою мітку тут
map-my-pin = Моя мітка
map-my-pins = Мої мітки
# Optional selector: $count
map-pin-name = Моя мітка { $number }
map-name-field = назва мітки
map-note-field = нотатка
map-no-pins = Щоб додати мітку, клацніть правою кнопкою миші на карті.
map-group = Група
map-group-none = Без групи
map-group-pick = Виберіть групу
map-group-search = Знайти групу
map-built-in = Вбудовані
map-my-map = Моя карта
map-mine = Моє
map-group-new-in = Нова група в «{ $category }»…
map-category-new = Нова категорія…
map-group-new = Нова група
map-group-name = Назва
map-group-category = Категорія
map-category-name = Назва нової категорії
map-group-color = Колір
map-group-color-follows = Як у категорії
map-group-cancel = Скасувати
map-group-save = Зберегти групу
map-icon = Значок
map-icon-pick = Виберіть значок
map-icon-search = Знайти значок
map-icon-default = Стандартний
map-icon-upload = Завантажити…
map-my-icons = Мої значки
map-my-icon = Мій значок
map-regions = Регіони
map-layer-regions = Регіони
# Optional selector: $count
map-places = { $count ->
    [one] { $places } місце
    [few] { $places } місця
    [many] { $places } місць
   *[other] { $places } місця
}
map-no-matches = Нічого не знайдено. Спробуйте ввести назву групи або коротше слово.
map-show-more = Показати ще { $count }
map-nearby = Поруч
map-copy = Копіювати
map-copied = Скопійовано
map-hide-group = Сховати всю групу «{ $group }» на карті
map-hide-group-hint = Повернути можна перемикачем «На карті» в списку групи
map-this-pin = Ця мітка
map-pin-hide = Сховати цю мітку
map-pin-hide-hint = Прибирає з карти й із підрахунку
map-pin-unhide = Показати цю мітку
map-pin-unhide-hint = Повертає на карту й до підрахунку
map-pin-copy = Зробити свою копію
map-pin-copy-hint = Ховає оригінал і додає вашу копію до цієї групи
map-add-media = Додати медіа
map-media-remove = Прибрати
map-hidden-pins = Сховані мітки
map-pin-drag = Перенесення: Alt + перетягнути
map-video = Відео
map-photo = Фото
map-layer-labels = Назви місць
map-layer-clusters = Об'єднувати мітки поруч
map-layer-mini-clusters = Також на мінікарті
map-layer-rises = Висоти поруч
map-axis-x = X
map-axis-y = Y
map-axis-z = Z
map-open = Відкрити карту
map-sidebar = Перемкнути бічну панель
map-media = Медіа
map-follow = Стежити за гравцем
map-zoom-in = Наблизити
map-zoom-out = Віддалити
map-layers = Шари
map-style = Стиль карти
map-show-on-map = Показати на карті
map-player = Гравець
map-player-accent = Акцент теми
map-player-size = Розмір
map-player-small = Малий
map-player-medium = Середній
map-player-large = Великий
map-player-shape = Форма
map-player-crosshair = Перехрестя
map-player-arrow = Стрілка
map-player-dot = Крапка
map-player-cone = Конус напрямку
map-player-cone-off = Вимк
map-player-cone-short = Короткий
map-player-cone-long = Довгий
map-more = Ще
map-keys-game = Коли вікно гри активне
map-pin-off = Запустіть гру, щоб поставити мітку там, де ви стоїте
map-follow-off = Запустіть гру, щоб увімкнути стеження
map-teleport-off = Запустіть гру, щоб телепортуватися
map-this-spot = Це місце
map-pin-name-new = Моя мітка { $number }
map-teleported = Телепортовано
map-pin-deleted = Мітку видалено
map-imported = Імпортовано
map-import-counts = Знайдено: { $found } · нові мітки: { $added } · оновлено: { $updated }
map-import-failed = Не імпортовано: { $why }
map-pack-export = Експортувати пак…
map-pack-import = Імпортувати пак…
map-pack-export-title = Експортувати пак
map-pack-import-title = Імпортувати пак
map-pack-name = Назва
map-pack-author = Автор
map-pack-description = Опис
map-pack-holds = Що містить
map-pack-counts = Мітки: { $pins } · групи: { $groups } · категорії: { $categories } · сховані: { $hidden }
map-pack-size = Розмір приблизно { $size }
map-pack-with-progress = З моїм прогресом
map-pack-with-views = З моїми видами ({ $count })
map-pack-views = Види: { $count }
map-pack-take-progress = З його прогресом (знайдене лише додається)
map-pack-save = Експортувати…
map-pack-take = Імпортувати
map-pack-restore = Відновити
map-pack-cancel = Скасувати
map-pack-pick = Виберіть пак
map-pack-file = Пак карти
map-pack-saved = Пак експортовано
map-pack-not-saved = Не експортовано: { $why }
map-pack-taken = Пак імпортовано
map-pack-restored = «Мою карту» відновлено
map-pack-unreadable = Це не пак або файл пошкоджено
map-pack-by = Автор: { $author } · версія { $revision }
map-pack-revision = Версія { $revision }
map-pack-elsewhere = Цей пак для «{ $map }»: відкрийте ту карту, щоб імпортувати його.
map-pack-own = Ваш власний пак: «Моя карта» повернеться до цієї версії.
map-pack-newer = Оновлює наявний (версія { $revision }).
map-pack-older = Старіший за наявний (версія { $revision }).
map-pack-same = У вас уже є ця версія.
map-pack-remove = Видалити пак
map-pack-remove-again = Натисніть ще раз, щоб видалити
map-pack-not-removed = Не видалено: { $why }
map-pack-pin-copy-hint = Копію можна змінювати; оригінал залишиться в паку
map-pin-show-anyway = Усе одно показати
map-pin-show-anyway-hint = Повертає на карту, хоча пак її ховає
map-pin-hidden-by = Хто сховав: { $who }
map-hidden-by-you = ви
map-actions = Дії
map-group-new-here = Нова група тут…
map-show-all = Показати всі
map-hide-all = Сховати всі
map-group-show = Показати на карті
map-group-hide = Сховати на карті
map-mark-unfound = Позначити як незнайдену
map-group-edit = Змінити групу…
map-group-edit-title = Змінити групу
map-group-delete = Видалити групу…
map-group-delete-title = Видалити групу
map-group-delete-ask = Видалити групу «{ $name }»? Її мітки залишаться в «Моїх мітках».
map-category-edit = Змінити категорію…
map-category-new-title = Нова категорія
map-category-edit-title = Змінити категорію
map-category-save = Зберегти категорію
map-category-delete = Видалити категорію…
map-category-delete-title = Видалити категорію
map-category-delete-ask = Видалити категорію «{ $name }» та її групи? Їхні мітки залишаться в «Моїх мітках».
map-pin-delete = Видалити мітку…
map-pin-delete-ask = Видалити «{ $name }» назавжди?
map-delete = Видалити
map-pack-turn-on = Увімкнути
map-pack-turn-off = Вимкнути
map-pack-remove-menu = Видалити пак…
map-pack-remove-ask = Видалити пак «{ $name }»? Ваші позначки «Знайдено» на його мітках залишаться.
map-pack-remove-yes = Видалити
map-fold-all = Згорнути все
map-unfold-all = Розгорнути все
map-new = Нове
map-list-which = Які мітки
map-list-all = Усі
map-list-from-packs = З паків
map-pack-details = Деталі…
map-pack-compare = Порівняти на карті
map-compare-original = Оригінал
map-compare-with-packs = З паками
map-pack-changes = Що змінює цей пак
map-pack-added = Додано
map-pack-hidden = Сховано
map-pack-replaced = Замінено копіями пака
map-pack-files = Файли
map-pack-in-group = { $category } / { $group }
map-pack-groups-pins = { $groups ->
    [one] { $groups } група
    [few] { $groups } групи
    [many] { $groups } груп
   *[other] { $groups } групи
} · { $pins ->
    [one] { $pins } мітка
    [few] { $pins } мітки
    [many] { $pins } міток
   *[other] { $pins } мітки
}
map-pack-pins = { $count ->
    [one] { $count } мітка
    [few] { $count } мітки
    [many] { $count } міток
   *[other] { $count } мітки
}
map-pack-files-count = { $icons ->
    [one] { $icons } значок
    [few] { $icons } значки
    [many] { $icons } значків
   *[other] { $icons } значка
} · { $media ->
    [one] { $media } медіафайл
    [few] { $media } медіафайли
    [many] { $media } медіафайлів
   *[other] { $media } медіафайлу
}
map-with-key = { $name } ({ $key })
map-keys-map = На карті
map-find = Пошук
map-sidebar-key = Ctrl B
map-follow-key = F
map-found-key = M
map-teleport-key = T
map-media-turn = Перемкнути медіа
map-media-turn-key = Shift ← →
map-turn = Повернути карту
map-turn-key = Q E · Ctrl або тягти коліщатком
map-north = Північ угорі
map-north-key = N
map-route-track = Відстежувати мітку
map-route-track-key = R
map-route-stop-tracking = Припинити відстеження
map-route-next = Наступна незнайдена
map-route-nearest = Відстежувати найближчу незнайдену
map-sort = Сортування
map-sort-default = Стандартне
map-sort-nearest = Найближчі
map-route-stop = Зупинити
map-route-off = Запустіть гру, щоб відстежувати.
map-route-waiting = Чекаємо на вашу позицію
map-side-n = Пн
map-side-ne = ПнСх
map-side-e = Сх
map-side-se = ПдСх
map-side-s = Пд
map-side-sw = ПдЗх
map-side-w = Зх
map-side-nw = ПнЗх

## Overlay

overlay-dock-mods = Моди
overlay-dock-map = Карта
overlay-dock-session = Сесія
overlay-dock-minimap = Мінікарта
overlay-dock-nearby = Поруч
overlay-dock-toasts = Сповіщення
overlay-nearby-sample-name = Приклад мітки
overlay-nearby-sample-group = Її група
overlay-nearby-sample-note = Тут буде опис мітки, не більше двох рядків.
overlay-nearby-picture = Показувати зображення
overlay-nearby-description = Показувати опис
overlay-nearby-hotkey = Показувати гарячі клавіші
overlay-nearby-hide-after = Ховати картку через
overlay-nearby-never = Ніколи
overlay-nearby-seconds = { $n } с
overlay-nearby-radius = Радіус
overlay-nearby-metres = ~{ $n } м
overlay-minimap-tag = [ Мінікарта ]
overlay-no-live-map = Без мінікарти
overlay-no-live-map-hint = Мінікарта показує, де ви, якщо для гри є карта, а запущений трейнер може визначити вашу позицію.
overlay-ready = Оверлей готовий
overlay-ready-open = Натисніть, щоб відкрити
overlay-found-detail = { $group }, { $name }
overlay-pin-saved = Мітку збережено
overlay-toasts-show-for = Показувати
overlay-toasts-sample-map = Приклад карти
overlay-mods-numbers = Показувати номери
overlay-mods-hotkeys = Показувати гарячі клавіші
overlay-mode = Режим
overlay-mode-hint = у режимі «У грі» оверлей малюється просто в зображенні гри, якщо гра це дозволяє, і фокус лишається у гри
overlay-mode-over = Поверх гри
overlay-mode-in-game = У грі
overlay-unavailable = Оверлей у грі недоступний
overlay-unavailable-body = Схоже, оверлей у грі для цієї гри під Proton недоступний. Натомість скористайтеся пультом: на телефоні або в браузері оверлея Steam (Shift+Tab).
overlay-unavailable-off = Вимкнути оверлей для цієї гри
overlay-unavailable-ok = OK
overlay-hotkey = Клавіша
overlay-hotkey-hint = комбінація з однієї клавіші та модифікаторів, яку не використовують інші програми чи моди; працює, лише коли вікно гри активне
overlay-minimap-hotkey = Клавіша мінікарти
overlay-minimap-hotkey-hint = показує або ховає мінікарту, лише коли вікно гри активне
overlay-zoom-in-hotkey = Мінікарта +
overlay-zoom-in-hotkey-hint = збільшує масштаб мінікарти, лише коли вікно гри активне
overlay-zoom-out-hotkey = Мінікарта −
overlay-zoom-out-hotkey-hint = зменшує масштаб мінікарти, лише коли вікно гри активне
overlay-mark-nearby-hotkey = Позначити мітку поруч
overlay-mark-nearby-hotkey-hint = позначає мітку «Поруч» як знайдену
overlay-show-nearby-hotkey = Показати мітку поруч на карті
overlay-show-nearby-hotkey-hint = відкриває карту оверлея на мітці «Поруч»
overlay-teleport-nearby-hotkey = Телепорт до мітки поруч
overlay-teleport-nearby-hotkey-hint = переміщує вас до мітки «Поруч», якщо трейнер це підтримує
overlay-teleport-back-hotkey = Телепорт назад
overlay-teleport-back-hotkey-hint = повертає вас туди, де ви були до останнього телепорту
overlay-track-next-hotkey = Відстежувати наступну незнайдену
overlay-track-next-hotkey-hint = відстежує найближчу незнайдену мітку, а з кожним натисканням перемикає на наступну
overlay-dock-tracking = Відстеження
overlay-tracking-sample = Натисніть «Відстежувати мітку», щоб стежити за нею тут
overlay-teleported-back = На попереднє місце
overlay-back = Назад
overlay-settings = Налаштування оверлея
overlay-heading-up = Мінікарта повертається за вами
overlay-minimap-nearby = Підсвічувати мітку поруч
overlay-exclusive-title = Ексклюзивний повний екран
overlay-exclusive-body = В ексклюзивному повноекранному режимі оверлей може не з'явитися, а гра може згорнутися. Щоб оверлей працював краще, виберіть віконний режим без рамки в налаштуваннях графіки гри.
overlay-exclusive-chip = Ексклюзивний екран: виберіть режим без рамки
overlay-exclusive-skip = Більше не показувати
overlay-exclusive-ok = OK
overlay-exclusive-ask-hint = питати, коли оверлей відкривається поверх гри в ексклюзивному повноекранному режимі

## Settings

settings = Налаштування
settings-appearance = Вигляд
settings-overlay = Оверлей
settings-hotkeys = Клавіші
settings-app = Програма
settings-resources = Ресурси
settings-sync = Синхронізація
settings-plugins = Плагіни
settings-about = Про Impulse
accent = Акцент
accent-hint = колір позначок активного трейнера
sidebar = Бічна панель
sidebar-hint = що показувати перед назвою гри
sidebar-number = Номер
sidebar-thumbnail = Мініатюра
panels = Панелі
panels-hint = карта й сесія над модами або поряд із ними
panels-top = Зверху
panels-side = Збоку
banner = Банер гри
banner-hint = зображення гри за її назвою
language = Мова
language-hint = мова інтерфейсу Impulse
language-system = Системна
language-option = { $name } ({ $percent }%)
language-override = Перевизначено
language-folder = Відкрити папку
language-folder-tip = Відкрити папку з файлами перекладів
language-export = Експортувати
language-export-tip = Зберегти файл цієї мови, щоб перекласти відсутнє; наявний не перезаписується
language-reload = Перезавантажити
language-reload-tip = Перезавантажити файли перекладів із диска
close-to-tray = Згортати в трей
close-to-tray-hint = закриття вікна ховає Impulse; вийти можна через значок у треї
hide-from-capture = Не показувати в записах
hide-from-capture-hint = вікна Impulse не буде на знімках екрана, записах і стрімах
hide-from-capture-inside = оверлей усередині гри — частина картинки гри: ховається лише вікно Impulse, а не те, що воно малює всередині гри
folder-path = шлях до папки
folder-select = Виберіть папку
folder-choices = Знайдені папки
settings-sounds = Звуки
sounds-toggle-on = Увімкнення
sounds-toggle-on-hint = тон підвищується, коли вмикаєте мод
sounds-toggle-off = Вимкнення
sounds-toggle-off-hint = тон знижується, коли вимикаєте мод
sounds-slider = Повзунки
sounds-slider-hint = клацання на кожній поділці, поки рухаєте повзунок
sounds-number = Числа
sounds-number-hint = клацання щоразу, коли змінюється число
sounds-button = Кнопки
sounds-button-hint = клацання під час виконання мода з кнопкою
sounds-selection = Вибір
sounds-selection-hint = звук, коли вибираєте інший варіант
sounds-listen = Прослухати
sounds-choose = Вибрати свій WAV-файл
sounds-reset = Повернути стандартний звук
sounds-refused = потрібен WAV-файл розміром до 1 МБ
sounds-prompt = Виберіть WAV-файл

## Look

look-preset = Пресети
look-preset-hint = Завантажити або зберегти вигляд
look-preset-default = Стандартний
look-preset-oled = Стандартний-OLED
look-preset-web = Веб
look-name = Назва
look-save = Зберегти
look-rename = Перейменувати
look-delete = Видалити
look-refused-name = Введіть назву
look-refused-full = Забагато збережених виглядів: видаліть один
look-refused-big = Завеликий для збереження
look-accent-auto = Авто
look-mode = Режим
look-mode-hint = Темний або світлий
look-mode-dark = Темний
look-mode-light = Світлий
look-style = Стиль
look-style-hint = М'який або HUD із великими літерами та рамками
look-style-soft = М'який
look-style-hud = HUD
look-surface = Поверхня
look-surface-hint = Як панелі лежать поверх сторінки
look-surface-flat = Пласка
look-surface-subtle = Легка
look-surface-glass = Скло
look-stage = Тло
look-stage-hint = Що розташовано позаду всього
look-stage-plain = Однотонне
look-stage-clean = Чисте
look-stage-noisy = Зернисте
look-stage-grid = Сітка
look-stage-image = Зображення
look-stage-video = Відео
look-media = Файл
look-media-none = Файл не вибрано
look-media-choose = Вибрати файл
look-blur = Розмиття
look-blur-hint = Поверх зображення, у px
look-fps = Макс. fps
look-fps-hint = Кадрів за секунду для відео
look-dim = Затемнення
look-dim-hint = Наскільки перекривається кольором сторінки
look-density = Щільність
look-density-hint = Скільки місця займають елементи
look-density-compact = Компактна
look-density-comfortable = Зручна
look-density-spacious = Простора
look-motion = Анімація
look-motion-hint = Скільки руху в інтерфейсі
look-motion-none = Вимкнено
look-motion-reduced = Зменшена
look-motion-full = Повна
look-theme = Тема
look-layout = Макет
look-color = Колір
look-details = Деталі
look-advanced = Додатково
look-lightness = Світлота акценту
look-lightness-hint = Наскільки світлий вибраний колір
look-chroma = Насиченість акценту
look-chroma-hint = Наскільки яскравий колір
look-hue = Відтінок акценту
look-hue-hint = Положення на колірному колі
look-contrast = Контраст
look-contrast-hint = Наскільки чітко виділяються текст і межі
look-ground = Основа
look-ground-hint = Світлота сторінки
look-lift = Підняття
look-lift-hint = Наскільки панелі виділяються над сторінкою
look-pop-lift = Підняття меню
look-pop-lift-hint = Те саме для меню й діалогів
look-tint = Тонування
look-tint-hint = Домішка акцентного кольору в сірих тонах
look-veil = Вуаль
look-veil-hint = Власний колір поверх того, що позаду
look-frost = Матовість
look-frost-hint = Розмиття позаду, у px
look-pop-veil = Вуаль меню
look-pop-veil-hint = Те саме для меню й діалогів
look-pop-frost = Матовість меню
look-pop-frost-hint = І розмиття позаду них
look-lens = Лінза
look-lens-hint = Наскільки край викривляє фон позаду
look-radius = Заокруглення
look-radius-hint = Радіус кутів, у px
look-text = Розмір тексту
look-text-hint = Основний текст, у px
look-nose = Хвостик
look-nose-hint = Спливне вікно вказує на свій елемент
look-font = Шрифт інтерфейсу
look-mono = Моноширинний шрифт
look-font-default = Стандартний
look-font-list = Установлені шрифти
look-colors = Кольори
look-colors-hint = #RRGGBB, порожнє значення вираховується автоматично
look-color-page = Сторінка
look-color-text = Текст
look-color-success = Успіх
look-color-warning = Попередження
look-color-danger = Небезпека
look-color-info = Інфо
look-color-unset = Авто
look-file = Файл теми
look-file-hint = Вигляд у форматі JSON
look-copy = Копіювати JSON
look-paste = Вставити JSON
look-reset = Скинути

## Remote

remote = Пульт
remote-open = Пульт: керуйте Impulse з телефона
remote-switch = Доступ з телефона
remote-hint = керуйте Impulse з телефона в тій самій мережі
remote-address = Адреса
remote-address-hint = відскануйте QR-код камерою телефона. Код одноразовий і оновлюється кожні п'ять хвилин
# remote-copy-link = copy the pairing link
remote-failed = не вдалося знайти мережеву адресу для підключення
remote-devices = Пристрої
remote-devices-hint = прив'язані телефони й браузери. Якщо забрати доступ, пристрій одразу від'єднається
remote-no-devices = пристроїв поки немає
remote-device = пристрій { $number }
# $client: the app or browser it paired through, by its own name (Chrome, Impulse).
# remote-device-via = { $client } · device { $number }
remote-unknown-device = Браузер
remote-revoke = Забрати доступ
remote-trust = HTTP без шифрування: будь-хто в цій мережі може бачити, що передається. Користуйтеся пультом лише в мережах, яким довіряєте.
remote-blocked = Брандмауер Windows блокує телефони
remote-blocked-body = Дозвольте роботу Impulse у приватних мережах: Windows запитає права адміністратора.
remote-allow = Дозволити в брандмауері
remote-allowing = Чекаємо на відповідь Windows
remote-allow-failed = Правило брандмауера не додано: деталі в розділі «Лог».
remote-public = Ця мережа загальнодоступна
remote-public-body = У загальнодоступній мережі Windows блокує телефони: зробіть її приватною, якщо довіряєте їй.
remote-network-settings = Параметри мережі
remote-tips = Якщо телефон не підключається
remote-tip-network = Підключіть телефон до тієї ж мережі, що й ПК. Не використовуйте мобільний інтернет, гостьовий Wi-Fi чи VPN.
remote-tip-firewall = Брандмауер Windows може заблокувати Impulse без попередження, особливо в загальнодоступній мережі. Змініть тип мережі на приватний або додайте Impulse до дозволених програм: Безпека Windows > Брандмауер і захист мережі > Дозволити роботу з програмою через брандмауер.
remote-tip-isolation = Деякі роутери не дають пристроям у Wi-Fi бачити одне одного. Вимкніть ізоляцію AP або клієнтів у налаштуваннях роутера чи спробуйте іншу мережу.
remote-note-changed = Список змінився. Спробуйте ще раз.
remote-note-not-live = Спершу запустіть гру.
remote-note-busy = Уже запущено іншу сесію або трейнер ще недоступний.
remote-note-nothing-on = Спершу ввімкніть хоча б один мод.
remote-note-name = Спершу назвіть колекцію.
remote-note-full = Забагато колекцій для цього трейнера.
# remote-start-busy = Another run is on.
# remote-start-not-installed = Not installed on this PC.
# remote-start-not-hosted = Only the game Impulse was started for can run here.
# remote-start-no-trainer = The trainer is not loaded yet.

## Plugins

plugins-install = Встановити
plugins-install-hint = виберіть папку або .zip із manifest.json і підтвердьте, до яких адрес плагін матиме доступ
plugins-folder = Папка
plugins-zip = ZIP
plugins-pick-folder = Виберіть папку плагіна
plugins-pick-zip = Виберіть .zip плагіна
plugins-none = плагінів немає
plugins-approve-title = Встановити { $name } { $version }?
plugins-replaces = замінює версію { $version }
plugins-hosts = Завантажує з
plugins-links = Відкриває посилання на
plugins-no-hosts = немає
plugins-new = Новий
plugins-sandbox = Плагін працює в пісочниці й має доступ лише до вказаних адрес. Встановлюйте лише плагіни, яким довіряєте.
plugins-approve = Дозволити
plugins-cancel = Скасувати
plugins-version = версія { $version } · { $size } на диску
plugins-remove = Видалити
plugins-value = значення

## Resources

media-pictures = Зображення
media-pictures-hint = обкладинки ігор і фото на мітках
media-tiles = Тайли карт
media-tiles-hint = фрагменти карт, які ви відкривали
media-videos = Відео
media-videos-hint = відео на мітках
resources-reading = Рахуємо обсяг...
resources-in-use = Зайнято
resources-in-use-hint = усе, що Impulse зберігає на цьому ПК
resources-clear = Очистити
resources-on-restart = Після перезапуску
resources-clears-on-restart = Очиститься після перезапуску
resources-clear-caches = Очистити весь кеш
resources-clear-caches-hint = ваші дані зі списку нижче збережуться
resources-clear-all = Очистити все
resources-limit = Ліміт медіа
resources-limit-hint = якщо медіафайли займають більше місця, ніж дозволено, першими видаляються ті, які найдовше не відкривали
resources-limit-500m = 500 МБ
resources-limit-1g = 1 ГБ
resources-limit-2g = 2 ГБ
resources-limit-5g = 5 ГБ
resources-limit-none = Без ліміту
resources-kept = Ваші дані
resources-progress = Прогрес на картах
resources-progress-hint = знайдені та власні мітки
resources-synced = синхронізовано
resources-hotkeys = Гарячі клавіші
resources-hotkeys-hint = призначені вами комбінації клавіш
resources-logs = Логи
resources-logs-hint = до двох файлів; записи можна переглянути в розділі «Лог»
resources-reset = Скинути
resources-reset-title = Скинути гарячі клавіші
resources-reset-ask = Усі призначені вами комбінації повернуться до стандартних у трейнері.
resources-data-folder = Папка з даними
resources-open = Відкрити
resources-map-delete = Видалити
resources-map-shown = На екрані
resources-delete-title = Видалити дані цієї карти?
resources-delete-ask = { $name }: знайдене, ваші мітки, групи й паки зникнуть із цього ПК.
resources-unused = Невикористані зображення й кліпи
resources-unused-hint = жодна мітка на них не посилається
resources-clean-up = Очистити
resources-bytes = { $size } Б
resources-kilobytes = { $size } КБ
resources-megabytes = { $size } МБ
resources-gigabytes = { $size } ГБ
resources-terabytes = { $size } ТБ

## Log

log-title = Лог
log-error = Error
log-warn = Warn
log-info = Info
log-debug = Debug
log-filter = пошук у записах
log-follow = Автопрокрутка
log-copy-all = Копіювати все
log-copy = Копіювати { $count }
log-copied = Скопійовано
log-clear = Очистити
log-folder = Папка
log-detail-empty = Виберіть рядок, щоб прочитати й виділити весь запис

## About

about-version = Версія { $version }
about-tagline = Безкоштовно і з відкритим кодом
about-intro = Impulse робить одна людина у вільний час. Він безкоштовний і має відкритий вихідний код. Зірка на GitHub, звіт про помилку чи чашка кави допомагають проєкту жити.
about-github = GitHub
about-github-hint = читайте код, стежте за релізами й поставте зірку, щоб проєкт знаходили частіше
about-star = Зірка
about-discord = Discord
about-discord-hint = поставте запитання, попросіть гру чи функцію, поспілкуйтеся з іншими користувачами
about-join = Приєднатися
about-bug = Знайшли помилку?
about-bug-hint = створіть issue: що сталося і чого ви очікували. Допоможе Лог із рядка стану
about-report = Повідомити
about-support = Підтримати Impulse
about-support-hint = безкоштовно і з відкритим кодом: чашка кави оплачує час, який іде на кожне оновлення
about-coffee = Почастувати кавою
about-contact = Контакт
about-contact-hint = усе інше або особисте питання: { $address }
about-email = Пошта
alpha = Альфа
plugins-alpha-hint = плагіни експериментальні: формат може змінитися, а плагін може перестати працювати після оновлення

## Updates

update-title = Оновлення
update-state-idle = версія { $version }
update-state-current = у вас остання версія, { $version }
update-state-skipped = версія { $version } пропущена: Перевірити запропонує її знову
update-state-checking = перевіряємо оновлення...
update-state-available = доступна версія { $version }
update-state-downloading = завантажуємо { $version }...
update-state-ready = версія { $version } готова: перезапустіть Impulse, щоб встановити її
update-check-failed = не вдалося зв'язатися зі списком релізів
update-install-failed = не вдалося встановити оновлення
update-check = Перевірити
update-changelog = Що нового
update-channel = Канал оновлень
update-channel-hint = пре-релізи приходять раніше й можуть бути нестабільними; повернення на стабільний канал ніколи не знижує версію
update-channel-stable = Стабільний
update-channel-pre = Пре-реліз
update-auto = Перевіряти оновлення
update-auto-hint = під час запуску й раз на кілька годин; запитується лише список релізів, нічого про вас не надсилається
update-title-available = Доступне оновлення
update-title-new = Що нового в { $version }
update-from-to = з { $current } на { $latest }
update-later = Пізніше
update-skip = Пропустити цю версію
update-restart = Перезапустити
update-close = Закрити
update-busy = працює трейнер: оновлення встановиться, коли ви закриєте Impulse
update-no-notes = опису релізу немає
update-chip-available = Оновлення { $version }
update-chip-downloading = Завантаження...
update-chip-ready = Перезапуск для оновлення
update-changelog-hint = що змінилося в кожній версії
update-open = Відкрити

## Help

help = Довідка
help-filter = пошук у довідці
help-tour = Огляд
help-start = Почати
help-no-match = Нічого не знайдено: запитайте в Discord
tour-next = Далі
tour-done = Готово
tour-back = Назад
tour-skip = Пропустити крок
tour-exit = Завершити огляд
tour-missing = Цього елемента немає на екрані: пропустіть крок або завершіть огляд.
tour-onboarding-title = Початок роботи
tour-onboarding-keywords = старт початок основи огляд знайомство де що
tour-onboarding-search = Тут можна знайти будь-яку гру з трейнером або натиснути Ctrl K будь-де у програмі.
tour-onboarding-add = Гри немає у списку? Додайте її тут, вибравши .exe-файл.
tour-onboarding-links = Приєднуйтеся до нашого Discord, щоб стежити за новинами, повідомляйте про помилки на GitHub або підтримайте Impulse як спонсор.
tour-onboarding-log = Щось пішло не так? Причину видно тут, у лозі. Додайте його, коли повідомлятимете про помилку.
tour-onboarding-hotkey = Хочете іншу клавішу? Натисніть на гарячу клавішу мода й укажіть потрібну комбінацію.
tour-onboarding-hotkeys = Гарячі клавіші працюють, поки запущено гру. Щоб змінити комбінацію, відкрийте гру й натисніть на гарячу клавішу мода.
tour-onboarding-settings = Відкрийте «Налаштування», щоб налаштувати оверлей, клавіші, звуки, мову й вигляд Impulse.
tour-onboarding-remote = Керуйте модами з телефона або з браузера в оверлеї Steam.
tour-onboarding-help = Маєте запитання? Огляди й відповіді завжди тут, а ще їх відкриває F1.
tour-map-title = Карта
tour-map-view = Тут можна вибрати, що показувати на карті, або зберегти вибрані фільтри як вид і повертатися до них в один клік. Паки теж можуть додавати власні види.
tour-map-menus = Клацніть правою кнопкою на рядку, щоб показати лише цю групу, позначити всі її мітки як знайдені або змінити створену вами групу. Клацніть правою кнопкою на карті, щоб поставити там свою мітку або телепортуватися, якщо трейнер це підтримує.
tour-map-layers = Змініть стиль карти й виберіть, що на ній показувати.
tour-map-more = У цьому меню є мітки на вашій позиції, паки та клавіші карти. Відкрийте його, щоб продовжити.
tour-map-pin-here = Поки гра запущена, ставте мітку там, де стоїте, за бажання зі знімком екрана. Для обох дій є гарячі клавіші, які працюють і в грі.
tour-map-packs = Карта застаріла або на ній бракує дрібних знахідок? Пак від іншого гравця додає його мітки, ховає зниклі з гри й пересуває ті, що змістилися. Імпортуйте пак тут або експортуйте свій, щоб поділитися ним. Пак можна будь-коли вимкнути, а ваші власні мітки залишаться без змін.
tour-map-again = Звідси можна будь-коли пройти цей огляд знову.
answer-missing-game-title = Моєї гри немає у списку
answer-missing-game-body = Impulse показує ігри, про які знають ваші лаунчери. Пошук (Ctrl K) знайде будь-яку гру з трейнером, а кнопка «Додати гру» дає змогу вказати .exe гри, установленої в іншому місці.
answer-missing-game-keywords = не знайдено немає список додати exe файл виявлення встановлені
answer-hotkeys-title = Гарячі клавіші не працюють
answer-hotkeys-body = Гарячі клавіші працюють, лише коли запущено трейнер. Перевірте в розділі «Налаштування» > «Клавіші», чи їх увімкнено. Режим «У грі» діє, лише коли вікно гри активне.
answer-hotkeys-keywords = гарячі клавіші клавіатура не працює
answer-overlay-title = Оверлей не з'являється
answer-overlay-body = В ексклюзивному повноекранному режимі оверлей може не з'являтися: перемкніть гру на віконний режим без рамки. У параметрах гри (⋯) можна перемикати оверлей між режимами «У грі» та «Поверх гри».
answer-overlay-keywords = оверлей hud не видно повний екран ексклюзивний без рамки

## Wand

wand-store-maps = Карти
wand-store-maps-hint = мітки, регіони та значки
wand-store-catalog = Каталог
wand-store-catalog-hint = список ігор та ім'я вашого облікового запису
wand-store-trainers = Трейнери
wand-store-trainers-hint = списки читів
wand-store-trainer-files = Файли трейнерів
wand-store-trainer-files-hint = DLL трейнерів із CDN
wand-store-browser = Браузер
wand-store-browser-hint = кеш WebView2
wand-folder = Папка Wand
wand-folder-hint = звідси Impulse бере файли трейнерів
wand-folder-empty = у цій папці немає файлів трейнерів Wand
wand-folder-unset = відсутні файли трейнерів Wand
wand-part-files = Файли трейнерів
wand-part-files-site = Установіть Wand із його сайту й увійдіть там (рекомендовано)
wand-part-files-about = Файли Wand для запуску трейнерів, приблизно 70 МБ
wand-part-browser = WebView2 Runtime
wand-part-browser-about = Браузер Microsoft для входу в обліковий запис, приблизно 300 МБ
# tables-name = Cheat tables
# tables-kind = Cheat Engine table
# tables-folder = Cheat Engine folder
# tables-folder-hint = where cheat tables' Cheat Engine is copied from
# tables-folder-empty = no Cheat Engine in this folder
# tables-part-about = runs cheat tables, about 90 MB
# tables-part-site = Download it from its maker's site
# tables-read-failed = Cheat Engine could not read this table
# tables-not-a-table = not a Cheat Engine table
# tables-ce-closed = Cheat Engine closed
# tables-set-refused = The table may not fit this game version
# tables-unreached = Not reached yet: play on and try again
# tables-ungrouped = General
wand-files-unsigned = завантажений файл не має підпису WeMod
wand-browser-unfinished = інсталятор WebView2 не завершив роботу
wand-category-challenge = Випробування
wand-category-enemies = Вороги
wand-category-game = Гра
wand-category-inventory = Інвентар
wand-category-physics = Фізика
wand-category-player = Гравець
wand-category-stats = Показники
wand-category-teleport = Телепорт
wand-category-vehicles = Транспорт
wand-category-weapons = Зброя
wand-signed-out = ваша сесія Wand завершилася: увійдіть знову
wand-not-installed = ви не ввійшли у Wand
wand-login-refused = неправильні пошта, логін або пароль
wand-login-unchecked = перевірку безпеки не прийнято, спробуйте ще раз
wand-login-unfinished = перевірку безпеки не завершено, спробуйте ще раз
wand-form-google = Обліковий запис, створений через Google, ще не має пароля: скиньте його, щоб задати новий.
wand-form-wine = Або скопіюйте %APPDATA%\wemod із ПК на Windows, де виконано вхід у Wand, до ~/.local/share/impulse/Roaming/wemod і запустіть програму знову.
wand-probe-failed = перевірка з'єднання з Wand теж не вдалася. Перевірте підключення, налаштування VPN або проксі
wand-probe-ok = перевірка з'єднання з Wand пройшла, але запит до API не вдався з невідомої причини
wand-proxy-missing = у папці Wand немає GameLauncher.exe, оновіть Wand або вкажіть його поточну папку
wand-proxy-failed = не вдалося підготувати гру до запуску без античита
wand-proxy-restart = античит гри запущено: закрийте гру та запустіть її з трейнером
wand-service-silent = служба Wand не відповіла, оновіть Wand або вкажіть його поточну папку
# wand-service-taken = another trainer is still running in the game: restart the game, then try again
wand-activate-unsupported = цьому трейнеру потрібен власний спосіб завантаження Wand, його поки не підтримано
wand-trainer-file-missing = файл трейнера не знайдено (404): відкрийте гру знову чи запустіть трейнер один раз у Wand

## Panel

panel-drawer-close = Закрити
panel-search-clear = Очистити пошук
panel-link-open = Онлайн
panel-link-connecting = Підключення
panel-link-lost = Офлайн
panel-connection-title = Підключення
panel-connection-pairing = Щоб прив'язати ще один пристрій, натисніть значок телефона вгорі вікна Impulse на ПК. Відскануйте QR-код пристроєм, який хочете підключити.
# outdated, English now: The language and the theme follow Impulse.
panel-connection-follows = Мова й акцентний колір тут такі самі, як в Impulse.
# panel-connection-address = PC
# panel-connection-link = Link
# panel-connection-since = Since
# panel-link-lost-body = Link lost. The mods wait until Impulse answers again.
panel-placeholder-refused = Не вдалося прив'язати пристрій
panel-placeholder-refused-body = Код уже використано, він більше не діє або було забагато спроб. Ще раз відскануйте QR-код в Impulse.
panel-placeholder-outdated = Оновіть сторінку
panel-placeholder-outdated-body = Impulse оновився. Ця сторінка ще зі старої версії.
panel-placeholder-reload = Оновити
panel-placeholder-offline = Немає підключення
# panel-offline-step-1 = Open Impulse on your PC.
# panel-offline-step-2 = Click the phone button in its title bar.
# panel-offline-step-3 = Turn phone access on and scan the QR code.
# panel-offline-step-4 = Keep this device on the same network.
panel-placeholder-connecting = Підключаємося до Impulse
panel-placeholder-pick = Виберіть гру
panel-placeholder-pick-body = Гру не відкрито. Виберіть гру в бібліотеці.
panel-placeholder-browse = Відкрити бібліотеку
panel-library-title = Бібліотека
panel-library-count = { $count ->
    [one] { $count } гра
    [few] { $count } гри
    [many] { $count } ігор
   *[other] { $count } гри
}
panel-library-search = Пошук ігор
panel-library-playing = У грі
panel-library-favorites = Обране
panel-library-all = Усі ігри
# panel-library-live = Live
panel-library-no-match = Немає ігор за запитом «{ $query }»
panel-library-empty = Бібліотека порожня.
panel-game-start = Запустити гру й трейнер
panel-game-stop = Зупинити трейнер
panel-game-favorite = Додати до обраного
panel-game-unfavorite = Прибрати з обраного
panel-run-idle = Не запущено
panel-run-starting = Запускаємо
panel-run-live = Трейнер активний
panel-run-stopping = Зупиняємо
# outdated, English now: Failed
panel-run-failed = Не вдалося запустити
# panel-run-start = Start
# panel-run-stop = Stop
# panel-session = Session
# panel-session-on = { $on }/{ $toggles } on
panel-sheet-none = Трейнера ще немає
panel-sheet-none-body = Для цієї гри ще немає трейнера. Щойно він з'явиться, Impulse позначить гру в бібліотеці.
panel-sheet-pending = Завантажуємо список читів
panel-sheet-failed = Список читів не завантажено
panel-sheet-search = Пошук модів
panel-sheet-start-first = Запустіть гру, щоб користуватися модами.
panel-sheet-no-match = Немає модів за запитом «{ $query }»
panel-sheet-matches = { $count ->
    [one] { $count } збіг
    [few] { $count } збіги
    [many] { $count } збігів
   *[other] { $count } збігу
}
panel-section-mods = { $count ->
    [one] { $count } мод
    [few] { $count } моди
    [many] { $count } модів
   *[other] { $count } мода
}
panel-cheat-pin = Закріпити «{ $name }»
panel-cheat-unpin = Відкріпити «{ $name }»
# panel-cheat-keys = Hotkeys: { $keys }
# panel-off = Off
# panel-on = On
# panel-cheat-waits = Turn on { $name } first
# panel-cheat-unsupported = Not supported
panel-actions-reset = Скинути
panel-actions-collect = Колекція
panel-actions-forget = Видалити колекцію «{ $name }»
# panel-collections-title = Collections
# panel-collections-none = No collections
# panel-forget-title = Delete the collection { $name }?
# panel-forget-body = The mods stay as they are.
# panel-forget-confirm = Delete
# panel-reset-title = Turn every mod off?
# panel-reset-body = Every mod goes off now. Pins and collections stay.
# panel-cancel = Cancel
panel-collect-title = Нова колекція
panel-collect-tip = Збережіть у колекцію моди, які зараз увімкнено.
panel-collect-name = Назва
panel-collect-save = Зберегти
panel-control-press = Активувати
panel-control-apply = Застосувати
# panel-control-staged = Not applied
panel-control-value = { $name }: значення
panel-control-decrease = Зменшити значення «{ $name }»
panel-control-increase = Збільшити значення «{ $name }»
panel-control-no-options = Немає варіантів
# panel-notes = Notes
# panel-note-dismiss = Dismiss
# panel-scan = Scan QR code

## Android app

# android-pair-title = Pair with your PC
# android-pair-body = In Impulse on your PC, click the phone button in the title bar and scan its QR code.
# android-scan = Scan QR code
# android-scan-prompt = Point at the QR code in Impulse
# android-scan-wrong = Not an Impulse QR code
# android-connecting = Connecting to Impulse
# android-unreachable-title = Can't reach Impulse
# android-unreachable-body = Check that Impulse is open with phone access on, on the same network.
# android-retry = Retry
# android-camera-off-title = No camera access
# android-camera-off-body = Allow the camera in settings to scan the QR code.
# android-network-off-title = No local network access
# android-network-off-body = Allow nearby devices in settings to reach your PC.
# android-settings = Open settings
# android-webview-old-title = Update Android System WebView
# android-webview-old-body = This version is too old to show the panel.
# android-update = Update

## SYNC
sync-title = Ваші карти на кожному ПК
sync-intro = Увійдіть через Google один раз. Знайдені та власні мітки будуть із вами на кожному ПК з Impulse.
sync-connect = Підключити Google Drive
sync-reconnect = Підключити знову
sync-waiting = Завершіть вхід у браузері.
sync-open-again = Відкрити браузер ще раз
sync-cancel = Скасувати
sync-refused = Нічого не підключено.
sync-not-connected = Не вдалося ввійти. Спробуйте ще раз.
sync-unreachable = Не вдалося зв'язатися з Google Drive.
sync-note-folder = Лише прихована папка Impulse у вашому Google Drive. До інших файлів доступу немає.
sync-note-newest = Перемагає найновіша зміна, окремо для кожної мітки. Без зайвих запитань.
sync-note-disconnect = Відключитися можна будь-коли. Синхронізовані дані залишаться на цьому ПК.
sync-kept = Що синхронізується
sync-kind-maps = Прогрес на картах і мітки
sync-kind-maps-hint = знайдені мітки, ваші мітки, групи, значки
sync-kind-files = Зображення й кліпи
sync-kind-files-hint = медіафайли на ваших мітках
sync-connected = Google Drive, підключено
sync-disconnect = Відключити
sync-state-synced = Синхронізовано
sync-state-synced-now = Синхронізовано щойно
sync-state-synced-minutes = Синхронізовано { $n } хв тому
sync-state-synced-hours = Синхронізовано { $n } год тому
sync-state-syncing = Синхронізація
sync-state-unchecked = Ще не синхронізовано
sync-state-offline = Офлайн
sync-state-signed-out = Увійдіть знову
sync-state-full = У Google Drive закінчилося місце
sync-state-failed = Остання синхронізація не вдалася
sync-about-synced = перевіряє кожні кілька хвилин і коли ви щось змінюєте
sync-about-manual = автосинхронізацію вимкнено
sync-about-checking = перевіряємо Google Drive
sync-about-progress = карта { $done } з { $of }
sync-about-files = зображення й кліпи, { $done } з { $of }
sync-about-writing = зберігаємо в Google Drive
sync-about-offline = зміни чекають тут, доки повернеться мережа
sync-about-offline-manual = натисніть «Синхронізувати», коли повернеться мережа
sync-about-failed = спробуємо знову за кілька хвилин
sync-about-failed-manual = натисніть «Синхронізувати», щоб спробувати ще раз
sync-about-unchecked = натисніть «Синхронізувати», щоб надіслати зміни з цього ПК
sync-about-pending = перша перевірка ще не запускалася
sync-signed-out-title = Google більше не приймає збережений вхід.
sync-signed-out-hint = Нічого не втрачено: зміни чекають на цьому ПК.
sync-full-title = У Google Drive закінчилося місце.
sync-full-hint = Нічого не синхронізуватиметься, доки не з'явиться місце.
sync-files-full-hint = Зображення й кліпи чекають, коли з'явиться місце. Прогрес і мітки синхронізуються далі.
sync-now = Синхронізувати
sync-in-drive = У Google Drive
sync-in-drive-hint = усе, що Impulse там зберігає
sync-in-drive-of = усе, що Impulse там зберігає, з ваших { $size }
sync-auto = Синхронізувати автоматично
sync-auto-hint = після змін, під час запуску й кожні кілька хвилин
sync-stays = Залишається на кожному ПК: камера й види, установлені ігри, вікно.
sync-privacy = Політика конфіденційності
