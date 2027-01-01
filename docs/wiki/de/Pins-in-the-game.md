## Deinen ersten Marker sehen
<!-- en: see-your-first-pin 49e06376 outdated -->

1. Starte das Spiel über Impulse mit einem Trainer, der deine Position anzeigt. Lade deinen Spielstand. [Kein Trainer oder keine Karte?](Pins-in-the-game.md#which-way-fits-my-game)
2. Drücke **Ctrl+Shift+O**, um das Overlay zu öffnen. Öffne **Karte**, klicke neben den Karten-Tabs auf **Marker in der Welt** und wähle **Einschalten**.
3. Geh zurück ins Spiel und dreh die Kamera ein paar Sekunden lang.
4. Öffne die Karte erneut und wähle **⋯ > Marker hier setzen**. Geh zurück ins Spiel, lauf ein paar Schritte und dreh dich um.

![Kartenmarker über einem Tal in Death Stranding 2](images/world-pins.webp)

Im selben Bereich kannst du Aussehen, Reichweite und Anzahl der Marker in der Vorschau testen oder auf **Im Spiel ansehen** klicken, um Änderungen live auszuprobieren.

## So funktioniert es
<!-- en: how-it-works 2e137f46 outdated -->

**Was hält einen Marker an seinem Platz?** Impulse ordnet einen Punkt auf der Karte einer Stelle im Spiel zu, etwa dem Eingang einer Brücke. Außerdem muss die App wissen, wo die Spielkamera steht und wohin sie schaut. Wenn du dich drehst, zeichnet Impulse den Marker genau dort, wo der Brückeneingang gerade auf deinem Bildschirm liegt.

**Warum die Kamera drehen?** Ein Spiel kann mehrere Kopien derselben Ansicht im Speicher halten. Wenn du dich ein paar Sekunden umschaust, findet Impulse diejenige, die zuerst aktualisiert wird. Stehen bleiben liefert keinen Anhaltspunkt, und ein Menü nutzt oft eine andere Kamera. Impulse merkt sich die Kamera, bis sich etwas ändert, etwa nach einem Spielupdate.

**Warum mit einem Trainer starten?** Eine Katalogkarte und die Spielkamera nutzen manchmal andere Einheiten oder eine andere Nordrichtung. Impulse vergleicht die Position aus dem Trainer mit der Kameraposition, um beide aneinander anzugleichen. Dieser Abgleich wird gespeichert, sodass dir die Karte beim nächsten Mal auch ohne Trainer folgt. In der Third-Person-Ansicht hilft es, die Kamera um deine Figur zu drehen, damit Impulse ihren Abstand zur Kamera erkennt.

**Warum zwei Orte markieren?** Auf einer Karte ohne Tracking zeigt die erste Stelle, wo ein Punkt aus dem Spiel auf der Karte liegt. Die zweite zeigt, wie die Karte ausgerichtet ist und wie weit ein Schritt darauf reicht. Wähle zwei markante Punkte möglichst weit auseinander, etwa beide Enden einer langen Brücke. Dann fällt eine kleine Abweichung an einem Ende weniger ins Gewicht.

![Der Spielermarker neben den Kartensteuerungen](images/world-place.webp)

**Warum haben manche Marker keine Höhe?** Ein Punkt auf der Karte kann die Brücke meinen oder die Straße darunter. Fehlt die Höhenangabe, blendet Impulse den Marker aus, außer du schaltest **Marker ohne Höhe** ein und deine eigene Höhe ist bekannt. Dann wandert der Marker mit dir nach oben und unten, selbst wenn die Brücke hoch über dir liegt.

**Warum der Modus „Im Spiel“?** Nur das [Overlay im Spiel](Overlay.md#which-mode-should-i-use) zeichnet 3D-Marker direkt ins Bild des Spiels. Außerdem kann es die Tiefeninformation des Spiels auslesen und weiß so, wie weit eine Fläche entfernt ist. Dadurch erkennt Impulse, wann ein Marker hinter einer Wand verblassen muss und wo ein neuer Marker auf dem Felsen sitzt, den du ansiehst.

**Verändert das das Spiel?** Die Marker werden nur übers Bild gelegt. Die Spielwelt und dein Spielstand bleiben unangetastet. Nutze Impulse trotzdem nur im Einzelspieler, auch ohne Trainer.

## Welcher Weg passt zu meinem Spiel?
<!-- en: which-way-fits-my-game 3c23116b -->

| Was du hast | Was zu tun ist |
| --- | --- |
| Eine Katalogkarte mit Trainer-Tracking | Wähle beim ersten Mal **Start mit Trainer**. Spiel weiter, bis du Marker im Spiel siehst. |
| Dieselbe Karte beim nächsten Mal | Willst du ohne Trainer spielen, wähle auf der Spielseite **⋯ > Ohne Mods starten**. |
| Eine Karte ohne Tracking | Wähle **Mich auf dieser Karte zeigen** und markiere deinen Standort an zwei weit entfernten Orientierungspunkten. |
| Keine Karte | Wähle auf der Spielseite **Eigene Karte hinzufügen**, um mit einem leeren Raster zu starten. |
| Kein Trainer | Klicke auf der Spielseite auf **Spielen**. Nutze deine eigene Karte oder eine, auf der du zwei Orientierungspunkte setzen kannst. |

## Marker nutzen, ohne die Karte zu öffnen
<!-- en: use-a-pin-without-opening-the-map 584e8eb0 -->

Ziele auf einen Marker, um damit zu interagieren. Die Tasten erscheinen direkt am Marker und stehen unter **Einstellungen > Hotkeys**, zusammen mit **Marker am Blickpunkt setzen**.

![Das Aktionsrad über einem Marker im Spiel](images/world-wheel.webp)

## Wenn etwas nicht stimmt
<!-- en: when-something-is-off 5615acac -->

<details>
<summary>Warum sehe ich nach dem Einschalten keine Marker?</summary>
<!-- en: why-are-there-no-pins-after-i-turn-them-on 44fec69a outdated -->

Vielleicht hat Impulse die Menükamera statt der Spielkamera erwischt. Auch ein Spielupdate kann die Kameraerkennung stören. Lade deinen Spielstand, schließe alle Spielmenüs und klicke unter **Marker in der Welt** auf **Erneut suchen**. Schau dich dann im Spiel um.

</details>

<details>
<summary>Warum driften Marker beim Laufen immer weiter weg?</summary>
<!-- en: why-do-pins-get-farther-from-their-places-as-i-walk ebfb3992 outdated -->

Wenn ein Orientierungspunkt ungenau war, wirkt die Karte nahe dem anderen Punkt noch stimmig, ist aber leicht gedreht oder gestreckt. Öffne auf der Karte **⋯ > Meine Position korrigieren** und prüfe beide Markierungen an den Orientierungspunkten.

Wurde die Karte stattdessen über einen Trainer eingerichtet, starte ihn und klicke unter **Marker in der Welt** auf **Erneut suchen**. So prüft Impulse den Abgleich zwischen Karte und Kamera neu.

</details>

<details>
<summary>Warum ist mein Marker unter Wasser oder hinter Glas gelandet?</summary>
<!-- en: why-did-my-pin-land-under-water-or-behind-glass 8e34ec8d -->

Manche Spiele zeigen Wasser oder Glas an, liefern in der Tiefe aber die Fläche dahinter. Ziele auf etwas Festes, etwa einen Felsen am Ufer.

</details>
