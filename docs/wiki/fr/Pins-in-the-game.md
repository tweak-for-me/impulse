## Voir votre premier repère
<!-- en: see-your-first-pin 49e06376 outdated -->

1. Lancez le jeu depuis Impulse avec un trainer qui indique votre position. Chargez votre sauvegarde. [Pas de trainer ni de carte ?](Pins-in-the-game.md#which-way-fits-my-game)
2. Appuyez sur **Ctrl+Shift+O** pour ouvrir l'overlay. Ouvrez **Carte**, cliquez sur **Repères dans le monde** à côté des onglets de carte et choisissez **Activer**.
3. Revenez en jeu et tournez la caméra pendant quelques secondes.
4. Rouvrez la carte et choisissez **⋯ > Repère ici**. Revenez en jeu, faites quelques pas et retournez-vous.

![Repères de carte au-dessus d'une vallée dans Death Stranding 2](images/world-pins.webp)

Dans le même panneau, prévisualisez l'aspect, la distance et le nombre de repères, ou cliquez sur **Voir en jeu** pour tester vos réglages en direct.

## Comment ça fonctionne
<!-- en: how-it-works 2e137f46 outdated -->

**Qu'est-ce qui maintient un repère en place ?** Impulse associe un point de la carte à un endroit du jeu, comme l'entrée d'un pont. Il doit aussi savoir où se trouve la caméra et vers où elle regarde. Quand vous tournez, Impulse dessine le repère là où l'entrée du pont apparaît maintenant à l'écran.

**Pourquoi tourner la caméra ?** Un jeu peut garder plusieurs copies de la même vue. Tourner pendant quelques secondes aide Impulse à repérer celle qui se met à jour en premier. Rester immobile ne donne aucun indice, et un menu peut utiliser une autre caméra. Impulse retient comment la retrouver tant que rien ne change, par exemple après une mise à jour du jeu.

**Pourquoi commencer avec un trainer ?** Une carte du catalogue et la caméra du jeu peuvent utiliser des unités différentes ou ne pas indiquer le nord dans le même sens. Impulse compare la position renvoyée par le trainer avec celle de la caméra pour les aligner. Il enregistre cet alignement pour pouvoir vous suivre sans le trainer la prochaine fois. À la troisième personne, faire tourner la caméra autour de votre personnage aide Impulse à déterminer où vous vous tenez devant elle.

**Pourquoi marquer deux endroits ?** Sur une carte sans suivi, le premier endroit indique à Impulse à quel point de la carte correspond un lieu du jeu. Le second lui donne l'orientation de la carte et son échelle. Choisissez deux repères visuels éloignés, comme les deux extrémités d'un long pont : une petite erreur à un bout comptera moins.

![Le marqueur du joueur à côté des commandes de la carte](images/world-place.webp)

**Pourquoi certains repères n'ont-ils pas de hauteur ?** Un point sur une carte peut désigner le pont ou la route qui passe dessous. Si la carte ne donne aucune hauteur, Impulse laisse ce repère de côté, sauf si vous activez **Repères sans hauteur** et qu'il connaît votre altitude. Le repère monte et descend alors avec vous, même si le pont est bien plus haut.

**Pourquoi utiliser Intégré ?** Seul l'[overlay Intégré](Overlay.md#which-mode-should-i-use) dessine des repères 3D directement dans l'image du jeu. Il peut aussi lire la profondeur de la scène, ce qui lui indique la distance des surfaces. C'est ainsi qu'Impulse sait quand atténuer un repère derrière un mur et où poser un repère sur le rocher que vous regardez.

**Est-ce que ça modifie le jeu ?** Les repères s'ajoutent uniquement à l'image affichée. Ils ne modifient ni le monde du jeu ni votre sauvegarde. Utilisez Impulse uniquement en solo, même sans trainer.

## Quelle méthode convient à mon jeu ?
<!-- en: which-way-fits-my-game 3c23116b -->

| Ce que vous avez | Que faire |
| --- | --- |
| Une carte du catalogue avec suivi par trainer | Choisissez **Jouer + trainer** la première fois. Jouez jusqu'à voir les repères en jeu. |
| La même carte la fois suivante | Pour jouer sans trainer, choisissez **⋯ > Lancer sans mods** sur la page du jeu. |
| Une carte sans suivi | Choisissez **M'afficher sur cette carte** et indiquez votre position à deux repères visuels éloignés. |
| Pas de carte | Choisissez **Ajouter ma propre carte** sur la page du jeu pour partir d'une grille vide. |
| Pas de trainer | Cliquez sur **Jouer** sur la page du jeu. Utilisez votre propre carte ou une carte que vous pouvez caler avec deux repères visuels. |

## Utiliser un repère sans ouvrir la carte
<!-- en: use-a-pin-without-opening-the-map 584e8eb0 -->

Visez un repère pour interagir avec lui. Les touches s'affichent sur le repère et sont listées dans **Paramètres > Raccourcis**, avec **Repère où vous regardez**.

![La roue d'actions au-dessus d'un repère en jeu](images/world-wheel.webp)

## En cas de problème
<!-- en: when-something-is-off 5615acac -->

<details>
<summary>Pourquoi aucun repère n'apparaît après activation ?</summary>
<!-- en: why-are-there-no-pins-after-i-turn-them-on 44fec69a outdated -->

Impulse a peut-être trouvé la caméra des menus au lieu de la vôtre. Une mise à jour du jeu peut aussi changer la façon de la détecter. Chargez votre sauvegarde, fermez les menus du jeu et cliquez sur **Rechercher à nouveau** dans **Repères dans le monde**. Regardez autour de vous en jeu.

</details>

<details>
<summary>Pourquoi les repères se décalent-ils en marchant ?</summary>
<!-- en: why-do-pins-get-farther-from-their-places-as-i-walk ebfb3992 outdated -->

Si un des deux points de calage était imprécis, la carte peut sembler juste près de l'autre mais être légèrement tournée ou étirée. Ouvrez **⋯ > Corriger ma position** sur la carte et vérifiez les deux points par rapport aux repères visuels.

Si la carte a été configurée avec un trainer, lancez-le et choisissez **Rechercher à nouveau** dans **Repères dans le monde**. Impulse pourra revérifier l'alignement entre la carte et la caméra.

</details>

<details>
<summary>Pourquoi mon repère s'est-il posé sous l'eau ou derrière une vitre ?</summary>
<!-- en: why-did-my-pin-land-under-water-or-behind-glass 8e34ec8d -->

Le jeu peut afficher de l'eau ou du verre tout en renvoyant la profondeur de la surface derrière. Visez un élément solide, comme un rocher sur la rive.

</details>
