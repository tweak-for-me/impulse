## Ve tu primer marcador
<!-- en: see-your-first-pin 49e06376 outdated -->

1. Inicia el juego desde Impulse con un trainer que muestre tu posición. Carga tu partida. [¿Sin trainer o sin mapa?](Pins-in-the-game.md#which-way-fits-my-game)
2. Pulsa **Ctrl+Shift+O** para abrir el overlay. Abre **Mapa**, pulsa **Marcadores en el mundo** junto a las pestañas del mapa y elige **Activar**.
3. Vuelve al juego y gira la cámara durante unos segundos.
4. Abre el mapa otra vez y elige **⋯ > Marcar aquí**. Vuelve al juego, da unos pasos y mira atrás.

![Marcadores del mapa sobre un valle en Death Stranding 2](images/world-pins.webp)

En ese mismo panel puedes previsualizar el aspecto, la distancia y la cantidad de marcadores, o pulsar **Ver en el juego** para probar los cambios en vivo.

## Cómo funciona
<!-- en: how-it-works 2e137f46 outdated -->

**¿Qué mantiene un marcador en su sitio?** Impulse relaciona un punto del mapa con un lugar del juego, como la entrada de un puente. También necesita saber dónde está la cámara del juego y hacia dónde apunta. Al girar, Impulse dibuja el marcador donde aparece ahora esa entrada en tu pantalla.

**¿Por qué girar la cámara?** Un juego puede guardar varias copias de la misma vista. Girarla unos segundos ayuda a Impulse a detectar la que se actualiza primero. Puedes quedarte quieto, pero una imagen fija no da pistas y un menú puede usar otra cámara. Impulse recuerda cómo encontrarla salvo que algo cambie, por ejemplo tras una actualización del juego.

**¿Por qué empezar con un trainer?** Un mapa del catálogo y la cámara del juego pueden usar distintas unidades o no coincidir en dónde está el norte. Impulse compara la posición que reporta el trainer con la de la cámara para alinear ambas. Guarda esa correspondencia para poder seguirte sin trainer la próxima vez. En tercera persona, girar la cámara alrededor de tu personaje le ayuda a calcular dónde estás frente a ella.

**¿Por qué marcar dos lugares?** En un mapa sin seguimiento, el primer punto indica dónde cae un lugar del juego sobre el mapa. El segundo le indica hacia dónde apunta el mapa y a cuánto equivale un paso en él. Elige dos referencias lejanas entre sí, como los dos extremos de un puente largo. Así un pequeño margen de error en cualquiera de ellas importa menos.

![El indicador del jugador junto a los controles del mapa](images/world-place.webp)

**¿Por qué algunos marcadores no tienen altura?** Un punto en el mapa puede señalar un puente o la carretera que pasa por debajo. Si el mapa no indica altura, Impulse oculta ese marcador salvo que actives **Marcadores sin altura** y conozca la tuya. En ese caso el marcador sube y baja contigo, aunque el puente esté muy por encima.

**¿Por qué usar En juego?** Solo el [overlay En juego](Overlay.md#which-mode-should-i-use) dibuja marcadores 3D directamente en la imagen del juego. Además puede leer la profundidad del juego para saber a qué distancia está una superficie. Así Impulse sabe cuándo atenuar un marcador tras una pared y dónde colocarlo sobre la roca que estás mirando.

**¿Esto modifica el juego?** Mostrar marcadores solo los añade a la imagen. No cambia el mundo del juego ni tu partida guardada. Usa Impulse únicamente en juegos de un jugador, incluso sin trainer.

## ¿Qué opción encaja con mi juego?
<!-- en: which-way-fits-my-game 3c23116b -->

| Qué tienes | Qué hacer |
| --- | --- |
| Un mapa del catálogo con seguimiento por trainer | Elige **Jugar + trainer** la primera vez. Juega hasta ver marcadores en el juego. |
| El mismo mapa la próxima vez | Para jugar sin trainer, elige **⋯ > Iniciar sin mods** en la página del juego. |
| Un mapa sin seguimiento | Elige **Mostrarme en este mapa** y marca dónde estás en dos referencias lejanas. |
| Sin mapa | Elige **Añadir tu propio mapa** en la página del juego para empezar con una cuadrícula vacía. |
| Sin trainer | Pulsa **Jugar** en la página del juego. Usa tu propio mapa o uno que puedas calibrar con dos referencias. |

## Usa un marcador sin abrir el mapa
<!-- en: use-a-pin-without-opening-the-map 584e8eb0 -->

Apunta a un marcador para interactuar con él. Las teclas aparecen junto al marcador y se muestran en **Ajustes > Atajos**, junto con **Marcar donde miras**.

![La rueda de acciones sobre un marcador en el juego](images/world-wheel.webp)

## Cuando algo no cuadra
<!-- en: when-something-is-off 5615acac -->

<details>
<summary>¿Por qué no aparecen marcadores después de activarlos?</summary>
<!-- en: why-are-there-no-pins-after-i-turn-them-on 44fec69a outdated -->

Puede que Impulse haya detectado la cámara del menú en lugar de la tuya. Una actualización del juego también puede cambiar cómo la encuentra. Carga tu partida, cierra los menús del juego y pulsa **Buscar de nuevo** en **Marcadores en el mundo**. Mira alrededor en el juego.

</details>

<details>
<summary>¿Por qué los marcadores se alejan de su sitio al caminar?</summary>
<!-- en: why-do-pins-get-farther-from-their-places-as-i-walk ebfb3992 outdated -->

Si una referencia quedó desplazada, el mapa puede verse bien cerca de la otra pero ligeramente girado o estirado. Abre **⋯ > Corregir mi posición** en el mapa y comprueba ambos puntos frente a las referencias.

Si fue un trainer quien configuró el mapa, ejecútalo y elige **Buscar de nuevo** en **Marcadores en el mundo**. Así Impulse comprueba la alineación entre el mapa y la cámara.

</details>

<details>
<summary>¿Por qué mi marcador cayó bajo el agua o detrás de un cristal?</summary>
<!-- en: why-did-my-pin-land-under-water-or-behind-glass 8e34ec8d -->

El juego puede dibujar agua o cristal pero informar la profundidad de la superficie que hay detrás. Apunta a algo sólido, como una roca en la orilla.

</details>
