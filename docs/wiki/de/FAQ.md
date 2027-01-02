## Über Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Wie funktioniert Impulse? Ist es ein Wand-Patch?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

Nein. Impulse ist eine eigenständige App. Sie patcht oder verändert Wand nicht und läuft auch ohne die Wand-App.

Impulse erstellt keine eigenen Trainer, sondern startet Trainer von anderen und bietet dir dafür Mod-Liste, Hotkeys, Overlay und Karten. Die Trainer stammen aus zwei unabhängigen Quellen:

- **Wand-Trainer** kommen aus dem Online-Katalog von Wand. Impulse meldet sich bei deinem Wand-Konto an, lädt den passenden Trainer herunter und startet ihn.
- **CE-Tabellen** sind `.CT`-Dateien, die du selbst suchst und importierst. Impulse führt sie über das auf deinem PC installierte Cheat Engine aus.

In beiden Fällen lädt sich der Trainer in das laufende Spiel und verändert Werte wie Gesundheit oder Ausdauer im Speicher. Schaltest du eine Quelle ab, verschwinden nur ihre Trainer. Die andere läuft weiter.

</details>

<details>
<summary>Ist das legal? Wird etwas gepatcht oder gecrackt?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

Weder gepatcht noch gecrackt. Impulse ändert keine Dateien und macht für dein eigenes Konto dasselbe wie der offizielle Client. Das Projekt ist unabhängig und gehört zu keinem Publisher. Keine Rechtsberatung.

</details>

<details>
<summary>Läuft Impulse unter Linux?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

Ja, experimentell über Steam und Proton. Im [Linux-Leitfaden](Linux.md) steht, wie du Spiele über Steam startest und dich mit einem laufenden Spiel verbindest.

</details>

<details>
<summary>Gibt es ein Zeitlimit oder eine kostenpflichtige Version?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

Nein. Impulse hat weder Zeitlimits noch Bezahlfunktionen. Für Spiele und Trainer-Anbieter gelten deren eigene Bedingungen.

</details>

<details>
<summary>Brauche ich Wand oder ein Wand-Konto?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

Die Wand-App brauchst du nicht. Ein Wand-Konto brauchst du nur für Wand-Trainer.

„Wand“ kann hier drei verschiedene Dinge meinen:

| | Brauchst du es? |
|---|---|
| **Die Wand-App** auf deinem PC | **Nein.** Impulse lädt die wenigen Dateien herunter, die für Wand-Trainer nötig sind. Falls die App installiert ist, nutzt Impulse ihre Dateien, ohne sie zu verändern. Lass die App geschlossen, solange du einen Wand-Trainer in Impulse nutzt. |
| **Ein Wand-Konto** | **Ja, für Wand-Trainer.** Sie stammen von den Wand-Servern, die ein Konto verlangen. |
| **Wand-Trainer** in Impulse unter **Einstellungen > Quellen** | **Ja, für Wand-Trainer.** Dieser Schalter betrifft nicht die Wand-App, sondern die Quelle der Trainer. Wenn du ihn ausschaltest, verschwinden sie alle aus Impulse. |

Nutzt du nur Cheat-Engine-Tabellen, brauchst du nichts von Wand. Du brauchst nur ein installiertes Cheat Engine.

</details>

<details>
<summary>Was funktioniert offline?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** Lokale Tabellen laufen mit installiertem Cheat Engine. Manche Skripte in einer Tabelle brauchen eventuell Internet.
- **Wand:** Starte den Trainer einmal online. Nur die Mod-Liste zu öffnen lädt ihn noch nicht herunter. Eine neue Version muss eventuell erneut geladen werden.
- **Karten:** Besuche vorher alle Bereiche und Zoomstufen, die du brauchst. [Marker-Fotos und -Videos lädst du separat herunter](Maps.md#download-pin-media).
- **Hilfe:** Mit **F1** liest du das Wiki offline. Für Bilder brauchst du eine Verbindung.

Teste vor einer Reise alles ohne Internet. Das Spiel oder sein Launcher verlangen eventuell trotzdem eine Verbindung.

</details>

<details>
<summary>Macht Impulse mein Spiel langsamer?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

Unter Windows haben wir im Leerlauf rund 50-60 MB RAM gemessen. Karten, Videos und das Overlay können mehr belegen. Fällt die Bildrate, [schalte das Overlay für dieses Spiel aus](Overlay.md#turn-off-the-overlay) und vergleiche dieselbe Szene.

</details>

<details>
<summary>Mein Antivirenprogramm schlägt Alarm. Ist Impulse sicher?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

Trainer greifen auf den Speicher laufender Spiele zu, was Warnungen auslösen kann. Geh aber nicht blind von einem Fehlalarm aus. Prüfe, welche Datei gemeldet wurde, und [überprüfe deinen Download](Troubleshooting.md#verify-your-download), bevor du etwas startest. Lass den Virenschutz eingeschaltet.

</details>

## Spiele und Trainer
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Welche Spiele unterstützt Impulse?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

Such nach einem [Wand-Trainer](Games-and-trainers.md#pick-a-wand-trainer) oder einer Cheat-Engine-Tabelle passend zu Spiel, Store und Version. Wir erstellen keine Trainer und nehmen keine Wünsche für neue an. Du kannst [Overlay und Karten auch ohne Trainer nutzen](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>Kann ich es im Mehrspieler nutzen?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Nutze Impulse nur im Einzelspieler. Selbst ohne Mods kann ein Anti-Cheat-System das Overlay blockieren oder dein Konto sperren.

</details>

<details>
<summary>Was ist eine .CT-Datei? Funktioniert jede Tabelle?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Eine Cheat-Engine-Tabelle ist eine Datei mit Schaltern, Werten und Skripten für ein Spiel. Impulse führt sie über Cheat Engine aus. Manche Einträge verlangen, dass vorher ein anderer aktiviert wird, brauchen vertrauenswürdigen Lua-Code oder werden nicht unterstützt. [Tabelle importieren](Cheat-Engine-tables.md)

</details>

<details>
<summary>Kann ich Wand und eine .CT-Datei zusammen starten?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

Ja. [Starte in Impulse zuerst den Wand-Trainer und verbinde danach die Tabelle](Cheat-Engine-tables.md#use-a-table-alongside-wand). Ändere denselben Wert nicht in beiden gleichzeitig.

</details>

<details>
<summary>Ein Mod funktioniert nicht mehr. Wer kann ihn reparieren?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Teste denselben Trainer in Wand oder dieselbe Tabelle in Cheat Engine ohne Impulse. Klappt es dort auch nicht, melde dich beim Autor. Wenn es nur in Impulse fehlschlägt, [melde den Fehler mit Log](Troubleshooting.md#report-a-bug).

</details>

## Karten und Handys
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>Hat mein Spiel eine interaktive Karte?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

Schau auf der Spielseite nach einer Kartenvorschau. Karten kommen von verschiedenen Anbietern, darunter Wand und [Plugins](Plugins.md). Ein Trainer heißt noch nicht, dass es auch eine Karte, Live-Position oder Teleport gibt. Gibt es keine Karte, kannst du [eine eigene erstellen](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>Kann ich meinen Kartenfortschritt aus Wand übernehmen?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

Ja. Öffne die Karte und wähle **⋯ > Von Wand importieren**. Das ist ein [einmaliger Import in eine Richtung](Map-progress.md), keine automatische Synchronisierung.

</details>

<details>
<summary>Könnt ihr eine veraltete Karte oder einen Marker korrigieren?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

Das Original pflegt der jeweilige Anbieter. Du kannst [deine eigene Kopie eines Markers verschieben](Maps.md#fix-a-misplaced-pin) oder Korrekturen anderer Spieler importieren. Stimmt ein Marker an der Quelle, aber nicht in Impulse, [melde es uns bitte](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>Kann ich Karten auf Android oder iPhone nutzen?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

Ja. Öffne das [Remote-Panel](Remote-panel.md) im mobilen Browser oder in der Android-App und tippe auf **Karte**. Spiel und Trainer laufen weiter auf deinem PC.

</details>

<details>
<summary>Was sind Plugins? Wo bekomme ich sie?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

Plugins fügen zusätzliche Inhaltsquellen hinzu. [Impulse Maps Extended](Plugins.md) bringt zum Beispiel Karten von MapGenie. Die Plugin-Unterstützung befindet sich im Alpha-Stadium.

</details>

## Einstellungen und Support
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>Wie finde ich eine Einstellung oder spiele die Einführung noch einmal ab?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

Drücke im Hauptfenster **Ctrl+K**, um Spiele, Einstellungen, Aktionen und Wiki-Fragen zu finden. Mit **F1** durchsuchst du den Volltext oder startest die geführte Tour erneut. [Beispiel ansehen](Search-and-help.md)

</details>

<details>
<summary>Wo speichert Impulse meine Daten?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

Unter Windows in `%LOCALAPPDATA%\Impulse`, unter Linux in `~/.local/share/impulse/Local/Impulse`. Zum Öffnen gehst du zu **Einstellungen > Speicher > Datenordner** und klickst auf **Öffnen**.

Dort liegen Einstellungen, Hotkeys, Tabellen, Kartenfortschritt und Logs. Wenn du `Impulse.exe` löschst, bleiben sie erhalten. Für ein Backup schließt du Impulse und kopierst den Ordner. Auf einem anderen PC musst du dich erneut anmelden.

Um auch die lokalen Daten zu entfernen, nutze unter Windows **Einstellungen > Speicher > Impulse deinstallieren**.

</details>

<details>
<summary>Wie schalte ich das Overlay aus?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

Stelle **Einstellungen > Overlay > Modus** auf **Aus**. Für [nur ein einzelnes Spiel](Overlay.md#turn-off-the-overlay) wählst du auf dessen Seite **⋯ > Overlay-Modus**.

</details>

<details>
<summary>Kann ich das Design ändern?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

Ja. Unter [Einstellungen > Design](Appearance.md) wählst du eine Vorlage oder speicherst deine eigene.

</details>

<details>
<summary>Könnt ihr meine Sprache hinzufügen?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

Aktuell fügen wir keine neuen Sprachen hinzu. Du kannst [die Oberfläche lokal übersetzen](Localization.md) und Englisch als Ausgangspunkt nehmen.

</details>

<details>
<summary>Wie kann ich das Projekt unterstützen?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[Gib dem Repository einen Stern oder spende](https://github.com/tweak-for-me/impulse#support), hilf anderen auf [Discord](https://discord.gg/kVZX6EBWwx) oder schicke einen reproduzierbaren [Fehlerbericht](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml).

</details>
