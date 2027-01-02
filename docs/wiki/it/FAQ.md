## Informazioni su Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Come funziona Impulse? È una patch per Wand?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

No. Impulse è un'app separata. Non modifica né applica patch a Wand e funziona anche senza l'app Wand.

Impulse non crea trainer. Avvia trainer fatti da altri e ti offre elenco delle mod, hotkey, overlay e mappe. I trainer arrivano da due fonti indipendenti:

- **I trainer Wand** arrivano dal catalogo online di Wand. Impulse accede al tuo account Wand, scarica il trainer per il tuo gioco e lo avvia.
- **Le tabelle CE** sono file `.CT` che trovi e importi tu. Impulse le esegue tramite il Cheat Engine installato sul tuo PC.

In entrambi i casi, il trainer si carica nel gioco avviato e modifica valori come salute o resistenza nella sua memoria. Se disattivi una fonte, spariscono solo i suoi trainer. L'altra continua a funzionare.

</details>

<details>
<summary>È legale? Applicate patch o crack?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

Nessuna patch e nessun crack. Impulse non modifica alcun file e fa per il tuo account quello che fa il client ufficiale. È un progetto indipendente e non è affiliato a nessun editore. Non è una consulenza legale.

</details>

<details>
<summary>Posso usare Impulse su Linux?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

Sì, in via sperimentale, tramite Steam e Proton. La [guida per Linux](Linux.md) spiega come avviare con Steam e collegarsi a un gioco già in esecuzione.

</details>

<details>
<summary>C'è un timer o una versione a pagamento?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

No. Impulse non ha limiti di tempo né funzioni a pagamento. I giochi e i fornitori di trainer possono avere i propri requisiti.

</details>

<details>
<summary>Mi servono l'app o un account Wand?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

L'app Wand non ti serve. Ti serve un account Wand, ma solo per i trainer Wand.

Qui “Wand” può indicare tre cose diverse:

| | Ti serve? |
|---|---|
| **L'app Wand** sul PC | **No.** Impulse scarica i pochi file necessari per avviare i trainer Wand. Se l'app è installata, Impulse usa i suoi file senza modificarli. Tieni chiusa l'app mentre usi un trainer Wand in Impulse. |
| **Un account Wand** | **Sì, per i trainer Wand.** Arrivano dai server di Wand, che richiedono un account. |
| **Trainer Wand** in Impulse, in **Impostazioni > Fonti** | **Sì, per i trainer Wand.** Questo interruttore non riguarda l'app Wand, ma la fonte dei trainer. Se lo disattivi, spariscono tutti da Impulse. |

Se usi solo tabelle Cheat Engine, non ti serve nulla da Wand. Devi solo avere Cheat Engine installato.

</details>

<details>
<summary>Cosa funziona offline?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** le tabelle locali funzionano se Cheat Engine è installato. Gli script interni della tabella potrebbero richiedere internet.
- **Wand:** avvia il trainer una volta online. Aprire soltanto l'elenco delle mod non scarica il trainer. Una nuova versione potrebbe richiedere un altro download.
- **Mappe:** visita prima le aree e i livelli di zoom che ti servono. [Scarica foto e video dei pin](Maps.md#download-pin-media) separatamente.
- **Aiuto:** premi **F1** per leggere la wiki offline. Le immagini richiedono una connessione.

Fai una prova senza connessione prima di partire. Il gioco o il launcher potrebbero comunque richiedere internet.

</details>

<details>
<summary>Rallenterà il mio gioco?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

Abbiamo misurato circa 50-60 MB di RAM a riposo su Windows. Mappe, video e overlay possono usarne di più. Se gli FPS calano, [disattiva l'overlay per quel gioco](Overlay.md#turn-off-the-overlay) e confronta la stessa scena.

</details>

<details>
<summary>L'antivirus ha segnalato Impulse. È sicuro?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

I trainer modificano la memoria di un gioco in esecuzione e questo può far scattare un avviso. Non dare per scontato che sia un falso positivo. Controlla quale file è stato segnalato e [verifica il download](Troubleshooting.md#verify-your-download) prima di avviare qualsiasi cosa. Tieni attivo l'antivirus.

</details>

## Giochi e trainer
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Quali giochi supporta Impulse?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

Cerca un [trainer Wand](Games-and-trainers.md#pick-a-wand-trainer) o una tabella Cheat Engine adatta al tuo gioco, negozio e versione. Non creiamo trainer e non accettiamo richieste per aggiungerne di nuovi. Puoi comunque [usare overlay e mappe senza trainer](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>Posso usarlo in multiplayer?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Usa Impulse solo in single-player. Anche senza mod, un sistema anti-cheat può bloccare l'overlay o bannare il tuo account.

</details>

<details>
<summary>Cos'è un file .CT? Funzionano tutte le tabelle?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Una tabella Cheat Engine è un file con controlli, valori e script per un gioco. Impulse usa Cheat Engine per eseguirla. Alcune voci richiedono che un'altra voce sia attiva prima, richiedono codice Lua fidato o non sono supportate. [Importa una tabella](Cheat-Engine-tables.md)

</details>

<details>
<summary>Posso avviare Wand e un file .CT insieme?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

Sì. In Impulse, [avvia prima il trainer Wand, poi collega la tabella](Cheat-Engine-tables.md#use-a-table-alongside-wand). Evita di modificare lo stesso valore in entrambi.

</details>

<details>
<summary>Una mod ha smesso di funzionare. Chi può sistemarla?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Prova lo stesso trainer in Wand o la stessa tabella in Cheat Engine senza Impulse. Se non funziona nemmeno lì, contatta l'autore. Se fallisce solo in Impulse, [segnalalo allegando il log](Troubleshooting.md#report-a-bug).

</details>

## Mappe e telefoni
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>Il mio gioco ha una mappa interattiva?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

Controlla se c'è un'anteprima della mappa nella pagina del gioco. Le mappe arrivano dai fornitori, inclusi Wand e i [plugin](Plugins.md). Un trainer non garantisce la presenza di mappa, posizione in tempo reale o teletrasporto. Se non c'è una mappa, puoi [creare la tua](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>Posso mantenere i progressi della mappa da Wand?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

Sì. Apri la mappa e scegli **⋯ > Importa da Wand**. È un'[importazione a senso unico](Map-progress.md), non una sincronizzazione automatica.

</details>

<details>
<summary>Potete correggere una mappa o un pin non aggiornati?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

Il fornitore gestisce l'originale. Puoi [spostare una tua copia del pin](Maps.md#fix-a-misplaced-pin) o importare le correzioni di un altro giocatore. Se un indicatore è corretto alla fonte ma sbagliato in Impulse, [segnalalo](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>Posso usare le mappe su Android o iPhone?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

Sì. Apri il [pannello remoto](Remote-panel.md) dal browser del telefono o dall'app per Android e tocca **Mappa**. Il gioco e qualsiasi trainer che usi restano comunque sul PC.

</details>

<details>
<summary>Cosa sono i plugin? Dove li trovo?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

I plugin aggiungono fonti di contenuti. [Impulse Maps Extended](Plugins.md) aggiunge le mappe di MapGenie. Il supporto ai plugin è in alpha.

</details>

## Impostazioni e supporto
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>Come trovo un'impostazione o rivedo il tutorial?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

Premi **Ctrl+K** nella finestra principale per trovare giochi, impostazioni, azioni e domande della wiki. Premi **F1** per cercare nel testo completo o rivedere il tour guidato. [Vedi un esempio](Search-and-help.md)

</details>

<details>
<summary>Dove salva i dati Impulse?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

In `%LOCALAPPDATA%\Impulse` su Windows e `~/.local/share/impulse/Local/Impulse` su Linux. Per aprire la cartella, vai in **Impostazioni > Risorse > Cartella dati** e clicca su **Apri**.

Contiene impostazioni, hotkey, tabelle, progressi della mappa e log. Eliminare `Impulse.exe` non li cancella. Per fare un backup, chiudi Impulse e copia la cartella. Su un altro PC dovrai accedere di nuovo.

Per rimuovere anche i dati locali, usa **Impostazioni > Risorse > Disinstalla Impulse** su Windows.

</details>

<details>
<summary>Come disattivo l'overlay?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

Imposta **Impostazioni > Overlay > Modalità** su **Off**. Per cambiarlo per [un solo gioco](Overlay.md#turn-off-the-overlay), usa **⋯ > Modalità overlay** nella sua pagina.

</details>

<details>
<summary>Posso cambiare il tema?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

Sì. Vai in [Impostazioni > Aspetto](Appearance.md) per scegliere un tema predefinito o salvare il tuo.

</details>

<details>
<summary>Potete aggiungere la mia lingua?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

Al momento non aggiungiamo nuove lingue. Puoi [tradurre l'interfaccia in locale](Localization.md) partendo dall'inglese.

</details>

<details>
<summary>Come posso supportare il progetto?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[Metti una stella al repository o fai una donazione](https://github.com/tweak-for-me/impulse#support), aiuta qualcuno su [Discord](https://discord.gg/kVZX6EBWwx) o invia una [segnalazione di bug](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml) riproducibile.

</details>
