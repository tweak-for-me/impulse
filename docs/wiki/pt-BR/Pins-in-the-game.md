## Veja seu primeiro marcador
<!-- en: see-your-first-pin 49e06376 outdated -->

1. Inicie o jogo pelo Impulse com um trainer que mostre sua posição. Carregue seu save. [Sem trainer ou sem mapa?](Pins-in-the-game.md#which-way-fits-my-game)
2. Pressione **Ctrl+Shift+O** para abrir o overlay. Abra **Mapa**, clique em **Marcadores no mundo** ao lado das abas do mapa e escolha **Ativar**.
3. Volte ao jogo e gire a câmera por alguns segundos.
4. Abra o mapa de novo e escolha **⋯ > Marcar aqui**. Volte ao jogo, dê alguns passos e olhe para trás.

![Marcadores do mapa sobre um vale em Death Stranding 2](images/world-pins.webp)

No mesmo painel, veja a prévia do visual, da distância e da quantidade de marcadores, ou clique em **Ver no jogo** para testar as mudanças ao vivo.

## Como funciona
<!-- en: how-it-works 2e137f46 outdated -->

**O que mantém o marcador no lugar?** O Impulse liga um ponto do mapa a um lugar do jogo, como a entrada de uma ponte. Ele também precisa saber onde está a câmera do jogo e para onde ela olha. Conforme você vira, o Impulse desenha o marcador exatamente onde a entrada da ponte aparece na sua tela.

**Por que girar a câmera?** Um jogo pode manter várias cópias da mesma visão. Girar por alguns segundos ajuda o Impulse a achar a que atualiza primeiro. Você pode ficar parado, mas uma visão parada não dá pista nenhuma e um menu pode usar outra câmera. O Impulse lembra como achá-la, a menos que algo mude, por exemplo depois de uma atualização do jogo.

**Por que começar com um trainer?** Um mapa do catálogo e a câmera do jogo podem usar unidades diferentes ou discordar sobre qual lado é o norte. O Impulse compara a posição informada pelo trainer com a da câmera para alinhar os dois. Ele salva esse alinhamento para seguir você sem o trainer na próxima vez. Em terceira pessoa, girar a câmera ao redor do personagem ajuda o Impulse a calcular onde você está na frente dela.

**Por que marcar dois lugares?** Em um mapa sem rastreio, o primeiro lugar mostra ao Impulse onde um ponto do jogo fica no mapa. O segundo mostra para que lado o mapa está virado e quanto um passo anda nele. Escolha dois pontos de referência bem afastados, como as duas pontas de uma ponte longa. Assim, um pequeno erro em qualquer ponta faz menos diferença.

![O marcador do jogador ao lado dos controles do mapa](images/world-place.webp)

**Por que alguns marcadores não têm altura?** Um ponto no mapa pode ser a ponte ou a estrada embaixo dela. Se o mapa não informar a altura, o Impulse deixa o marcador de fora, a menos que você ative **Marcadores sem altura** e ele saiba a sua altura. Aí o marcador sobe e desce com você, mesmo que a ponte fique bem acima.

**Por que usar No jogo?** Só o [overlay No jogo](Overlay.md#which-mode-should-i-use) desenha marcadores 3D direto na imagem do jogo. Ele também pode ler a profundidade do jogo, que diz a que distância está uma superfície. É assim que o Impulse sabe quando esmaecer um marcador atrás de uma parede e onde fixar um marcador na pedra para a qual você está olhando.

**Isso altera o jogo?** Mostrar marcadores só os desenha na imagem. Não muda o mundo do jogo nem o seu save. Use o Impulse apenas em single-player, mesmo sem trainer.

## Qual jeito serve para o meu jogo?
<!-- en: which-way-fits-my-game 3c23116b -->

| O que você tem | O que fazer |
| --- | --- |
| Um mapa do catálogo com rastreio pelo trainer | Escolha **Jogar + trainer** na primeira vez. Jogue até ver os marcadores no jogo. |
| O mesmo mapa na próxima vez | Para jogar sem trainer, escolha **⋯ > Iniciar sem mods** na página do jogo. |
| Um mapa sem rastreio | Escolha **Me mostrar neste mapa** e marque onde você está em dois pontos de referência distantes. |
| Nenhum mapa | Escolha **Adicionar mapa próprio** na página do jogo para começar com uma grade vazia. |
| Nenhum trainer | Clique em **Jogar** na página do jogo. Use seu próprio mapa ou um que dê para marcar com dois pontos de referência. |

## Usar um marcador sem abrir o mapa
<!-- en: use-a-pin-without-opening-the-map 584e8eb0 -->

Mire em um marcador para interagir com ele. As teclas aparecem no marcador e ficam listadas em **Configurações > Atalhos**, junto com **Marcar onde você olha**.

![A roda de ações sobre um marcador no jogo](images/world-wheel.webp)

## Quando algo não bate
<!-- en: when-something-is-off 5615acac -->

<details>
<summary>Por que não aparece nenhum marcador depois que eu ativei?</summary>
<!-- en: why-are-there-no-pins-after-i-turn-them-on 44fec69a outdated -->

O Impulse pode ter achado a câmera do menu em vez da sua. Uma atualização do jogo também pode mudar como o Impulse acha a câmera. Carregue seu save, feche os menus do jogo e clique em **Procurar de novo** em **Marcadores no mundo**. Olhe ao redor no jogo.

</details>

<details>
<summary>Por que os marcadores se afastam do lugar conforme eu ando?</summary>
<!-- en: why-do-pins-get-farther-from-their-places-as-i-walk ebfb3992 outdated -->

Se um dos pontos de referência ficou fora do lugar, o mapa pode parecer certo perto do outro, mas levemente girado ou esticado. Abra **⋯ > Corrigir minha posição** no mapa e confira os dois lugares nos pontos de referência.

Se foi um trainer que configurou o mapa, rode o trainer e escolha **Procurar de novo** em **Marcadores no mundo**. Assim o Impulse pode refazer o alinhamento entre o mapa e a câmera.

</details>

<details>
<summary>Por que meu marcador ficou embaixo d'água ou atrás de um vidro?</summary>
<!-- en: why-did-my-pin-land-under-water-or-behind-glass 8e34ec8d -->

O jogo pode mostrar água ou vidro, mas informar a profundidade da superfície atrás deles. Mire em algo sólido, como uma pedra na margem.

</details>
