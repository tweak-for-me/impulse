## À propos d'Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Comment fonctionne Impulse ? Est-ce un patch pour Wand ?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

Non. Impulse est une application distincte. Il ne patche ni ne modifie Wand, et fonctionne sans l'application Wand.

Impulse ne crée pas de trainers. Il exécute ceux réalisés par d'autres et vous fournit la liste des mods, les raccourcis, l'overlay et les cartes. Les trainers viennent de deux sources indépendantes :

- **Les trainers Wand** proviennent du catalogue en ligne de Wand. Impulse se connecte à votre compte Wand, télécharge le trainer pour votre jeu et le lance.
- **Les tables CE** sont des fichiers `.CT` que vous trouvez et importez vous-même. Impulse les exécute via le Cheat Engine installé sur votre PC.

Dans les deux cas, le trainer se charge dans le jeu en cours et modifie par exemple la santé ou l'endurance en mémoire. Si vous désactivez une source, seuls ses trainers disparaissent. L'autre continue de fonctionner.

</details>

<details>
<summary>Est-ce légal ? Patchez-vous ou crackez-vous quoi que ce soit ?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

Ni patch ni crack. Impulse ne modifie aucun fichier et fait pour votre compte ce que fait le client officiel. Le projet est indépendant et n'est affilié à aucun éditeur. Ceci n'est pas un avis juridique.

</details>

<details>
<summary>Puis-je lancer Impulse sous Linux ?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

Oui, de manière expérimentale, via Steam et Proton. Le [guide Linux](Linux.md) explique comment démarrer avec Steam et attacher un jeu déjà lancé.

</details>

<details>
<summary>Y a-t-il une limite de temps ou une offre payante ?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

Non. Impulse n'a ni limite de temps ni fonctionnalités payantes. Les jeux et les fournisseurs de trainers ont leurs propres conditions.

</details>

<details>
<summary>Ai-je besoin de Wand ou d'un compte Wand ?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

Vous n'avez pas besoin de l'application Wand. Un compte Wand est requis, mais uniquement pour les trainers Wand.

Ici, « Wand » peut désigner trois choses différentes :

| | En avez-vous besoin ? |
|---|---|
| **L'application Wand** sur votre PC | **Non.** Impulse télécharge les quelques fichiers nécessaires pour lancer les trainers Wand. Si l'application est installée, Impulse utilise ses fichiers sans les modifier. Gardez-la fermée quand vous utilisez un trainer Wand dans Impulse. |
| **Un compte Wand** | **Oui, pour les trainers Wand.** Ils proviennent des serveurs de Wand, qui demandent un compte. |
| **Les trainers Wand** dans Impulse, sous **Paramètres > Sources** | **Oui, pour les trainers Wand.** Ce réglage ne correspond pas à l'application Wand, mais à la source des trainers. Désactivez-le et ils disparaissent tous d'Impulse. |

Si vous n'utilisez que des tables Cheat Engine, vous n'avez besoin de rien de chez Wand. Il vous faut juste Cheat Engine installé.

</details>

<details>
<summary>Qu'est-ce qui fonctionne hors ligne ?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine :** les tables locales fonctionnent si Cheat Engine est installé. Les scripts d'une table peuvent avoir besoin d'internet.
- **Wand :** lancez le trainer une fois en ligne. Ouvrir la liste des mods ne suffit pas à le télécharger. Une nouvelle version peut demander un nouveau téléchargement.
- **Cartes :** ouvrez d'abord les zones et niveaux de zoom dont vous aurez besoin. [Téléchargez les photos et vidéos des repères](Maps.md#download-pin-media) séparément.
- **Aide :** appuyez sur **F1** pour lire le wiki hors ligne. Les images nécessitent une connexion.

Testez sans connexion avant de partir. Le jeu ou son lanceur peuvent encore demander internet.

</details>

<details>
<summary>Est-ce que cela ralentit mon jeu ?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

Nous avons mesuré environ 50-60 Mo de RAM au repos sous Windows. Les cartes, la vidéo et l'overlay peuvent en consommer davantage. Si vos FPS chutent, [désactivez l'overlay pour ce jeu](Overlay.md#turn-off-the-overlay) et comparez la même scène.

</details>

<details>
<summary>Mon antivirus a signalé Impulse. Est-ce sûr ?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

Les trainers modifient la mémoire d'un jeu en cours, ce qui peut déclencher une alerte. Ne partez pas du principe que c'est un faux positif. Regardez quel fichier est signalé et [vérifiez votre téléchargement](Troubleshooting.md#verify-your-download) avant de lancer quoi que ce soit. Gardez votre antivirus actif.

</details>

## Jeux et trainers
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Quels jeux Impulse prend-il en charge ?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

Cherchez un [trainer Wand](Games-and-trainers.md#pick-a-wand-trainer) ou une table Cheat Engine correspondant à votre jeu, boutique et version. Nous ne créons pas de trainers et n'acceptons pas de demandes pour de nouveaux jeux. Vous pouvez [utiliser l'overlay et les cartes sans trainer](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>Puis-je l'utiliser en multijoueur ?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Utilisez Impulse uniquement en solo. Même sans mods, un anti-triche peut bloquer l'overlay ou bannir votre compte.

</details>

<details>
<summary>Qu'est-ce qu'un fichier .CT ? Toutes les tables fonctionnent-elles ?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Une table Cheat Engine est un fichier de réglages, valeurs et scripts pour un jeu. Impulse passe par Cheat Engine pour l'exécuter. Certaines entrées demandent qu'une autre soit activée d'abord, exigent du code Lua approuvé ou ne sont pas prises en charge. [Importer une table](Cheat-Engine-tables.md)

</details>

<details>
<summary>Puis-je lancer Wand et un .CT ensemble ?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

Oui. Dans Impulse, [lancez d'abord le trainer Wand, puis attachez la table](Cheat-Engine-tables.md#use-a-table-alongside-wand). Évitez de modifier la même valeur dans les deux.

</details>

<details>
<summary>Un mod ne marche plus. Qui peut le réparer ?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Essayez le même trainer dans Wand ou la même table dans Cheat Engine sans Impulse. Si le problème est identique, contactez son auteur. S'il n'apparaît que dans Impulse, [signalez-le avec le log](Troubleshooting.md#report-a-bug).

</details>

## Cartes et téléphones
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>Mon jeu a-t-il une carte interactive ?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

Regardez si un aperçu de carte apparaît sur la page du jeu. Les cartes viennent de fournisseurs, dont Wand et des [plugins](Plugins.md). Un trainer ne garantit pas la présence d'une carte, de la position en direct ou de la téléportation. S'il n'y a pas de carte, vous pouvez [créer la vôtre](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>Puis-je garder ma progression de carte depuis Wand ?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

Oui. Ouvrez la carte et choisissez **⋯ > Importer depuis Wand**. C'est un [import dans un seul sens](Map-progress.md), pas une synchronisation automatique.

</details>

<details>
<summary>Pouvez-vous corriger une carte ou un repère obsolète ?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

Le fournisseur gère l'original. Vous pouvez [déplacer votre propre copie d'un repère](Maps.md#fix-a-misplaced-pin) ou importer les corrections d'un autre joueur. Si un repère est correct à la source mais faux dans Impulse, merci de le [signaler](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>Puis-je utiliser les cartes sur Android ou iPhone ?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

Oui. Ouvrez la [télécommande](Remote-panel.md) dans un navigateur mobile ou l'application Android et touchez **Carte**. Le jeu et le trainer tournent toujours sur votre PC.

</details>

<details>
<summary>Que sont les plugins ? Où les trouver ?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

Les plugins ajoutent des sources de contenu. [Impulse Maps Extended](Plugins.md) ajoute les cartes de MapGenie. Le support des plugins est en alpha.

</details>

## Paramètres et support
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>Comment trouver un paramètre ou relancer le tutoriel ?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

Dans la fenêtre principale, appuyez sur **Ctrl+K** pour trouver des jeux, paramètres, actions et questions du wiki. Appuyez sur **F1** pour chercher dans tout le texte ou relancer la visite guidée. [Voir un exemple](Search-and-help.md)

</details>

<details>
<summary>Où Impulse stocke-t-il mes données ?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

Dans `%LOCALAPPDATA%\Impulse` sous Windows et `~/.local/share/impulse/Local/Impulse` sous Linux. Pour ouvrir le dossier, allez dans **Paramètres > Ressources > Dossier des données** et cliquez sur **Ouvrir**.

Il contient vos paramètres, raccourcis, tables, progression de carte et logs. Supprimer `Impulse.exe` ne les efface pas. Pour sauvegarder, fermez Impulse et copiez ce dossier. Sur un autre PC, il faudra vous reconnecter.

Pour supprimer aussi les données locales, utilisez **Paramètres > Ressources > Désinstaller Impulse** sous Windows.

</details>

<details>
<summary>Comment désactiver l'overlay ?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

Réglez **Paramètres > Overlay > Mode** sur **Off**. Pour le changer [pour un seul jeu](Overlay.md#turn-off-the-overlay), utilisez **⋯ > Mode d'overlay** sur sa page.

</details>

<details>
<summary>Puis-je changer le thème ?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

Oui. Allez dans [Paramètres > Apparence](Appearance.md) pour choisir un préréglage ou enregistrer le vôtre.

</details>

<details>
<summary>Pouvez-vous ajouter ma langue ?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

Nous n'ajoutons pas de nouvelles langues pour le moment. Vous pouvez [traduire l'interface en local](Localization.md) en partant de l'anglais.

</details>

<details>
<summary>Comment soutenir le projet ?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[Mettez une étoile au dépôt ou faites un don](https://github.com/tweak-for-me/impulse#support), aidez quelqu'un sur [Discord](https://discord.gg/kVZX6EBWwx) ou envoyez un [rapport de bug](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml) reproductible.

</details>
