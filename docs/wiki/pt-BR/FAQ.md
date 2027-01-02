## Sobre o Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Como o Impulse funciona? Ele é um patch para o Wand?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

Não. O Impulse é um app separado. Ele não modifica nem aplica patch no Wand, e funciona sem o app do Wand.

O Impulse não cria trainers. Ele executa trainers feitos por terceiros e entrega a lista de mods, atalhos, overlay e mapas. Os trainers vêm de duas fontes independentes:

- **Trainers do Wand** vêm do catálogo online do Wand. O Impulse entra na sua conta do Wand, baixa o trainer do seu jogo e executa.
- **Tabelas CE** são arquivos `.CT` que você encontra e importa por conta própria. O Impulse roda essas tabelas usando o Cheat Engine instalado no seu PC.

Nos dois casos, o trainer é carregado no jogo aberto e altera valores como vida ou estamina na memória. Se você desativar uma fonte, só os trainers dela somem. A outra continua funcionando.

</details>

<details>
<summary>Isso é legal? Vocês modificam ou crackeiam alguma coisa?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

Sem patch e sem crack. O Impulse não altera arquivos e faz pela sua conta o mesmo que o cliente oficial. É um projeto independente e sem vínculo com nenhuma publisher. Isto não é aconselhamento jurídico.

</details>

<details>
<summary>Dá para rodar o Impulse no Linux?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

Sim, de forma experimental, via Steam e Proton. O [guia de Linux](Linux.md) explica como iniciar pela Steam e como conectar a um jogo já aberto.

</details>

<details>
<summary>Tem limite de tempo ou versão paga?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

Não. O Impulse não tem limite de tempo nem recursos pagos. Jogos e provedores de trainers têm suas próprias regras.

</details>

<details>
<summary>Preciso do app ou de uma conta do Wand?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

Você não precisa do app do Wand. Precisa de uma conta do Wand, mas só para trainers do Wand.

“Wand” pode significar três coisas diferentes aqui:

| | Você precisa? |
|---|---|
| **App do Wand** no PC | **Não.** O Impulse baixa os poucos arquivos que executam os trainers do Wand. Se o app estiver instalado, o Impulse usa os arquivos dele sem alterá-los. Mantenha o app fechado enquanto usar um trainer do Wand no Impulse. |
| **Conta do Wand** | **Sim, para trainers do Wand.** Eles vêm dos servidores do Wand, que exigem uma conta. |
| **Trainers do Wand** no Impulse, em **Configurações > Fontes** | **Sim, para trainers do Wand.** Essa chave não é o app do Wand. É a fonte de onde vêm os trainers. Se desativar, todos somem do Impulse. |

Se você usa só tabelas do Cheat Engine, não precisa de nada do Wand. Só precisa ter o Cheat Engine instalado.

</details>

<details>
<summary>O que funciona offline?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** tabelas locais funcionam com o Cheat Engine instalado. Os scripts da própria tabela podem precisar de internet.
- **Wand:** rode o trainer uma vez online. Só abrir a lista de mods não baixa o trainer. Uma versão nova pode precisar ser baixada de novo.
- **Mapas:** visite as áreas e níveis de zoom que você vai precisar. [Baixe fotos e vídeos dos marcadores](Maps.md#download-pin-media) à parte.
- **Ajuda:** pressione **F1** para ler a wiki offline. As imagens precisam de conexão.

Teste sem internet antes de viajar. O jogo ou o launcher ainda pode precisar de conexão.

</details>

<details>
<summary>Ele vai deixar meu jogo mais lento?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

Medimos cerca de 50-60 MB de RAM parado no Windows. Mapas, vídeo e overlay podem usar mais. Se seu FPS cair, [desative o overlay para esse jogo](Overlay.md#turn-off-the-overlay) e compare na mesma cena.

</details>

<details>
<summary>Meu antivírus acusou o Impulse. É seguro?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

Trainers alteram a memória de um jogo em execução, o que pode gerar um alerta. Não presuma que é falso positivo. Veja qual arquivo foi sinalizado e [verifique seu download](Troubleshooting.md#verify-your-download) antes de abrir qualquer coisa. Mantenha o antivírus ligado.

</details>

## Jogos e trainers
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Quais jogos o Impulse suporta?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

Procure um [trainer do Wand](Games-and-trainers.md#pick-a-wand-trainer) ou uma tabela do Cheat Engine compatível com seu jogo, loja e versão. Não criamos trainers nem aceitamos pedidos de novos. Você pode [usar o overlay e os mapas sem trainer](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>Posso usar no multiplayer?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Use o Impulse só em single-player. Mesmo sem mods, um anti-cheat pode bloquear o overlay ou banir sua conta.

</details>

<details>
<summary>O que é um arquivo .CT? Toda tabela funciona?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Uma tabela do Cheat Engine é um arquivo com controles, valores e scripts para um jogo. O Impulse usa o Cheat Engine para rodá-la. Algumas entradas só funcionam depois de ativar outra, exigem código Lua confiável ou não têm suporte. [Importar uma tabela](Cheat-Engine-tables.md)

</details>

<details>
<summary>Posso rodar Wand e um .CT juntos?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

Sim. No Impulse, [inicie o trainer do Wand primeiro e depois conecte a tabela](Cheat-Engine-tables.md#use-a-table-alongside-wand). Evite alterar o mesmo valor nos dois.

</details>

<details>
<summary>Um mod parou de funcionar. Quem pode consertar?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Teste o mesmo trainer no Wand ou a mesma tabela no Cheat Engine sem o Impulse. Se também falhar lá, fale com o autor. Se falhar só no Impulse, [reporte com o log](Troubleshooting.md#report-a-bug).

</details>

## Mapas e celulares
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>Meu jogo tem mapa interativo?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

Procure uma prévia do mapa na página do jogo. Os mapas vêm de provedores, incluindo o Wand e [plugins](Plugins.md). Ter um trainer não garante mapa, posição em tempo real nem teleporte. Se não houver mapa, você pode [criar o seu](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>Posso trazer meu progresso de mapa do Wand?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

Sim. Abra o mapa e escolha **⋯ > Importar de Wand**. É uma [importação de mão única](Map-progress.md), não sincronização automática.

</details>

<details>
<summary>Vocês corrigem um mapa ou marcador desatualizado?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

Quem mantém o original é o provedor. Você pode [mover sua própria cópia do marcador](Maps.md#fix-a-misplaced-pin) ou importar as correções de outro jogador. Se um marcador estiver certo na fonte e errado no Impulse, por favor [reporte](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>Posso usar mapas no Android ou iPhone?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

Sim. Abra o [painel remoto](Remote-panel.md) no navegador do celular ou no app Android e toque em **Mapa**. O jogo e o trainer que você usar continuam rodando no PC.

</details>

<details>
<summary>O que são plugins? Onde consigo?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

Plugins adicionam fontes de conteúdo. O [Impulse Maps Extended](Plugins.md) adiciona mapas do MapGenie. O suporte a plugins está em alfa.

</details>

## Configurações e suporte
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>Como acho uma configuração ou refaço o tutorial?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

Pressione **Ctrl+K** na janela principal para achar jogos, configurações, ações e dúvidas da wiki. Pressione **F1** para buscar no texto completo ou refazer o tour guiado. [Veja um exemplo](Search-and-help.md)

</details>

<details>
<summary>Onde o Impulse guarda meus dados?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

Em `%LOCALAPPDATA%\Impulse` no Windows e `~/.local/share/impulse/Local/Impulse` no Linux. Para abrir a pasta, vá em **Configurações > Recursos > Pasta de dados** e clique em **Abrir**.

Ela guarda suas configurações, atalhos, tabelas, progresso dos mapas e logs. Apagar o `Impulse.exe` não apaga esses dados. Para fazer backup, feche o Impulse e copie a pasta. Em outro PC você vai precisar entrar de novo.

Para remover os dados locais também, use **Configurações > Recursos > Desinstalar o Impulse** no Windows.

</details>

<details>
<summary>Como desativo o overlay?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

Defina **Configurações > Overlay > Modo** como **Off**. Para mudar [só para um jogo](Overlay.md#turn-off-the-overlay), use **⋯ > Modo do overlay** na página dele.

</details>

<details>
<summary>Posso mudar o tema?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

Sim. Vá em [Configurações > Aparência](Appearance.md) para escolher uma predefinição ou salvar a sua.

</details>

<details>
<summary>Vocês adicionam meu idioma?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

Não estamos adicionando novos idiomas no momento. Você pode [traduzir a interface localmente](Localization.md) usando o inglês como base.

</details>

<details>
<summary>Como posso apoiar o projeto?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[Dê uma estrela no repositório ou faça uma doação](https://github.com/tweak-for-me/impulse#support), ajude alguém no [Discord](https://discord.gg/kVZX6EBWwx) ou envie um [relato de bug](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml) que a gente consiga reproduzir.

</details>
