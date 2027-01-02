## Об Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Как работает Impulse? Это патч для Wand?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

Нет. Impulse - отдельное приложение. Оно не патчит и не меняет Wand и работает без приложения Wand.

Impulse не делает трейнеры. Он запускает чужие и даёт к ним список модов, хоткеи, оверлей и карты. Трейнеры берутся из двух независимых источников:

- **Трейнеры Wand** берутся из онлайн-каталога Wand. Impulse входит в ваш аккаунт Wand, скачивает трейнер для вашей игры и запускает его.
- **Таблицы CE** - это файлы `.CT`, которые вы находите и импортируете сами. Impulse запускает их через Cheat Engine, установленный на вашем ПК.

В обоих случаях трейнер загружается в запущенную игру и меняет в её памяти, например, здоровье или выносливость. Если выключить один источник, пропадут только его трейнеры, второй продолжит работать.

</details>

<details>
<summary>Это законно? Вы что-то патчите или взламываете?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

Ничего не патчим и не взламываем. Impulse не меняет файлы и делает для вашего аккаунта то же, что официальный клиент. Проект независимый и не связан ни с одним издателем. Это не юридическая консультация.

</details>

<details>
<summary>Можно ли запустить Impulse на Linux?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

Да, экспериментально, через Steam и Proton. В [руководстве по Linux](Linux.md) описаны запуск через Steam и подключение к уже запущенной игре.

</details>

<details>
<summary>Есть ли ограничение по времени или платная версия?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

Нет. В Impulse нет ограничений по времени и платных функций. У игр и поставщиков трейнеров могут быть свои условия.

</details>

<details>
<summary>Нужны ли приложение или аккаунт Wand?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

Приложение Wand не нужно. Аккаунт Wand нужен, но только для трейнеров Wand.

Словом «Wand» здесь называют три разные вещи:

| | Нужно ли это? |
|---|---|
| **Приложение Wand** на ПК | **Нет.** Impulse сам скачивает несколько файлов, которые запускают трейнеры Wand. Если приложение установлено, Impulse берёт его файлы и не меняет их. Пока вы пользуетесь трейнером Wand в Impulse, приложение должно быть закрыто. |
| **Аккаунт Wand** | **Да, для трейнеров Wand.** Они приходят с серверов Wand, а те требуют аккаунт. |
| **Трейнеры Wand** в Impulse, в разделе **Настройки > Источники** | **Да, для трейнеров Wand.** Этот переключатель не связан с приложением Wand: он включает источник трейнеров. Если его выключить, все они пропадут из Impulse. |

Если вы пользуетесь только таблицами Cheat Engine, от Wand ничего не нужно. Понадобится только установленный Cheat Engine.

</details>

<details>
<summary>Что работает без интернета?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** локальные таблицы работают, если установлен Cheat Engine. Скриптам самой таблицы интернет может понадобиться.
- **Wand:** один раз запустите трейнер с интернетом. Если просто открыть список модов, трейнер не скачается. Новую версию, возможно, придётся скачать отдельно.
- **Карты:** заранее откройте нужные места в нужном масштабе. [Фото и видео точек](Maps.md#download-pin-media) скачиваются отдельно.
- **Справка:** нажмите **F1**, чтобы читать вики без интернета. Для картинок нужна сеть.

Перед поездкой проверьте всё без сети. Интернет может понадобиться самой игре или лаунчеру.

</details>

<details>
<summary>Замедлит ли он игру?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

По нашим замерам на Windows Impulse в простое занимает около 50-60 МБ памяти. С картами, видео и оверлеем может быть больше. Если FPS упал, [выключите оверлей для этой игры](Overlay.md#turn-off-the-overlay) и сравните на той же сцене.

</details>

<details>
<summary>Антивирус ругается на Impulse. Это безопасно?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

Трейнеры меняют память запущенной игры, и антивирус может на это среагировать. Но не считайте срабатывание ложным заранее. Посмотрите, на какой файл он указывает, и [проверьте загрузку](Troubleshooting.md#verify-your-download), прежде чем что-то запускать. Антивирус не выключайте.

</details>

## Игры и трейнеры
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Какие игры поддерживает Impulse?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

Ищите [трейнер Wand](Games-and-trainers.md#pick-a-wand-trainer) или таблицу Cheat Engine под вашу игру, магазин и версию. Мы не делаем трейнеры и не принимаем заявки на новые. Можно [использовать оверлей и карты без трейнера](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>Можно ли использовать в сетевой игре?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Используйте Impulse только в одиночной игре. Даже без модов античит может заблокировать оверлей или забанить ваш аккаунт.

</details>

<details>
<summary>Что такое файл .CT? Любая ли таблица заработает?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Таблица Cheat Engine - это файл с переключателями, значениями и скриптами для игры. Impulse запускает её через Cheat Engine. Некоторые записи работают только после включения другой записи, требуют доверия к коду Lua или не поддерживаются. [Как импортировать таблицу](Cheat-Engine-tables.md)

</details>

<details>
<summary>Можно ли запустить Wand и .CT вместе?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

Да. В Impulse [сначала запустите трейнер Wand, затем подключите таблицу](Cheat-Engine-tables.md#use-a-table-alongside-wand). Не меняйте одно и то же значение в обоих.

</details>

<details>
<summary>Мод перестал работать. Кто его починит?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Проверьте тот же трейнер в Wand или ту же таблицу в Cheat Engine без Impulse. Если и там не работает, напишите автору. Если не работает только в Impulse, [сообщите нам и приложите лог](Troubleshooting.md#report-a-bug).

</details>

## Карты и телефоны
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>Есть ли для моей игры интерактивная карта?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

Посмотрите, есть ли превью карты на странице игры. Карты приходят от поставщиков, в том числе от Wand и [плагинов](Plugins.md). Если у игры есть трейнер, это ещё не значит, что есть карта, ваше положение на ней или телепорт. Если карты нет, можно [сделать свою](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>Можно ли перенести прогресс на карте из Wand?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

Да. Откройте карту и выберите **⋯ > Импорт из Wand**. Это [перенос в одну сторону](Map-progress.md), а не автоматическая синхронизация.

</details>

<details>
<summary>Можете исправить устаревшую карту или точку?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

Исходную карту поддерживает её поставщик. Вы можете [передвинуть свою копию точки](Maps.md#fix-a-misplaced-pin) или импортировать исправления другого игрока. Если в источнике точка стоит правильно, а в Impulse нет, [сообщите нам](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>Можно ли открыть карты на Android или iPhone?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

Да. Откройте [пульт управления](Remote-panel.md) в браузере телефона или в приложении для Android и нажмите **Карта**. Игра и трейнер по-прежнему работают на ПК.

</details>

<details>
<summary>Что такое плагины и где их взять?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

Плагины добавляют источники контента. Например, [Impulse Maps Extended](Plugins.md) добавляет карты с MapGenie. Поддержка плагинов пока в альфе.

</details>

## Настройки и поддержка
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>Как найти настройку или пройти обучение ещё раз?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

В главном окне нажмите **Ctrl+K**: так находятся игры, настройки, действия и вопросы из вики. По **F1** открываются полнотекстовый поиск и повтор обучающего тура. [Пример](Search-and-help.md)

</details>

<details>
<summary>Где Impulse хранит мои данные?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

На Windows в `%LOCALAPPDATA%\Impulse`, на Linux в `~/.local/share/impulse/Local/Impulse`. Чтобы открыть папку, перейдите в **Настройки > Ресурсы > Папка данных** и нажмите **Открыть**.

В ней лежат настройки, хоткеи, таблицы, прогресс на картах и логи. Если удалить `Impulse.exe`, они останутся. Чтобы сделать копию, закройте Impulse и скопируйте папку. На другом ПК придётся войти заново.

Чтобы удалить и локальные данные, на Windows используйте **Настройки > Ресурсы > Удалить Impulse**.

</details>

<details>
<summary>Как выключить оверлей?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

В **Настройки > Оверлей > Режим** выберите **Выкл**. Чтобы сделать это [только для одной игры](Overlay.md#turn-off-the-overlay), откройте **⋯ > Режим оверлея** на её странице.

</details>

<details>
<summary>Можно ли сменить тему?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

Да. В [Настройки > Оформление](Appearance.md) можно выбрать готовую тему или сохранить свою.

</details>

<details>
<summary>Добавите мой язык?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

Сейчас мы не добавляем новые языки. Вы можете [перевести интерфейс у себя](Localization.md), взяв за основу английский.

</details>

<details>
<summary>Как поддержать проект?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[Поставьте звезду репозиторию или отправьте донат](https://github.com/tweak-for-me/impulse#support), помогите кому-нибудь в [Discord](https://discord.gg/kVZX6EBWwx) или пришлите [сообщение об ошибке](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml), которую мы сможем повторить.

</details>
