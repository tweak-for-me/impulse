## Vedi il tuo primo pin
<!-- en: see-your-first-pin 49e06376 outdated -->

1. Avvia il gioco da Impulse con un trainer che mostra la tua posizione. Carica il salvataggio. [Nessun trainer o nessuna mappa?](Pins-in-the-game.md#which-way-fits-my-game)
2. Premi **Ctrl+Shift+O** per aprire l'overlay. Apri **Mappa**, clicca su **Pin nel mondo** accanto alle schede della mappa e scegli **Attiva**.
3. Torna al gioco e ruota la telecamera per qualche secondo.
4. Riapri la mappa e scegli **⋯ > Pin qui**. Torna al gioco, fai qualche passo e voltati a guardare.

![Pin della mappa su una valle in Death Stranding 2](images/world-pins.webp)

Nello stesso pannello puoi vedere l'anteprima di aspetto, distanza e numero di pin, oppure cliccare su **Vedi nel gioco** per provare le modifiche dal vivo.

## Come funziona
<!-- en: how-it-works 2e137f46 outdated -->

**Cosa tiene fermo un pin?** Impulse abbina un punto sulla mappa a un luogo del gioco, ad esempio l'ingresso di un ponte. Deve anche sapere dove si trova la telecamera del gioco e in che direzione guarda. Mentre ti giri, Impulse disegna il pin nel punto dello schermo in cui compare l'ingresso del ponte.

**Perché ruotare la telecamera?** Un gioco può tenere più copie della stessa visuale. Ruotare per qualche secondo aiuta Impulse a trovare quella che si aggiorna per prima. Puoi restare fermo, ma un'immagine ferma non dà indizi e un menu potrebbe usare una telecamera diversa. Impulse ricorda come trovarla finché qualcosa non cambia, ad esempio dopo un aggiornamento del gioco.

**Perché avviare con un trainer?** Una mappa del catalogo e la telecamera del gioco possono usare unità diverse o non concordare sul nord. Impulse confronta la posizione fornita dal trainer con quella della telecamera per abbinarle. Poi salva l'abbinamento così da seguirti anche senza trainer la volta successiva. In terza persona, ruotare la telecamera intorno al personaggio aiuta Impulse a capire dove ti trovi davanti a essa.

**Perché segnare due punti?** Su una mappa senza tracciamento, il primo punto dice a Impulse a quale punto della mappa corrisponde una posizione nel gioco. Il secondo indica l'orientamento della mappa e a quanto corrisponde un passo. Scegli due punti di riferimento lontani tra loro, come le due estremità di un lungo ponte. Così un piccolo errore su un lato pesa meno.

![L'indicatore del giocatore accanto ai controlli della mappa](images/world-place.webp)

**Perché alcuni pin non hanno altezza?** Un punto sulla mappa può indicare un ponte oppure la strada sotto di esso. Se la mappa non fornisce l'altezza, Impulse esclude il pin a meno che tu non attivi **Pin senza altezza** e la tua altezza sia nota. In quel caso il pin sale e scende con te, anche se il ponte è molto più in alto.

**Perché usare In gioco?** Solo l'[overlay In gioco](Overlay.md#which-mode-should-i-use) disegna pin 3D direttamente nell'immagine del gioco. Può anche leggere la profondità del gioco, cioè la distanza di una superficie. È così che Impulse sa quando attenuare un pin dietro un muro e dove piazzare un pin sulla roccia che stai guardando.

**Modifica il gioco?** Mostrare i pin li aggiunge solo all'immagine. Non cambia il mondo di gioco né il tuo salvataggio. Usa Impulse solo in single-player, anche senza trainer.

## Quale metodo è adatto al mio gioco?
<!-- en: which-way-fits-my-game 3c23116b -->

| Cosa hai | Cosa fare |
| --- | --- |
| Una mappa del catalogo con tracciamento via trainer | La prima volta scegli **Gioca con trainer**. Gioca finché vedi i pin nel gioco. |
| La stessa mappa la volta successiva | Per giocare senza trainer, scegli **⋯ > Avvia senza mod** nella pagina del gioco. |
| Una mappa senza tracciamento | Scegli **Mostrami su questa mappa** e segna dove ti trovi in corrispondenza di due punti di riferimento lontani. |
| Nessuna mappa | Scegli **Aggiungi una tua mappa** nella pagina del gioco per partire da una griglia vuota. |
| Nessun trainer | Clicca su **Gioca** nella pagina del gioco. Usa una tua mappa o una che puoi calibrare con due punti di riferimento. |

## Usa un pin senza aprire la mappa
<!-- en: use-a-pin-without-opening-the-map 584e8eb0 -->

Punta un pin per usarlo. I tasti compaiono sul pin e sono elencati in **Impostazioni > Hotkey**, insieme a **Pin dove guardi**.

![Menu radiale delle azioni sopra un pin nel gioco](images/world-wheel.webp)

## Quando qualcosa non va
<!-- en: when-something-is-off 5615acac -->

<details>
<summary>Perché non compare nessun pin dopo averli attivati?</summary>
<!-- en: why-are-there-no-pins-after-i-turn-them-on 44fec69a outdated -->

Impulse potrebbe aver trovato la telecamera del menu invece della tua. Anche un aggiornamento del gioco può cambiare il modo in cui la trova. Carica il salvataggio, chiudi i menu del gioco e clicca su **Cerca di nuovo** in **Pin nel mondo**. Guardati intorno nel gioco.

</details>

<details>
<summary>Perché i pin si allontanano dalla loro posizione mentre cammino?</summary>
<!-- en: why-do-pins-get-farther-from-their-places-as-i-walk ebfb3992 outdated -->

Se uno dei due punti di riferimento era impreciso, la mappa può sembrare corretta vicino all'altro ma leggermente ruotata o deformata. Apri **⋯ > Correggi la mia posizione** sulla mappa e ricontrolla entrambi i punti rispetto ai riferimenti.

Se invece la mappa è stata impostata con un trainer, avvialo e scegli **Cerca di nuovo** in **Pin nel mondo**. Questo permette a Impulse di ricontrollare l'abbinamento tra mappa e telecamera.

</details>

<details>
<summary>Perché il pin è finito sott'acqua o dietro un vetro?</summary>
<!-- en: why-did-my-pin-land-under-water-or-behind-glass 8e34ec8d -->

Il gioco può mostrare acqua o vetro ma fornire la profondità della superficie dietro di essi. Punta qualcosa di solido, come una roccia sulla riva.

</details>
