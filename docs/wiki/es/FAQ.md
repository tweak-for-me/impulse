## Sobre Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>¿Cómo funciona Impulse? ¿Es un parche de Wand?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

No. Impulse es una app independiente. No parchea ni modifica Wand y funciona sin la app de Wand.

Impulse no crea trainers. Ejecuta los creados por otros y te ofrece la lista de mods, atajos, overlay y mapas. Los trainers vienen de dos fuentes independientes:

- **Trainers de Wand** vienen del catálogo online de Wand. Impulse inicia sesión en tu cuenta de Wand, descarga el trainer de tu juego y lo ejecuta.
- **Tablas CE** son archivos `.CT` que buscas e importas tú mismo. Impulse los ejecuta mediante el Cheat Engine instalado en tu PC.

En ambos casos, el trainer se carga en el juego en ejecución y cambia valores como la salud o la resistencia en su memoria. Si desactivas una fuente, solo desaparecen sus trainers. La otra sigue funcionando.

</details>

<details>
<summary>¿Es legal? ¿Parchean o crackean algo?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

Ni parches ni cracks. Impulse no modifica archivos y hace con tu propia cuenta lo mismo que el cliente oficial. Es un proyecto independiente y no está afiliado a ninguna editora. No es asesoramiento legal.

</details>

<details>
<summary>¿Puedo usar Impulse en Linux?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

Sí, de forma experimental, mediante Steam y Proton. La [guía de Linux](Linux.md) explica cómo arrancar con Steam y conectarlo a un juego ya abierto.

</details>

<details>
<summary>¿Hay límite de tiempo o versión de pago?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

No. Impulse no tiene límites de tiempo ni funciones de pago. Los juegos y los proveedores de trainers tienen sus propias condiciones.

</details>

<details>
<summary>¿Necesito la app o una cuenta de Wand?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

No necesitas la app de Wand. Necesitas una cuenta de Wand, pero solo para los trainers de Wand.

Aquí, Wand puede referirse a tres cosas distintas:

| | ¿La necesitas? |
|---|---|
| **La app de Wand** en tu PC | **No.** Impulse descarga los pocos archivos que ejecutan los trainers de Wand. Si la app está instalada, usa sus archivos sin modificarlos. Mantén la app cerrada mientras uses un trainer de Wand en Impulse. |
| **Una cuenta de Wand** | **Sí, para trainers de Wand.** Vienen de los servidores de Wand, que piden iniciar sesión. |
| **Trainers de Wand** en Impulse, en **Ajustes > Fuentes** | **Sí, para trainers de Wand.** Este interruptor no es la app de Wand, sino la fuente de trainers. Si lo desactivas, todos desaparecen de Impulse. |

Si solo usas tablas de Cheat Engine, no necesitas nada de Wand. Sí necesitas tener Cheat Engine instalado.

</details>

<details>
<summary>¿Qué funciona sin conexión?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** las tablas locales funcionan si tienes Cheat Engine instalado. Los scripts de una tabla pueden necesitar internet.
- **Wand:** ejecuta el trainer una vez con conexión. Abrir la lista de mods no descarga el trainer por sí solo. Una nueva versión puede requerir otra descarga.
- **Mapas:** visita antes las zonas y niveles de zoom que necesites. [Descarga las fotos y videos de marcadores](Maps.md#download-pin-media) por separado.
- **Ayuda:** pulsa **F1** para leer la wiki sin conexión. Las imágenes requieren internet.

Pruébalo sin conexión antes de viajar. Puede que el juego o el lanzador sigan necesitando internet.

</details>

<details>
<summary>¿Ralentizará mi juego?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

En Windows medimos unos 50-60 MB de RAM en reposo. Los mapas, el video y el overlay pueden usar más. Si bajan los FPS, [desactiva el overlay para ese juego](Overlay.md#turn-off-the-overlay) y compara la misma escena.

</details>

<details>
<summary>Mi antivirus marcó Impulse. ¿Es seguro?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

Los trainers modifican la memoria de un juego en ejecución, lo que puede activar una alerta. No des por hecho que sea un falso positivo. Comprueba qué archivo fue marcado y [verifica tu descarga](Troubleshooting.md#verify-your-download) antes de ejecutar nada. Mantén tu antivirus activo.

</details>

## Juegos y trainers
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>¿Qué juegos admite Impulse?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

Busca un [trainer de Wand](Games-and-trainers.md#pick-a-wand-trainer) o una tabla de Cheat Engine que coincida con tu juego, tienda y versión. No creamos trainers ni aceptamos peticiones de nuevos. Puedes [usar el overlay y los mapas sin trainer](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>¿Puedo usarlo en multijugador?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Usa Impulse solo en juegos de un jugador. Incluso sin mods, un sistema antitrampas puede bloquear el overlay o suspender tu cuenta.

</details>

<details>
<summary>¿Qué es un archivo .CT? ¿Funcionarán todas las tablas?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Una tabla de Cheat Engine es un archivo con controles, valores y scripts para un juego. Impulse usa Cheat Engine para ejecutarla. Algunas entradas necesitan activar otra primero, requieren código Lua de confianza o no son compatibles. [Importar una tabla](Cheat-Engine-tables.md)

</details>

<details>
<summary>¿Puedo ejecutar Wand y un .CT a la vez?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

Sí. En Impulse, [inicia primero el trainer de Wand y luego conecta la tabla](Cheat-Engine-tables.md#use-a-table-alongside-wand). Evita cambiar el mismo valor en ambos.

</details>

<details>
<summary>Un mod dejó de funcionar. ¿Quién puede arreglarlo?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Prueba el mismo trainer en Wand o la misma tabla en Cheat Engine sin Impulse. Si también falla allí, contacta con su autor. Si solo falla en Impulse, [infórmanos con el log](Troubleshooting.md#report-a-bug).

</details>

## Mapas y móviles
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>¿Mi juego tiene mapa interactivo?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

Busca la vista previa del mapa en la página del juego. Los mapas llegan de proveedores, incluidos Wand y [plugins](Plugins.md). Tener trainer no garantiza mapa, posición en vivo ni teletransporte. Si no hay mapa, puedes [crear el tuyo](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>¿Puedo conservar mi progreso del mapa de Wand?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

Sí. Abre el mapa y elige **⋯ > Importar desde Wand**. Es una [importación en un solo sentido](Map-progress.md), no sincronización automática.

</details>

<details>
<summary>¿Pueden arreglar un mapa o un marcador desactualizado?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

El proveedor mantiene el original. Puedes [mover tu propia copia del marcador](Maps.md#fix-a-misplaced-pin) o importar correcciones de otro jugador. Si el marcador está bien en la fuente pero mal en Impulse, [avísanos](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>¿Puedo usar mapas en Android o iPhone?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

Sí. Abre el [panel remoto](Remote-panel.md) en el navegador del móvil o en la app de Android y toca **Mapa**. El juego y el trainer siguen ejecutándose en tu PC.

</details>

<details>
<summary>¿Qué son los plugins y dónde se consiguen?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

Los plugins añaden fuentes de contenido. [Impulse Maps Extended](Plugins.md) añade mapas de MapGenie. El soporte de plugins está en alfa.

</details>

## Ajustes y soporte
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>¿Cómo busco un ajuste o repito el tutorial?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

Pulsa **Ctrl+K** en la ventana principal para encontrar juegos, ajustes, acciones y preguntas de la wiki. Pulsa **F1** para buscar en todo el texto o repetir el recorrido guiado. [Ver un ejemplo](Search-and-help.md)

</details>

<details>
<summary>¿Dónde guarda Impulse mis datos?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

En `%LOCALAPPDATA%\Impulse` en Windows y `~/.local/share/impulse/Local/Impulse` en Linux. Para abrir la carpeta, ve a **Ajustes > Recursos > Carpeta de datos** y pulsa **Abrir**.

Ahí se guardan tus ajustes, atajos, tablas, progreso del mapa y logs. Borrar `Impulse.exe` no los elimina. Para hacer una copia, cierra Impulse y copia la carpeta. En otro PC tendrás que volver a iniciar sesión.

Para borrar también los datos locales, usa **Ajustes > Recursos > Desinstalar Impulse** en Windows.

</details>

<details>
<summary>¿Cómo desactivo el overlay?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

Pon **Ajustes > Overlay > Modo** en **Off**. Para cambiarlo [solo en un juego](Overlay.md#turn-off-the-overlay), usa **⋯ > Modo del overlay** en su página.

</details>

<details>
<summary>¿Puedo cambiar el tema?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

Sí. Ve a [Ajustes > Apariencia](Appearance.md) para elegir un preajuste o guardar el tuyo.

</details>

<details>
<summary>¿Pueden añadir mi idioma?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

Por ahora no estamos añadiendo nuevos idiomas. Puedes [traducir la interfaz localmente](Localization.md) partiendo del inglés.

</details>

<details>
<summary>¿Cómo puedo apoyar el proyecto?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[Dale una estrella al repositorio o haz una donación](https://github.com/tweak-for-me/impulse#support), ayuda a alguien en [Discord](https://discord.gg/kVZX6EBWwx) o envía un [reporte de error](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml) que podamos reproducir.

</details>
