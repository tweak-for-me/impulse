## Shared

off = Off
on = On
decrease = Reducir
increase = Aumentar
reveal = Mostrar contraseña
previous = Anterior
next = Siguiente
close = Cerrar
clear-filter = Borrar filtro
cancel = Cancelar
done = Listo
stop-first = Para el trainer primero.
# today = Today
# yesterday = Yesterday
# The same inside a sentence: read today, 14:02.
# lately-today = today, { $time }
# lately-yesterday = yesterday
# spent-hours = { $hours } h { $minutes } min
# spent-minutes = { $minutes } min
day = { $day } { $month ->
    [1] ene
    [2] feb
    [3] mar
    [4] abr
    [5] may
    [6] jun
    [7] jul
    [8] ago
    [9] sep
    [10] oct
    [11] nov
   *[12] dic
} { $year }
# A number's marks: between thousands, before decimals.
number-group = .
number-decimal = ,

## Tray: Windows menu words

tray-open = Abrir Impulse
tray-stop = Parar todos los trainers
tray-overlay = Overlay
tray-quit = Salir

## Failures: a kind's words fit after "It could not be loaded:"

failure-offline = sin conexión
failure-server = el servidor no envió el archivo: inténtalo más tarde
failure-no-browser = Microsoft Edge WebView2 Runtime no está instalado
failure-signed-out = sin iniciar sesión
failure-full = no queda espacio
failure-not-found = no encontrado
failure-unsupported = todavía no es compatible
failure-setup-needed = falta un ajuste: revisa Ajustes > Fuentes
failure-game-not-found = no se encontró el juego
failure-launch-failed = el launcher no pudo iniciar el juego: consulta el log para ver los detalles
failure-not-started = el juego no se inició a tiempo: revisa su launcher y vuelve a intentarlo
failure-not-running = el juego no fue iniciado a tiempo: inícialo tú y vuelve a intentarlo
failure-external-launch = este trainer solo funciona con un juego que inicias tú: inícialo y pulsa Conectar trainer
failure-game-exited = el juego se cerró antes de que entrara el trainer
failure-refused = solicitud rechazada
failure-elevated = el juego se ejecuta como administrador: reinicia Impulse como administrador
failure-protected = la protección del juego no admite trainers
failure-needs-64 = el trainer necesita la versión de 64 bits del juego: inicia esa
failure-needs-32 = el trainer necesita la versión de 32 bits del juego: inicia esa
failure-load-failed = no se pudo cargar el trainer en el juego: consulta el log para ver los detalles
failure-trainer-failed = el trainer no arrancó en el juego: consulta el log para ver los detalles
failure-restart = el juego ya se está ejecutando: ciérralo y luego inícialo desde aquí
failure-internal = algo salió mal: consulta el log para ver los detalles
failure-place = { $why }: revisa Ajustes > Fuentes

## Page

catalog-failed-tag = [ Sin catálogo ]
catalog-failed = El catálogo de juegos no está disponible
catalog-failed-body = No se pudo descargar: { $why }. Impulse volverá a intentarlo la próxima vez que se abra.
trouble-network-blocked-title = Impulse tiene bloqueado el acceso a internet
trouble-network-blocked = Un firewall o antivirus lo bloquea (error 10013 de Windows). Permite Impulse.exe en él y reinicia Impulse.
library-filter = filtrar
picker-filter = nombre del juego
picker-find-filter = juego, ajuste o acción
page-search-everything = buscar en todo
page-search-key = Ctrl K
page-add-game = Añadir juego
page-get-on = Conseguir en { $store }
page-add-manually = Añadir juego manualmente...
# home-desktop = Desktop
# home-open = Open { $name }
# home-hold = Hold
# home-key-open = Enter
# home-key-back = Esc
# home-key-x = Ctrl Enter
# home-key-y = Shift Enter
page-admin = Ejecutándose como administrador: también se conecta a juegos iniciados como administrador
page-overlay = Overlay
page-process = Proceso
page-overlay-mode = Modo del overlay
page-hotkeys = Atajos
page-inherited = { $value } · Predeterminado
page-star = Añadir a favoritos
page-unstar = Quitar de favoritos
page-hide = Ocultar de la lista
page-unhide = Mostrar en la lista
page-hidden = Se ocultó { $name } de la lista
page-folder = Abrir la carpeta del juego
page-launcher = Abrir en { $launcher }
page-source = Opciones del juego
page-menu-game = Juego
page-game-source = Origen del juego
page-engines = Motores
page-tab-none = Ninguno
page-tab-mods = { $count ->
    [one] { $count } mod
   *[other] { $count } mods
}
page-tables = Tablas
page-tables-yours = Tus tablas
# page-tables-named = { $count ->
#     [one] { $count } of your tables has its name. A table may not fit every game version.
#    *[other] { $count } of your tables have its name. A table may not fit every game version.
# }
# page-tables-with-name = With its name
# page-table-use = Use
# page-tables-choose = Choose from your tables…
# page-tables-all-yours = All your tables
# page-table-used = { $name } is this game's table now
# choose-title = Choose a table for { $game }
# choose-filter = filter by name, file or game
# choose-several = Ctrl or Shift picks several
# choose-add = { $count ->
#     [one] Add { $count } table
#    *[other] Add { $count } tables
# }
# choose-first = { $name } is used now, the other waits in the game's list
# choose-none = { $count ->
#     [one] Your table does not match { $query }
#    *[other] None of your { $count } tables matches { $query }
# }
# choose-none-hint = Names, files and games were searched, not what is inside a table
# choose-plugin = From a plugin
page-table-import = Importar tabla…
page-table-all = Todas las tablas
page-table-settings = Ajustes
page-table-remove = Quitar de este juego
page-table-none = Aún no hay tabla
page-table-yours = Tu archivo
page-table-removed = Se quitó { $name } de este juego
page-undo = Deshacer
page-table-mods = { $count ->
    [one] { $count } mod
   *[other] { $count } mods
}
page-table-wait = { $count } en espera
page-as-settings = Como en ajustes
page-custom = Manual
page-live = Activo
page-active = { $active ->
    [one] { $active }/{ $total } activo
   *[other] { $active }/{ $total } activos
}
page-idle = Inactivo
page-log = Log
page-hotkeys-on = Atajos on
page-hotkeys-off = Atajos off
disclaimer-title = Antes de empezar
disclaimer-lead = Impulse es una app no oficial para tu cuenta de { $sources }; no está hecha ni respaldada por { $sources }.
disclaimer-does = Qué hace Impulse
disclaimer-does-sign-in = Inicia sesión en tu cuenta.
disclaimer-does-ask = Obtiene tus juegos, trainers y mapas de { $sources }.
disclaimer-does-download = Descarga los componentes de Wand que faltan solo cuando pulsas Descargar.
disclaimer-does-local = Guarda tu sesión y tus ajustes en este PC.
disclaimer-not = Qué no hace Impulse
disclaimer-not-password = No guarda tu contraseña ni la envía a ningún sitio que no sea { $sources }.
disclaimer-not-change = No modifica tu cuenta ni tu app de { $sources }.
disclaimer-not-analytics = No recopila estadísticas ni envía datos sobre ti a sus desarrolladores.
disclaimer-ban-risk = Los trainers y tablas pueden provocar bloqueos en juegos online. Las tablas son solo para un jugador. Úsalos bajo tu responsabilidad.
disclaimer-everyone = Para todos
disclaimer-account = Tu cuenta de { $sources }
disclaimer-turn-off = Desactivar
disclaimer-understand = Entendido
first-step-engines = Motores
first-step-agree = Aceptar
first-step-setup = Configurar
engines-title = ¿Qué quieres que ejecute Impulse?
engines-body = Elige uno o ambos. Puedes cambiarlo luego en Ajustes > Fuentes; no se descarga ni se muestra nada del motor que dejes desactivado.
engines-needs = Necesita
first-overlay = Mods, mapas y avisos directamente en el juego, sin Alt+Tab. Puedes activarlo o desactivarlo luego en Ajustes > Overlay.
first-overlay-needs = una pequeña DLL que Impulse descarga y carga en tus juegos. El antivirus puede avisar sobre ella.
engines-both = Ambos: puedes cambiar entre ellos en cada juego
first-setup-title = Configurar
first-continue = Continuar
first-back = Atrás
first-finish = Finalizar
first-finish-without = Finalizar sin esto
first-folder-pick = Elegir su carpeta...
first-folder-change = Elegir otra carpeta...
first-sign-in = Iniciar sesión en { $sources }
first-signed-in = Sesión iniciada como { $name }
disclaimer-accept = Acepto
disclaimer-exit = Salir
signed-out-title = Error de inicio de sesión
signed-out-body = Impulse no pudo iniciar sesión en { $sources }. Comprueba que la app esté instalada en este PC, que hayas iniciado sesión en ella y que tengas conexión. Después, vuelve a intentarlo. Sin sesión no se pueden cargar los trainers.
signed-out-no-browser = Impulse se conecta a { $sources } mediante Microsoft Edge WebView2 Runtime, que no está instalado en este PC. Instálalo y vuelve a intentarlo. Los trainers no pueden cargarse hasta que funcione.
signed-out-get-browser = Obtener WebView2
signed-out-retry = Reintentar
signed-out-why = Motivo: { $why }
signed-out-trying = Iniciando sesión…
signed-out-close = Cerrar
signed-out-form-title = Iniciar sesión
signed-out-unofficial = Inicio de sesión no oficial
signed-out-form-body = Impulse no está hecho por { $sources }. Tu contraseña va únicamente a { $sources } y no se guarda.
signed-out-login = Correo o nombre de usuario
signed-out-password = Contraseña
signed-out-sign-in = Iniciar sesión
signed-out-confirm = Confirma que eres humano en la ventana pequeña
signed-out-no-account = ¿No tienes cuenta?
signed-out-sign-up = Crea una
signed-out-reset = ¿Olvidaste la contraseña?
signed-out-adopt = Usar la sesión de { $sources } en este PC
signed-out-or-off = O desactívalo en Ajustes
setup-title = Componentes
setup-title-missing = Faltan componentes
setup-body = Impulse los necesita para iniciar sesión y ejecutar trainers.
setup-missing = No está en este PC
setup-download = Descargar
setup-update = Actualizar a { $version }
setup-cancel = Cancelar
setup-retry = Reintentar
setup-why = Motivo: { $why }
setup-installing = Instalando…
setup-progress = { $done } de { $total } MB
setup-progress-open = { $done } MB
setup-checking = Comprobando…
setup-version = Versión
setup-here = En este PC
page-minimize = Minimizar
page-maximize = Maximizar
page-restore = Restaurar

## Library

library-favorites = Favoritos
library-games = Juegos
library-hidden = Ocultos
library-show-hidden = Mostrar juegos ocultos
library-no-match = Sin resultados
library-filtered = { $shown } de { $total }
library-no-trainers = Ocultos por el filtro de trainers
library-show-all = Incluir todos los juegos
library-add = Añadir
library-add-game = Añadir un juego
library-resize = Ajustar el ancho de la lista de juegos
library-live = Activo
library-waiting = En espera
library-outdated = Puede fallar
library-no-trainer = Sin trainer
library-engine-count = { $engine } { $count }
library-menu = Opciones de lista
library-actions = Acciones del juego
library-sort = Ordenar
library-sort-played = Última partida
library-played-on = Última partida: { $date }
library-sort-most = Más jugados
library-sort-name = Nombre A-Z
library-sort-name-back = Nombre Z-A
library-trainer-only = Solo juegos con trainer
library-scanning-tag = [ Buscando ]
library-scanning = Buscando juegos instalados
library-scanning-body = Consultando el catálogo y tus launchers.
library-empty-tag = [ Sin juegos ]
library-empty = No se encontraron juegos instalados
library-empty-body = Impulse busca en Steam, Epic, GOG, Ubisoft, Xbox, Rockstar, EA y Amazon Games los juegos para los que tiene trainers.
library-source-own = .exe propio
library-source-show = Mostrar en carpeta
library-source-add = Añadir .exe
library-source-change = Cambiar .exe
library-source-remove = Quitar .exe
library-source-trainer = Cambiar trainer...
library-source-own-trainer = Su propio trainer
library-source-import = Importar { $name }...
library-import-pick = Elegir archivo
library-imported = { $name } es ahora el trainer de este juego
library-held = Un juego en ejecución lo está usando
import-title = Importando { $name }
import-replace-title = ¿Reemplazar { $name }?
import-done = Se importó { $name }
import-unlinked = Se importó { $name }, pero no se asignó como trainer de este juego
import-failed = No se importó
import-replace-failed = No se usó el archivo nuevo
import-copied = { $done } de { $total }
import-holds = Qué contiene
import-wait-hint = ajustables cuando su script esté activo
import-hotkeys = { $count ->
    [one] 1 atajo del archivo
   *[other] { $count } atajos del archivo
}
import-hotkeys-hint = puedes reasignarlos como en cualquier trainer
# outdated, English now: Single-player only: tables write into the game's memory.
import-single = Solo para un jugador: escribe en la memoria del juego.
# import-many-done = { $count ->
#     [one] { $done } of { $count } file imported
#    *[other] { $done } of { $count } files imported
# }
# import-many-title = Import tables
# import-many-code = { $mods }. Its code is off until you trust it
# import-many-into = Into the group
# import-many-here = Already in your tables, left where it is
# import-many-joined = They are in { $game }'s list now.
# import-many-more = Choose more files
# import-many-close = Done
import-checked = Se comprobó { $file }.
import-mods = Mods
import-added = { $count ->
    [one] { $count } añadido
   *[other] { $count } añadidos
}
import-removed = { $count ->
    [one] { $count } eliminado
   *[other] { $count } eliminados
}
import-kept = { $count ->
    [one] { $count } conservado
   *[other] { $count } conservados
}
import-yours = Lo tuyo
import-yours-kept = Se conservan los atajos, fijados y colecciones de los mods mantenidos
import-serves = { $count ->
    [one] Sirve para 1 juego
   *[other] Sirve para { $count } juegos
}
import-replace = Reemplazar
import-replaced = Se reemplazó { $name }
import-stays = { $name } se mantiene como estaba.
import-another = Elegir otro archivo
import-more = { $names } y { $count } más
sources-tables-empty = Aún no hay tablas
# outdated, English now: Import .CT files, several at once if you like, or drop them here. A table can be used for any of your games.
sources-tables-empty-hint = Importa una desde la pestaña de Cheat Engine de un juego o suelta un archivo .CT en la ventana.
# group-new = New group
# group-new-option = New group…
# group-import-into = Import into { $group }
# group-your-games = Your games
# group-none = No group
# group-new-takes = { $count ->
#     [one] { $count } table goes in
#    *[other] { $count } tables go in
# }
# group-new-named = A group named “{ $name }”
# group-new-no-game = For no game
# group-new-hint = Enter makes it, Esc drops it
# group-import = Import into it…
# group-rename = Rename
# group-game = Its game
# group-ungroup = Ungroup
# group-stays = Tables stay
# group-joins = They join the game's list too
# group-drop = { $count ->
#     [one] Drop to import { $count } file here
#    *[other] Drop to import { $count } files here
# }
# group-empty = Drop tables here
# your-tables-filter = filter
# your-tables-col-name = Table
# your-tables-col-mods = Mods
# your-tables-col-code = Code
# your-tables-col-used = Used by
# your-tables-col-imported = Imported
# your-tables-in-use = In use
# your-tables-running = Running
# your-tables-use-it = Use it
# your-tables-no-game = No game
# your-tables-games = { $count ->
#     [one] { $count } game
#    *[other] { $count } games
# }
# your-tables-use-for = Use for a game…
# your-tables-move = Move to group
# your-tables-rename = Rename
# your-tables-selected = { $count ->
#     [one] { $count } selected
#    *[other] { $count } selected
# }
# your-tables-delete-many = { $count ->
#     [one] Delete { $count } table?
#    *[other] Delete { $count } tables?
# }
# your-tables-delete-many-goes = Their pins, hotkeys and collections go with them. The files on your disk stay.
# your-tables-shared = Games that share a table share its pins, hotkeys and collections.
sources-table-serves = sirve para { $games }
sources-table-serves-none = no sirve para ningún juego ahora
sources-table-replace = Reemplazar con un archivo más nuevo
sources-table-show = Mostrar el archivo
sources-table-delete = Eliminar
sources-table-delete-title = ¿Eliminar { $name }?
sources-table-delete-serves = { $count ->
    [one] Sirve para { $games }.
   *[other] Sirve para { $count } juegos: { $games }.
}
sources-table-delete-serves-none = No sirve para ningún juego ahora.
sources-table-delete-goes = Se perderán sus fijados, atajos y colecciones. El archivo en tu disco se conserva.
sources-table-not-deleted = No se eliminó: { $why }
# outdated, English now: Trusted
sources-table-code-trusted = Código de confianza
# outdated, English now: Off
sources-table-code-off = Código desactivado
# sources-table-code-none = None
sources-table-code-trust = Confiar en su código
sources-table-code-keep-off = Mantener su código desactivado
sources-table-code-failed = No se cambió: { $why }
code-title = Esta tabla ejecuta su propio código
code-cheats = Registros que lo ejecutan
code-more = y { $count } más
code-hint = Se pregunta una vez por tabla. Si lo dejas desactivado, aparecerán como no compatibles. Puedes cambiarlo en Ajustes > Fuentes.
code-keep-off = Dejarlos desactivados
code-trust = Confiar en esta tabla
library-source-version = Versión
library-version-current-latest = Última
library-version-newest = { $date } (última)
library-version-undated = Sin fecha
library-version-loading = Cargando...
library-version-none = Sin versiones disponibles
library-version-reset = Hay un trainer más nuevo: se restableció la versión que elegiste

## Picker

picker-title = Añadir un juego
picker-owned = ¿Cuál de estos juegos quieres añadir?
picker-unowned = Sin coincidencias en el catálogo: busca por nombre
picker-in-library = { $store }  En biblioteca
picker-prompt = Selecciona el archivo .exe del juego
picker-trainer-title = Elegir un trainer
picker-trainer = Primero sus otras tiendas, luego por nombre: un trainer de otra versión puede no encajar
picker-in-use = En uso
picker-find-title = Buscar
picker-find = Juegos, ajustes y acciones · ↑ ↓ para elegir, Enter para abrir
picker-switch = Cambiar a { $engine }
picker-recent = Recientes
picker-none = Sin resultados
add-program = Programa
add-trainer = Trainer
add-change = Cambiar
add-yes = Añadir
add-named-catalog = Con nombre { $name }, del catálogo
add-named-folder = Con nombre { $name }, de su carpeta
add-match-name = { $engine }: { $name }
add-match = coincidencia del catálogo
add-no-trainer = sin trainer aún
add-in-library = en tu biblioteca
add-find = Buscar en el catálogo...
add-find-hint = sin coincidencias: elígelo por nombre
add-import-hint = un archivo { $files } que hayas descargado
add-none = Ninguno por ahora
add-none-hint = añade uno luego en su página

## Drop

drop-import = Suelta para importar
drop-import-for = { $kind } para { $game }
drop-open = Abre un juego primero
drop-busy = Para el trainer primero
drop-open-for = Luego suelta aquí: { $kind }
drop-add = Suelta para añadir un juego
drop-refused = Suelta un archivo: { $types }

## Cheats

cheats-failed-tag = [ Sin datos ]
cheats-failed = Lista de mods no disponible
cheats-failed-body = No se pudo descargar: { $why }. Impulse volverá a intentarlo cuando abras el juego.
cheats-filter = buscar mods, rutas o atajos
cheats-all = Todos
cheats-layout = Disposición
cheats-auto = Auto
cheats-list = Lista
cheats-grid = Tabla
cheats-collection = Colección
cheats-toggle = Interruptor
cheats-reveal = Mostrar en la lista
cheats-match = { $name } { $count }
cheats-state = Valor / estado
cheats-filter-key = Ctrl F
cheats-pinned = Fijados
cheats-kept = La lista se guarda en el disco con la primera descarga.
cheats-notes = Leer antes de jugar
cheats-no-trainer-tag = [ Sin trainer ]
cheats-no-trainer = Aún no hay trainer para { $game }
cheats-no-trainer-body = Aún no hay trainer para este juego. Impulse te lo indicará en la biblioteca en cuanto salga uno.
cheats-unread = No hay trainer para esta copia de { $game }
cheats-unread-body = Hay un trainer, pero { $file } falta en la carpeta del juego o no se puede leer. Comprueba los archivos del juego en su launcher.
cheats-unread-linux = El trainer necesita la versión de Windows, pero { $file } falta en la carpeta del juego o no se puede leer. Si tienes la versión nativa de Linux, abre Propiedades > Compatibilidad del juego en Steam, fuerza Impulse u otra herramienta de Proton y deja que Steam vuelva a descargar el juego. Si ya usas Proton, verifica los archivos del juego.
cheats-other-store = Aún no hay ninguno para esta tienda, pero la versión de { $store } sí tiene. Las versiones pueden variar entre tiendas, así que puede que no encaje con la tuya.
cheats-use-trainer = Usar el trainer de { $store }
cheats-other-trainer = Otro trainer...
cheats-not-installed = No instalado · añade el juego para usar sus mods
cheats-loading-tag = [ Cargando ]
cheats-loading = Cargando mods
# Optional selector: $count
cheats-shown = { $count ->
    [one] { $shown } mod
   *[other] { $shown } mods
}
cheats-filtered = { $total ->
    [one] { $shown } de { $total } mod
   *[other] { $shown } de { $total } mods
}
cheats-hidden = { $count ->
    [one] Opciones de lista · { $count } oculta
   *[other] Opciones de lista · { $count } ocultas
}
cheats-clashes = { $count ->
    [one] Opciones de lista · 1 atajo en conflicto
   *[other] Opciones de lista · { $count } atajos en conflicto
}
cheats-all-hidden = Todas las categorías están ocultas
cheats-no-visible-match = Sin resultados en las categorías visibles
cheats-no-match = Ningún mod coincide con el filtro
cheats-no-pinned = Ningún mod fijado coincide
cheats-no-active = Ningún mod activo coincide
cheats-no-saved = Ningún mod guardado coincide
cheats-retired = Trainer retirado
cheats-retired-body = Ya no recibe actualizaciones y puede que solo funcione con versiones anteriores del juego.
cheats-refused = { $count ->
    [one] 1 mod no se aplicó: puede que el trainer no encaje con esta versión del juego
   *[other] { $count } mods no se aplicaron: puede que el trainer no encaje con esta versión del juego
}
cheats-refused-body = Aparecen marcados abajo para esta sesión.
cheats-refused-show = Mostrarlos
cheats-refused-all = Mostrar todos
cheats-set = Fijar
cheats-add = Añadir
cheats-apply = Aplicar
cheats-choose = Elegir…
cheats-set-done = OK
cheats-send = Enviar
cheats-actions = Acciones
cheats-sent = Enviado
cheats-game = Juego
cheats-game-tip = En el juego: { $value }
cheats-sent-tip = Enviado: { $value }
cheats-value = valor
cheats-text = texto
cheats-bytes = bytes hex
cheats-not-applied = No aplicado
cheats-execute = Activar
cheats-execute-done = Hecho
cheats-save = Guardar
# Optional selector: $count
cheats-saved = { $count ->
    [one] Guardado { $saved }
   *[other] Guardados { $saved }
}
cheats-save-tip = Los mods que dejes activos al cerrar la sesión se reactivan en la siguiente.
cheats-unsaved = El trainer no permite conservar este mod con Guardar.
cheats-never-save = No guardar nunca
cheats-never-saved = Marcaste este mod para que Guardar lo omita.
cheats-unsave = Quitar de guardados
cheats-reset = Reset
cheats-reset-all = Restablecer todo
cheats-clear-saved = Borrar guardados
cheats-menu = Opciones de lista
cheats-menu-categories = Categorías
cheats-menu-keyboard = Teclado
cheats-menu-numpad = Pasar teclas del teclado numérico a Alt + dígitos
cheats-numpad-moved = { $count ->
    [one] Se movió { $count } tecla del teclado numérico
   *[other] Se movieron { $count } teclas del teclado numérico
}
cheats-menu-reset-hotkeys = Restablecer atajos
cheats-menu-reset-filters = Mostrar todas las categorías
cheats-reset-hotkeys-ask = Todas las teclas que asignaste para { $name } volverán a las originales del trainer.
cheats-menu-unset-hotkeys = Quitar todos los atajos
cheats-unset-hotkeys-ask = No quedará ningún atajo asignado en { $name }, tampoco los originales del trainer.
cheats-collection-empty = Vacía: haz clic derecho en un mod para añadirlo o pulsa Editar
cheats-edit = Editar
cheats-delete = Eliminar
cheats-name-field = nombre
cheats-cancel = Cancelar
cheats-name = Nombre
cheats-icon = Icono
cheats-color = Color
cheats-look = Color e icono
cheats-create = Crear
cheats-collect-live = { $count ->
    [one] Añadir el mod activo
   *[other] Añadir los { $count } mods activos
}
cheats-collection-with = { $count ->
    [one] Con { $count } mod
   *[other] Con { $count } mods
}
cheats-edited = { $count ->
    [one] { $count } mod · sin cambios en el juego
   *[other] { $count } mods · sin cambios en el juego
}
cheats-take = Copiar del juego
cheats-take-tip = Los mods activos ahora, con sus valores
cheats-done = Listo
cheats-only-shown = solo se muestra
cheats-activate = Activar
cheats-turn-off = Desactivar
cheats-start-first = Inicia el juego primero
cheats-delete-collection = Eliminar colección
cheats-delete-collection-ask = ¿Eliminar { $name }? Sus mods se quedan como están.
cheats-collections = Colecciones
cheats-several = { $name } ({ $count })
cheats-leave = Quitar de { $name }
cheats-new-collection = Nueva colección
cheats-new-collection-of = Nueva colección…
cheats-pin = Fijar
cheats-unpin = Desfijar
cheats-waits = Activa { $name } primero
cheats-unsupported = No compatible
cheats-on = { $count ->
    [one] { $count } activo
   *[other] { $count } activos
}
cheats-unsupported-fold = { $count ->
    [one] { $count } no compatible: { $kinds }
   *[other] { $count } no compatibles: { $kinds }
}
cheats-unsupported-count = { $count ->
    [one] { $count } no compatible
   *[other] { $count } no compatibles
}
cheats-table-title = Sin tabla para { $game }
cheats-table-drop = o suelta un archivo en la ventana
cheats-table-imported = importada el { $day }
cheats-table-work = { $count ->
    [one] { $count } funciona
   *[other] { $count } funcionan
}
cheats-table-wait = { $count ->
    [one] { $count } espera un script
   *[other] { $count } esperan un script
}

## Hotkeys

hotkeys-press-keys = Pulsa teclas
hotkeys-off = Off
hotkeys-in-game = En juego
hotkeys-global = Global
hotkeys-enabled = Atajos
hotkeys-enabled-hint = atajos del trainer durante la sesión
hotkeys-works-in = Alcance
hotkeys-works-in-hint = en juego: solo con el juego en primer plano
hotkeys-bind-hint = Esc cancelar · Bksp restaurar · Del quitar
hotkeys-bind-hint-required = Esc cancelar · Bksp restaurar
hotkeys-clash-tip = También activa: { $names } · Clic derecho para corregir
hotkeys-also-fires = También activa: { $names }
hotkeys-conflict = Atajos: conflicto
hotkeys-special = Atajos: bloqueo o pulsación mantenida
hotkeys-conflict-special = Atajos: conflicto · bloqueo o pulsación mantenida
hotkeys-menu = Atajo
hotkeys-change = Cambiar teclas
hotkeys-unset = Quitar
hotkeys-default = Predeterminado: { $keys }
hotkeys-none = ninguno
hotkeys-unset-other = Quitar en { $name }
hotkeys-block = No pasar al juego
hotkeys-blocked-tip = El juego no recibe esta pulsación
hotkeys-hold = Solo al mantener pulsado
hotkeys-held-tip = Activo solo al mantener pulsado
hotkeys-blocked-held-tip = Activo solo al mantener pulsado · El juego no recibe esta pulsación
hotkeys-app = Atajos de la app
hotkeys-app-hint = las teclas del overlay y del mapa
hotkeys-group-pins = Marcadores del mapa
hotkeys-pin-here-hint = coloca un marcador donde estás
hotkeys-pin-shot-hint = coloca un marcador donde estás, con captura de pantalla
hotkeys-pin-there-hint = muestra dónde iría el marcador hasta que lo vuelvas a pulsar
# outdated, English now: puts the pin where the ring is
hotkeys-pin-put-hint = coloca el marcador donde está el anillo; el juego no recibe esta pulsación
hotkeys-reset-app = Restablecer atajos de la app
hotkeys-reset-app-ask = Todos los atajos de la app volverán a su valor predeterminado.
hotkeys-unset-app = Quitar atajos de la app
hotkeys-unset-app-ask = No quedará ningún atajo de la app asignado, salvo el del overlay.
hotkeys-button = Atajos
hotkeys-set-to = Fijar en { $value }
hotkeys-toggle-values = Alternar { $first } ↔ { $second }
hotkeys-second-value = Segundo valor
hotkeys-add-value = Añadir tecla de valor
hotkeys-remove = Quitar
hotkeys-bind-hint-value = Esc cancelar · Del quitar

## Trainer

trainer-none = Sin trainer
trainer-mods = { $count ->
    [one] { $count } mod
   *[other] { $count } mods
}
trainer-from = Trainer de { $store }
trainer-from-tip = Hecho para la versión de { $store }. Las versiones varían entre tiendas, así que puede que no encaje con la tuya.
trainer-version = v{ $version }
trainer-version-unknown = Versión desconocida
trainer-not-installed = No instalado
trainer-outdated = Trainer quizá desactualizado
trainer-outdated-body = No coincide con la versión de tu juego, pero puede que funcione igualmente. Las actualizaciones del trainer vienen de { $provider } e Impulse las obtiene por sí solo.
trainer-sessions = { $count ->
    [one] { $count } sesión
   *[other] { $count } sesiones
}
trainer-played-min = { $count } min de juego
# Optional selector: $count
trainer-played-hours = { $hours } h de juego

## Run

run-conflict-title = ¿Usar ambos trainers?
run-conflict-body = Los mods que cambian lo mismo pueden entrar en conflicto. Activa solo una versión de cada mod.
run-incompatible = Estos motores no pueden ejecutarse a la vez.
run-first-only = Inicia primero este trainer. Tiene que abrir el juego.
run-needs-launch = Este trainer necesita iniciar el juego por sí mismo. Eso no funciona en Linux.
run-switching = un motor se está activando o desactivando, inténtalo en un momento
run-preparing = Preparando el trainer
run-launching = Iniciando el juego
run-waiting = A la espera del juego
run-waiting-for = Esperando a { $exe }
run-process-choose = Elegir proceso
run-process-auto = Auto
run-process-running = En ejecución
run-process-none = No hay programas con ventana
run-attaching = Cargando el trainer
run-stopping = Parando el trainer
run-stop = Parar
run-launch = Jugar + trainer
run-play = Jugar
run-play-alone = Iniciar sin mods
run-attach = Conectar trainer
run-start-game = Iniciar juego
run-start-first = Inicia el juego y luego pulsa Conectar trainer
run-quit-first = Sal de Impulse, inicia el juego y luego abre Impulse con el juego en marcha
run-running = { $exe } está en ejecución
run-enter = Enter
run-session = Sesión
run-last-session = Última sesión
run-active = Activos
run-hotkeys = Atajos
run-idle = Trainer inactivo · inicia el juego para usar los mods
run-unconfirmed-title = Juego actualizado
run-unconfirmed-body = El trainer aún no es compatible con esta versión del juego. Puede que algunos mods no funcionen hasta que se actualice el trainer. ¿Jugar de todos modos?
run-unconfirmed-skip = Jugar siempre
run-ask-cancel = Cancelar
run-unconfirmed-play = Jugar igualmente
run-unconfirmed-ask = Avisar si el juego se actualiza
run-unconfirmed-ask-hint = preguntar antes de jugar si la versión del juego es más nueva que la que admite el trainer
run-elevate-title = El juego se ejecuta como administrador
run-elevate-body = Impulse también debe ejecutarse como administrador para conectarse al juego, incluidos sus atajos y el overlay.
run-elevate-restart = Reiniciar como administrador
run-restart-title = Cierra el juego primero
run-restart-body = Este trainer solo funciona cuando Impulse inicia el juego. Ciérralo y luego inícialo desde aquí.
run-risk-title = Este juego tiene anticheat
run-risk-body = Sus archivos están en la carpeta del juego. Impulse lee su memoria y su overlay puede dibujarse dentro del juego: un anticheat puede banear tu cuenta por eso. Juega solo sin conexión. ¿Continuar bajo tu responsabilidad?
run-rival-wait = Esperando a que se cierre { $app }
run-rival-close = Cerrar { $app }
run-rival-elevated = { $app } se ejecuta como administrador: ciérralo tú y vuelve a iniciar el juego
run-unstopped = Puede que los mods sigan activos hasta reiniciar el juego
run-ended = La sesión se detuvo: { $why }

## Map

teleport-failed = Falló el teletransporte: { $why }
map-failed-tag = [ Sin mapa ]
map-failed = El mapa no está disponible
map-failed-body = No se pudo cargar: { $why }.
map-title = Mapa
map-none = No hay mapa interactivo para este juego
map-link = Vincular mapa
map-unlink = Desvincular mapa
map-own-name = Mapa { $number }
map-own-add = Añadir tu propio mapa
map-own-about = Una cuadrícula vacía para tus marcadores. Empieza donde estés en el juego.
map-own-create = Añadir mapa
map-own-edit = Clic derecho para renombrar o eliminar
map-own-rename = Nombre del mapa
map-own-save = Guardar
map-own-delete = Eliminar mapa…
map-own-delete-title = Eliminar mapa
map-own-delete-ask = ¿Eliminar { $name } y todos sus marcadores?
map-own-waits = El mapa empieza donde estés: entra en el juego con Impulse abierto
map-tie = Mostrarme en este mapa
map-tie-start = Inicia el juego
map-tie-look = Entra en el juego y mira alrededor una vez
map-tie-put = Arrástrame hasta donde estás
map-tie-told = ¿No es exacto? Arrastra el número. Luego aléjate
map-tie-walk = Aléjate de ahí
map-tie-walked = { $n } de { $far } m
map-tie-next = Suficiente. Arrástrame hasta donde estás ahora
map-tie-check = Este eres tú. ¿Desviado? Arrastra el marcador
map-tie-loose = Un punto está desviado. Arrastra su número adonde estabas
map-tie-mend = Corregir mi posición
map-untie = Dejar de mostrarme en este mapa
map-here = Estoy aquí
map-here-hint = Estás en este marcador: con un par de puntos así el mapa te muestra
map-link-title = Vincular un mapa
map-link-caption = ¿Cuál es el mapa de este juego?
map-link-empty = No hay mapas para ese nombre.
map-refresh = Actualizar
map-tour = Recorrido del mapa
map-data = Datos
map-download-media = Descargar multimedia de marcadores…
map-download-title = Multimedia de marcadores
map-download-region = Descargar esta región…
map-download-whole = Todo el mapa
map-download-pictures = Vistas previas y originales
map-download-videos = Videos
map-download-cached = En caché
map-download-missing = No disponibles: { $count }
map-download-budget = Disponible
map-download-estimate = Tamaño aprox.
map-download-unknown = Desconocido
map-download-rate = Velocidad
map-download-eta = Tiempo restante
map-download-parallel = Descargas simultáneas
map-download-volume = { $size } / ~{ $total }
map-download-speed = { $size }/s
map-download-seconds = ~{ $n } s
map-download-minutes = ~{ $n } min
map-download-hours = ~{ $n } h
map-download-empty = No queda multimedia por descargar
map-download-progress = Archivos: { $done } / { $total }
map-download-percent = { $percent }%
map-download-failed = No se pudieron descargar: { $count }
map-download-full = Se alcanzó el límite de descarga. Revisa el espacio de caché antes de reanudar.
map-download-hint = Mantén el mapa abierto. Puedes reanudar más tarde.
map-import-from = Importar desde { $source }
map-loading-tag = [ Cargando ]
map-loading = Cargando el mapa
map-loading-body = La primera vez que abres el mapa, sus marcadores y su fondo se guardan en el disco.
map-search = buscar por lugar, grupo o palabra
map-search-in = buscar aquí
map-search-key = Ctrl F
map-search-clear = Borrar la búsqueda
map-unfinished = El mapa aún está en desarrollo: puede que falten marcadores o que cambien de sitio.
map-view = Vista
map-view-everything = Todo
map-view-nothing = Nada
map-view-custom = Personalizado
map-view-count = { $view } ({ $count })
map-my-views = Mis vistas
map-view-save-current = Guardar vista actual…
map-view-rename = Renombrar
map-view-delete = Eliminar
map-view-changed = Has modificado esta vista
map-view-reset = Restablecer
map-view-update = Actualizar
map-view-save-new = Guardar como nueva…
map-view-show-only = Mostrar solo esto
map-view-show-all = Mostrar todo
map-view-save = Guardar vista
map-view-rename-title = Renombrar vista
map-view-name = Nombre
map-view-cancel = Cancelar
map-view-keeps = Qué guarda
map-view-groups = Grupos en el mapa
map-view-found = Filtro de encontrados
map-view-all = Todos
map-view-none = Ninguno
map-view-some = { $names } ({ $shown } de { $all })
map-view-kept = Se guarda por mapa, en este PC.
map-found = Encontrado
map-found-count = Encontrados
map-found-in = Encontrado · { $group }
map-found-percent = · { $percent }%
map-mark-found = Marcar como encontrado
map-mark-all-found = Marcar todo como encontrado
map-clear-found = Borrar encontrados
map-bulk-mark = ¿Marcar { $name } como encontrado?
map-bulk-clear = ¿Borrar las marcas de encontrado de { $name }?
map-results-groups = Grupos
map-results-list = Lugares
map-manage-groups = Mostrar grupos ocultos y vacíos
map-results-only = Mostrar solo grupos con coincidencias
map-unfound = Pendientes
map-back = Volver a todos los grupos
map-on-map = En el mapa
map-teleport = Teletransportar
map-teleportable-only = Solo con teletransporte
map-teleport-here = Teletransportar aquí
map-autofind = Automarcar encontrados
map-autofind-help = También cuenta la altura. Junto a un marcador sin altura conocida, quédate 2 segundos. Los tuyos van por tu cuenta
map-autofind-within = Distancia
map-teleport-height = Altura del teletransporte
map-teleport-height-hint = Se suma a la altura del teletransporte a los marcadores y puntos del mapa, en unidades del juego
map-pin-here = Marcar aquí
map-pin-shot = Marcar aquí con captura
map-pin-there = Marcar donde miras
map-pin-put = Colocar el marcador ahí
map-confirm-teleport = Confirmar teletransporte
map-delete-pin = Eliminar marcador
map-delete-pin-hint = Lo quita de Mis marcadores
map-confirm-delete = Confirmar eliminación
map-confirm-delete-hint = Pulsa otra vez para eliminarlo para siempre
map-add-pin = Añadir mi marcador aquí
map-my-pin = Mi marcador
map-my-pins = Mis marcadores
# Optional selector: $count
map-pin-name = Mi marcador { $number }
map-name-field = nombre del marcador
map-note-field = nota
map-no-pins = Haz clic derecho en el mapa para añadir un marcador.
map-group = Grupo
map-group-none = Sin grupo
map-group-pick = Elegir un grupo
map-group-search = Buscar un grupo
map-built-in = Integrados
map-my-map = Mi mapa
map-mine = Mío
map-group-new-in = Nuevo grupo en { $category }…
map-category-new = Nueva categoría…
map-group-new = Nuevo grupo
map-group-name = Nombre
map-group-category = Categoría
map-category-name = Nombre de la nueva categoría
map-group-color = Color
map-group-color-follows = El de la categoría
map-group-cancel = Cancelar
map-group-save = Guardar grupo
map-icon = Icono
map-icon-pick = Elegir un icono
map-icon-search = Buscar un icono
map-icon-default = Predeterminado
map-icon-upload = Subir…
map-my-icons = Mis iconos
map-my-icon = Mi icono
map-regions = Regiones
map-layer-regions = Regiones
# Optional selector: $count
map-places = { $count ->
    [one] { $places } lugar
   *[other] { $places } lugares
}
map-no-matches = Sin resultados. Prueba con un grupo o una palabra más corta.
map-empty-view = Ningún lugar coincide con esta vista.
map-show-more = Mostrar { $count } más
map-nearby = Cercanos
map-copy = Copiar
map-copied = Copiado
map-hide-group = Ocultar todo lo de { $group } en el mapa
map-hide-group-hint = Usa el ojo en Grupos para mostrar los grupos ocultos
map-this-pin = Este marcador
map-pin-hide = Ocultar este marcador
map-pin-hide-hint = Fuera del mapa y de los recuentos
map-pin-unhide = Mostrar este marcador
map-pin-unhide-hint = De vuelta en el mapa y en los recuentos
map-pin-copy = Crear mi propia copia
map-pin-copy-hint = Oculta el original y pone tu copia en su grupo
map-add-media = Añadir multimedia
map-media-remove = Quitar
map-hidden-pins = Marcadores ocultos
map-pin-drag = Alt + arrastrar lo mueve
map-video = Video
map-video-no-av1 = Windows necesita una extensión gratuita para reproducir video AV1
map-video-get-av1 = Obtener AV1 Video Extension
map-photo = Foto
map-layer-labels = Nombres de lugares
map-layer-clusters = Agrupar por cercanía
map-layer-mini-clusters = También en el minimapa
map-layer-rises = Alturas cercanas
map-axis-x = X
map-axis-y = Y
map-axis-z = Z
map-open = Abrir mapa
map-sidebar = Mostrar u ocultar barra lateral
map-media = Multimedia
map-follow = Seguir al jugador
map-zoom-in = Acercar
map-zoom-out = Alejar
map-layers = Capas
map-style = Estilo del mapa
map-show-on-map = Mostrar en el mapa
map-player = Jugador
map-player-accent = Color del tema
map-player-size = Tamaño
map-player-small = Pequeño
map-player-medium = Mediano
map-player-large = Grande
map-player-shape = Forma
map-player-crosshair = Mira
map-player-arrow = Flecha
map-player-dot = Punto
map-player-cone = Cono de dirección
map-player-cone-off = Off
map-player-cone-short = Corto
map-player-cone-long = Largo
map-more = Más
map-keys-game = Con el juego en primer plano
map-pin-off = Inicia el juego para marcar tu posición
map-follow-off = Inicia el juego para seguirlo
map-teleport-off = Inicia el juego para teletransportarte
map-teleport-no-height = El trainer aún no ha indicado tu altura
map-this-spot = Este punto
map-pin-name-new = Mi marcador { $number }
map-teleported = Teletransportado
map-pin-deleted = Marcador eliminado
map-imported = Importado
map-import-counts = Encontrados { $found } · marcadores nuevos { $added } · actualizados { $updated }
map-import-failed = No se pudo importar: { $why }
map-pack-export = Exportar pack…
map-pack-import = Importar pack…
map-pack-export-title = Exportar pack
map-pack-import-title = Importar pack
map-pack-name = Nombre
map-pack-author = Autor
map-pack-description = Descripción
map-pack-holds = Qué contiene
map-pack-counts = Marcadores { $pins } · grupos { $groups } · categorías { $categories } · ocultos { $hidden }
map-pack-size = Tamaño aprox.: { $size }
map-pack-with-progress = Con mi progreso
map-pack-with-views = Con mis vistas ({ $count })
map-pack-views = Vistas { $count }
map-pack-take-progress = Con su progreso (solo suma encontrados)
map-pack-save = Exportar…
map-pack-take = Importar
map-pack-restore = Restaurar
map-pack-cancel = Cancelar
map-pack-pick = Elegir un pack
map-pack-file = Pack de mapa
map-pack-saved = Pack exportado
map-pack-not-saved = No se pudo exportar: { $why }
map-pack-taken = Pack importado
map-pack-restored = Mi mapa restaurado
map-pack-unreadable = No es un pack válido o está dañado
map-pack-by = De { $author } · revisión { $revision }
map-pack-revision = Revisión { $revision }
map-pack-elsewhere = Este pack es para { $map }: abre ese mapa para importarlo.
map-pack-own = Tu propio mapa: Mi mapa volverá a esta versión.
map-pack-newer = Actualiza el que tienes (revisión { $revision }).
map-pack-older = Más antiguo que el que tienes (revisión { $revision }).
map-pack-same = Ya tienes esta revisión.
map-pack-remove = Quitar pack
map-pack-remove-again = Pulsa otra vez para quitarlo
map-pack-not-removed = No se pudo quitar: { $why }
map-pack-pin-copy-hint = Tuyo para editarlo; este se queda en su pack
map-pin-show-anyway = Mostrar igualmente
map-pin-show-anyway-hint = Vuelve al mapa aunque un pack lo oculte
map-pin-hidden-by = Oculto por { $who }
map-hidden-by-you = ti
map-actions = Acciones
map-group-new-here = Nuevo grupo aquí…
map-show-all = Mostrar todo
map-hide-all = Ocultar todo
map-group-show = Mostrar en el mapa
map-group-hide = Ocultar en el mapa
map-mark-unfound = Marcar como no encontrado
map-group-edit = Editar grupo…
map-group-edit-title = Editar grupo
map-group-delete = Eliminar grupo…
map-group-delete-title = Eliminar grupo
map-group-delete-ask = ¿Eliminar { $name }? Sus marcadores se quedan en Mis marcadores.
map-category-edit = Editar categoría…
map-category-new-title = Nueva categoría
map-category-edit-title = Editar categoría
map-category-save = Guardar categoría
map-category-delete = Eliminar categoría…
map-category-delete-title = Eliminar categoría
map-category-delete-ask = ¿Eliminar { $name } y sus grupos? Sus marcadores se quedan en Mis marcadores.
map-pin-delete = Eliminar marcador…
map-pin-delete-ask = ¿Eliminar { $name } para siempre?
map-delete = Eliminar
map-pack-turn-on = Activar
map-pack-turn-off = Desactivar
map-pack-remove-menu = Quitar pack…
map-pack-remove-ask = ¿Quitar { $name }? Se conservan tus marcas de encontrado en sus marcadores.
map-pack-remove-yes = Quitar
map-fold-all = Contraer todo
map-unfold-all = Expandir todo
map-new = Nuevo
map-list-which = Qué marcadores
map-list-all = Todos
map-list-from-packs = De packs
map-pack-details = Detalles…
map-pack-compare = Comparar en el mapa
map-compare-original = Original
map-compare-with-packs = Con packs
map-pack-changes = Qué cambia este pack
map-pack-added = Añadidos
map-pack-hidden = Ocultos
map-pack-replaced = Sustituidos por sus copias
map-pack-files = Archivos
map-pack-in-group = { $category } / { $group }
map-pack-groups-pins = { $groups ->
    [one] 1 grupo
   *[other] { $groups } grupos
} · { $pins ->
    [one] 1 marcador
   *[other] { $pins } marcadores
}
map-pack-pins = { $count ->
    [one] 1 marcador
   *[other] { $count } marcadores
}
map-pack-files-count = { $icons ->
    [one] 1 icono
   *[other] { $icons } iconos
} · { $media ->
    [one] 1 archivo multimedia
   *[other] { $media } archivos multimedia
}
map-with-key = { $name } ({ $key })
map-keys-map = En el mapa
map-find = Buscar
map-sidebar-key = Ctrl B
map-follow-key = F
map-found-key = M
map-teleport-key = T
map-media-turn = Cambiar multimedia
map-media-turn-key = Shift ← →
map-turn = Girar el mapa
map-turn-key = Q E · Ctrl o arrastrar con rueda
map-north = Norte arriba
map-north-key = N
map-route-track = Seguir
map-route-track-key = R
map-route-stop-tracking = Dejar de seguir
map-route-next = Siguiente pendiente
map-route-nearest = Seguir el pendiente más cercano
map-sort = Ordenar
map-sort-default = Predeterminado
map-sort-nearest = Más cercanos
map-route-stop = Parar
map-route-off = Inicia el juego para seguir.
map-route-waiting = Esperando tu posición
map-side-n = N
map-side-ne = NE
map-side-e = E
map-side-se = SE
map-side-s = S
map-side-sw = SO
map-side-w = O
map-side-nw = NO

## Overlay

overlay-dock-mods = Mods
overlay-dock-map = Mapa
overlay-dock-session = Sesión
overlay-dock-minimap = Minimapa
overlay-dock-nearby = Cercano
overlay-dock-toasts = Notificaciones
# overlay-dock-hide = { $dock }: hide
overlay-dock-full = Pantalla completa
overlay-dock-restore = Salir de pantalla completa
overlay-nearby-sample-name = Marcador de ejemplo
overlay-nearby-sample-group = Su grupo
overlay-nearby-sample-note = Aquí aparece la descripción del marcador, en dos líneas como máximo.
overlay-nearby-picture = Mostrar imagen
overlay-nearby-description = Mostrar descripción
overlay-nearby-hotkey = Mostrar atajos
overlay-nearby-hide-after = Ocultar aviso tras
overlay-nearby-never = Nunca
overlay-nearby-seconds = { $n } s
overlay-nearby-radius = Radio
overlay-nearby-metres = ~{ $n } m
overlay-minimap-tag = [ Minimapa ]
overlay-no-live-map = Sin seguimiento
overlay-no-live-map-hint = El minimapa sigue al jugador si el juego tiene mapa y el trainer activo puede detectar su posición.
overlay-ready = Overlay listo
overlay-ready-open = Pulsa para abrir
overlay-pin-saved = Marcador guardado
overlay-mod-changed = Mod modificado
world-focus = Marcador en la mira
# outdated, English now: Moving a pin
world-editing = Moviendo un marcador - teclas sueltas
world-found = Marcar encontrado
world-unfound = Desmarcar
world-track = Seguir
world-edit = Mover
world-left = Izquierda
world-right = Derecha
world-up = Subir
world-down = Bajar
world-far = Alejar
world-near = Acercar
world-fast = Más rápido
world-save = Guardar
world-confirm = Pulsa otra vez para eliminar
world-deleted = Marcador eliminado
world-retry = El mapa no está listo. Inténtalo de nuevo
world-found-help = marca como encontrado el marcador en la mira; otra vez para deshacer
world-track-help = sigue el marcador en la mira; otra vez para parar
world-travel-help = te lleva al marcador en la mira
world-edit-help = mueve un marcador tuyo sin abrir el mapa
world-on-map-help = abre el mapa del overlay en el marcador en la mira
world-side-help = 10 cm
world-height-help = 10 cm
world-depth-help = 10 cm en horizontal
world-fast-help = mantener para pasos de 1 m
world-save-help = guarda la nueva posición
world-cancel-help = deja el marcador donde estaba
world-delete-help = pulsa dos veces
world-sidebar-key = Ctrl P
world-off = Muestra los marcadores del mapa en el propio juego, cada uno con su nombre y distancia.
world-turn-on = Activar
world-show = Mostrar marcadores
world-show-help = muestra u oculta los marcadores en el juego
world-style = Aspecto
world-style-round = Redondo
world-style-flag = Bandera
world-style-icon = Icono
world-style-diamond = Rombo
world-solid = 3D
world-solid-medal = Medallón
world-solid-beacon = Baliza
world-solid-chevrons = Flechas
world-size = Tamaño
world-dynamic = Más pequeños con la distancia
world-grouping = Agrupar marcadores
world-walls = Detrás de paredes
world-walls-help = Cuánto se ve el marcador. Al 100% no se atenúa
world-menus = Ocultar en menús
world-density = Densidad
world-few = Pocos
world-normal = Normal
world-everything = Todo
world-shortcuts = Teclas en el marcador
world-game = Este juego
world-distant = Lejano
world-medium = Medio
world-tracked = Seguido
world-camp = Campamento
world-look = Ver en el juego
world-look-back = Volver al overlay
world-names = Etiquetas
world-names-sights = En la mira
world-names-near = Cercanos
world-names-all = Todos
world-brief = Solo distancia
world-keys-bar = Barra
world-keys-wheel = Rueda
world-wheel = Rueda de marcadores
world-wheel-help = mantén sobre un marcador, apunta a una acción y suelta
world-hold = Solo al mantener CTRL+SHIFT
world-moving = Moviendo { $name }
world-moved = { $along } m en horizontal, { $up } m en vertical
world-names-help = Cercanos es a menos de 20 m
world-level-help = Se muestran a tu misma altura
world-aim-help = Si tu personaje tapa el centro
world-behind-help = Auto la calcula si te quedas quieto y miras alrededor. Ajústala si tu flecha sale desviada
overlay-world = Marcadores en el mundo
overlay-world-radius = Radio
overlay-world-most = Marcadores a la vez
overlay-world-heightless = Marcadores sin altura
overlay-world-aim = Mirar sobre el centro
overlay-world-behind = Cámara detrás de ti
overlay-world-behind-auto = auto
overlay-world-behind-told = Cámara a { $n } m detrás de ti
overlay-world-find = Buscar de nuevo
overlay-world-needs = Cámara: necesita un trainer o un mapa que te muestre
overlay-world-waits = Cámara: esperando al juego
overlay-world-looks = Cámara: buscando
overlay-world-sees = Cámara: encontrada
overlay-world-unfound = Cámara no encontrada
overlay-world-off = Los marcadores en el mundo están desactivados
overlay-world-unfound-help = { $key } → Mapa → Marcadores en el mundo
overlay-world-turn = Mira alrededor unos segundos
overlay-world-found = Cámara encontrada
overlay-world-tie = Indica dónde estás
overlay-tie-far = Suficiente
overlay-world-aiming = { $key } cancela
overlay-world-nowhere = No hay nada que marcar ahí
overlay-world-inside = Necesita el modo de overlay En juego
overlay-world-no-depth = No funciona en este juego
overlay-mod-refused = No aplicado
overlay-collection-on = { $count ->
    [one] { $count } mod activo
   *[other] { $count } mods activos
}
overlay-toasts-show-for = Mostrar durante
overlay-toasts-sample-map = Mapa de ejemplo
overlay-toasts-sample-mod = Mod de ejemplo
overlay-mods-numbers = Mostrar números
overlay-mods-hotkeys = Mostrar atajos
overlay-mode = Modo
overlay-mode-hint = en juego, la superposición se dibuja dentro de la imagen del juego si el juego lo permite, y el juego conserva el foco
overlay-mode-over = Sobre el juego
overlay-mode-in-game = En juego
overlay-dll = Overlay en juego
overlay-dll-downloading = descargando...
overlay-dll-missing = se descarga la primera vez que un juego lo necesita
overlay-dll-failed = no descargado, { $why }
overlay-dll-downloaded = Overlay descargado
overlay-dll-updated = Overlay actualizado
overlay-dll-note = El antivirus puede avisar
overlay-unavailable = Overlay en juego no disponible
overlay-unavailable-body = Parece que el overlay en juego no está disponible para este juego con Proton. Usa en su lugar el panel remoto: desde tu teléfono o en el navegador del overlay de Steam (Shift+Tab).
overlay-other-gpu = Impulse y el juego usan GPU distintas. Para usar En juego, elige la GPU del juego para Impulse en la configuración de gráficos de Windows.
overlay-unavailable-off = Desactivar el overlay para este juego
overlay-unavailable-ok = OK
overlay-hotkey = Atajo
# outdated, English now: keyboard or mouse, only while the game is in front
overlay-hotkey-hint = combina una tecla con uno o más modificadores; elige un atajo que no usen otras apps o mods; solo funciona con el juego en primer plano
overlay-minimap-hotkey = Ver minimapa
overlay-minimap-hotkey-hint = muestra u oculta el minimapa; solo funciona con el juego en primer plano
overlay-zoom-in-hotkey = Acercar minimapa
overlay-zoom-in-hotkey-hint = acerca el minimapa; solo funciona con el juego en primer plano
overlay-zoom-out-hotkey = Alejar minimapa
overlay-zoom-out-hotkey-hint = aleja el minimapa; solo funciona con el juego en primer plano
overlay-mark-nearby-hotkey = Marcar cercano como encontrado
overlay-mark-nearby-hotkey-hint = marca como encontrado el marcador cercano
overlay-show-nearby-hotkey = Mostrar cercano en el mapa
overlay-show-nearby-hotkey-hint = abre el mapa del overlay en el marcador cercano
overlay-teleport-nearby-hotkey = Teletransportar a cercano
overlay-teleport-nearby-hotkey-hint = te lleva al marcador cercano si el trainer lo permite
overlay-teleport-back-hotkey = Teletransportar de vuelta
overlay-teleport-back-hotkey-hint = te devuelve adonde estabas antes del último teletransporte
overlay-track-next-hotkey = Seguir siguiente pendiente
overlay-track-next-hotkey-hint = sigue el marcador pendiente más cercano y pasa al siguiente cada vez que lo pulsas
overlay-dock-tracking = Seguimiento
overlay-tracking-sample = Pulsa Seguir en un marcador para mostrarlo aquí
overlay-teleported-back = Donde estabas
overlay-back = Volver
overlay-settings = Ajustes del overlay
overlay-heading-up = El minimapa gira contigo
overlay-minimap-nearby = Resaltar el marcador cercano
overlay-exclusive-title = Pantalla completa exclusiva
overlay-exclusive-body = En pantalla completa exclusiva, el overlay puede no aparecer y el juego puede minimizarse. El overlay funciona mejor en modo ventana sin bordes. Puedes activarlo en los ajustes de video del juego.
overlay-exclusive-chip = Pantalla completa exclusiva: usa ventana sin bordes
overlay-exclusive-skip = No volver a mostrar
overlay-exclusive-ok = OK
overlay-exclusive-ask-hint = preguntar cuando el overlay se abre sobre un juego en pantalla completa exclusiva.

## Settings

settings = Ajustes
settings-find = buscar ajustes
settings-find-none = Ningún ajuste coincide
settings-appearance = Apariencia
settings-sources = Fuentes
settings-overlay = Overlay
settings-hotkeys = Atajos
settings-app = App
settings-resources = Recursos
settings-sync = Sincronización
settings-plugins = Plugins
settings-about = Info
sources-account = Cuenta
sources-signed-in = Sesión iniciada
sources-signed-out = Sin iniciar sesión
sources-signed-out-hint = Los trainers y mapas la necesitan.
sources-signing-in = Iniciando sesión...
sources-sign-out = Cerrar sesión
sources-sign-out-failed = No se cerró la sesión, { $why }
sources-off-kept = Al desactivarlo, sus trainers desaparecen de todos los juegos. Lo que creaste con ellos se conserva.
sources-last-on = Al menos un motor debe seguir activo
sources-held = Para la sesión primero
accent = Color
accent-hint = resalta las selecciones y los controles activos
sidebar = Barra lateral
sidebar-hint = qué se muestra junto al nombre de cada juego
sidebar-number = Número
sidebar-thumbnail = Miniatura
badges = Insignias
badges-hint = Trainers de cada juego con dos motores activos
badges-text = Texto
badges-dots = Puntos
badges-hidden = Ocultas
panels = Paneles
panels-hint = coloca el mapa y la sesión encima de los mods o al lado
panels-top = Arriba
panels-side = Al lado
banner = Banner del juego
banner-hint = la imagen del juego detrás de su título
language = Idioma
language-hint = el idioma de la interfaz de Impulse
language-system = Sistema
language-option = { $name } ({ $percent }%)
language-override = Sobrescrito
language-folder = Abrir carpeta
language-folder-tip = Abre la carpeta locales con los archivos de traducción
language-export = Exportar
language-export-tip = Crea el archivo de este idioma para traducir lo que falta, sin sobrescribirlo
language-reload = Recargar
language-reload-tip = Recarga los archivos de traducción desde el disco
close-to-tray = Cerrar sin salir
close-to-tray-hint = al cerrar la ventana, Impulse se queda en la bandeja del sistema; usa ese icono para salir
hide-from-capture = Ocultar en capturas
hide-from-capture-hint = las capturas de pantalla, grabaciones y streams no muestran la ventana de Impulse
hide-from-capture-inside = solo oculta la ventana: el overlay en el juego se sigue capturando
proxy = Proxy
proxy-hint = para descargas, actualizaciones y Drive; vacío usa el del sistema
proxy-placeholder = host:puerto
proxy-refused = No es una dirección de proxy válida: se mantiene la anterior
folder-path = ruta de la carpeta
folder-select = Selecciona la carpeta
folder-choices = Carpetas encontradas
settings-sounds = Sonidos
sounds-toggle-on = Activado
sounds-toggle-on-hint = un tono ascendente al activar un mod
sounds-toggle-off = Desactivado
sounds-toggle-off-hint = un tono descendente al desactivar un mod
sounds-slider = Deslizadores
sounds-slider-hint = un tic por cada cambio de valor al arrastrar el control
sounds-number = Números
sounds-number-hint = un tic cuando cambia un valor
sounds-button = Botones
sounds-button-hint = un clic al activar un mod con botón
sounds-selection = Opciones
sounds-selection-hint = un tono al elegir otra opción
sounds-rejected = Mod no aplicado
sounds-rejected-hint = un tono cuando el trainer rechaza un cambio
sounds-listen = Escuchar
sounds-choose = Elegir otro sonido (WAV)
sounds-reset = Restaurar el sonido original
sounds-refused = no es un archivo WAV o pesa más de 1 MB
sounds-prompt = Elegir un archivo WAV

## Look

look-preset = Preajustes
look-preset-hint = carga o guarda una apariencia
look-preset-default = Predeterminado
look-preset-hud = Acid HUD
look-preset-web = Web
look-preset-winter = Año Nuevo
look-name = Nombre
look-save = Guardar
look-rename = Renombrar
look-delete = Eliminar
look-refused-name = Ponle un nombre
look-refused-full = Demasiadas apariencias guardadas: elimina una
look-refused-big = Demasiado grande para guardarlo
look-accent-auto = Auto
look-mode = Modo
look-mode-hint = oscuro o claro
look-mode-dark = Oscuro
look-mode-light = Claro
look-style = Estilo
look-style-hint = suave, o las mayúsculas y marcos de un HUD
look-style-soft = Suave
look-style-hud = HUD
look-surface = Superficie
look-surface-hint = cómo se muestran los paneles sobre la página
look-surface-flat = Plana
look-surface-subtle = Sutil
look-surface-glass = Cristal
look-stage = Fondo
look-stage-hint = lo que queda detrás de todo
look-stage-plain = Liso
look-stage-clean = Limpio
look-stage-noisy = Con grano
look-stage-grid = Cuadrícula
look-stage-image = Imagen
look-stage-video = Video
look-stage-snow = Nieve
look-media = Archivo
look-media-none = Sin archivo
look-media-choose = Elegir archivo
look-blur = Desenfoque
look-blur-hint = sobre la imagen, en px
look-fps = FPS máximos
look-fps-hint = fotogramas por segundo del video
look-dim = Oscurecer
look-dim-hint = cuánto lo cubre el color de la página
look-density = Densidad
look-density-hint = el espacio que ocupa cada control
look-density-compact = Compacta
look-density-comfortable = Cómoda
look-density-spacious = Amplia
look-motion = Movimiento
look-motion-hint = cuánto se anima la interfaz
look-motion-none = Ninguno
look-motion-reduced = Reducido
look-motion-full = Completo
look-speed = Velocidad de desplazamiento
look-speed-hint = cuánto avanza la rueda del ratón. 100% es el ajuste de Windows
look-smooth = Desplazamiento suave
look-smooth-hint = inercia de la rueda del ratón con movimiento Completo (0 = off)
look-theme = Tema
look-layout = Diseño
look-color = Color
look-details = Detalles
look-advanced = Avanzado
look-lightness = Luminosidad del acento
look-lightness-hint = lo claro que es el color elegido
look-chroma = Saturación del acento
look-chroma-hint = lo intenso que es
look-hue = Tono del acento
look-hue-hint = su posición en la rueda de color
look-contrast = Contraste
look-contrast-hint = cuánto destacan el texto y los bordes
look-ground = Fondo base
look-ground-hint = la luminosidad de la página
look-lift = Elevación
look-lift-hint = cuánto destacan los paneles sobre la página
look-pop-lift = Elevación emergente
look-pop-lift-hint = lo mismo para menús y diálogos
look-tint = Tinte
look-tint-hint = el tono del color en los grises
look-veil = Velo
look-veil-hint = su propio color sobre lo que hay detrás
look-frost = Esmerilado
look-frost-hint = el desenfoque detrás, en px
look-pop-veil = Velo emergente
look-pop-veil-hint = lo mismo para menús y diálogos
look-pop-frost = Esmerilado emergente
look-pop-frost-hint = y su desenfoque
look-lens = Lente
look-lens-hint = cuánto curva el borde lo que hay detrás
look-radius = Radio
look-radius-hint = cuánto se redondean las esquinas, en px
look-text = Tamaño del texto
look-text-hint = texto principal, en px
look-nose = Flecha
look-nose-hint = el menú emergente señala su origen
look-font = Fuente de la interfaz
look-mono = Fuente monoespaciada
look-font-default = Predeterminada
look-font-list = Fuentes instaladas
look-colors = Colores
look-colors-hint = #RRGGBB; déjalo vacío para derivarlo
look-color-page = Página
look-color-text = Texto
look-color-success = Éxito
look-color-warning = Aviso
look-color-danger = Peligro
look-color-info = Info
look-color-unset = Derivado
look-file = Archivo del tema
look-file-hint = la apariencia en formato JSON
look-copy = Copiar JSON
look-paste = Pegar JSON
look-reset = Restablecer

## Remote

remote = Panel remoto
remote-open = Panel remoto: controlar Impulse desde un teléfono
remote-switch = Acceso móvil
remote-hint = controla Impulse desde un teléfono conectado a esta red
remote-map-media = Compartir fotos del mapa
remote-map-media-hint = permite a los dispositivos vinculados ver fotos de marcadores personales y de packs
remote-address = Dirección
remote-address-hint = escanea el QR con la cámara del teléfono para vincularlo. El código es de un solo uso y cambia cada cinco minutos
remote-copy-link = copiar el enlace de vinculación
remote-failed = no hay una dirección de red disponible para el panel remoto
remote-network = Red
remote-network-hint = la red a la que está conectado el teléfono
remote-network-auto = Automática
remote-network-auto-on = Automática ({ $network })
remote-network-adapter = { $adapter } · { $address }
remote-network-lost = No está en este PC ahora
remote-network-lost-on = No está en este PC ahora: sirviendo en { $network }
remote-devices = Dispositivos
remote-devices-hint = teléfonos y navegadores vinculados. Si quitas uno, se desconecta al instante
remote-no-devices = aún no hay dispositivos
remote-device = dispositivo { $number }
# $client: the app or browser it paired through, by its own name (Chrome, Impulse).
remote-device-via = { $client } · dispositivo { $number }
remote-unknown-device = Navegador
remote-revoke = Quitar
remote-trust = HTTP sin cifrar: cualquiera en esta red puede ver el tráfico. Usa el panel solo en redes de confianza.
remote-blocked = El Firewall de Windows bloquea los teléfonos
remote-blocked-body = Permite Impulse en redes privadas: Windows pedirá permisos de administrador.
remote-allow = Permitir en el firewall
remote-allowing = Esperando a Windows
remote-allow-failed = No se pudo añadir la regla del firewall: consulta el log.
remote-public = Esta red es Pública
remote-public-body = Windows bloquea los teléfonos en una red Pública: cámbiala a Privada si confías en ella.
remote-network-settings = Configuración de red
remote-app = Impulse para Android
remote-app-body = Escanea el código y mantiene la pantalla encendida
remote-app-get = Descargar la app
remote-tips = Si el teléfono no se conecta
remote-tip-network = Conecta el teléfono a la misma red que este PC, sin datos móviles, Wi-Fi de invitados ni VPN.
remote-tip-firewall = El Firewall de Windows puede bloquear Impulse sin avisar, sobre todo en redes públicas. Configura la red como privada o permite el acceso a Impulse en Seguridad de Windows > Firewall y protección de red > Permitir una aplicación a través del firewall.
remote-tip-isolation = Algunos routers impiden que los dispositivos de la Wi-Fi se comuniquen (aislamiento de AP o de clientes). Desactiva esa opción o prueba con otra red.
remote-tip-tailscale = Con Tailscale en ambos dispositivos, elige su dirección en Red.
remote-note-changed = La lista cambió: inténtalo de nuevo.
remote-note-not-live = Inicia el juego primero.
remote-note-unsaved = El ajuste del mapa cambió, pero el PC no pudo guardarlo. Inténtalo de nuevo.
remote-note-busy = Hay otra sesión en marcha o el trainer aún no está listo.
remote-start-busy = Hay otra sesión en marcha.
remote-start-not-installed = No está instalado en este PC.
remote-start-no-trainer = El trainer aún no está cargado.
remote-start-not-running = Inicia primero el juego en el PC.
remote-run-ended = La sesión se detuvo: { $why }. Puede que los mods sigan activos hasta reiniciar el juego.

## Plugins

plugins-install = Instalar
plugins-install-hint = elige una carpeta o un .zip que contenga un manifest.json. Revisa los permisos antes de instalar.
# outdated, English now: Choose a folder
plugins-folder = Carpeta
# outdated, English now: Choose a .zip
plugins-zip = ZIP
plugins-pick-folder = Selecciona la carpeta del plugin
plugins-pick-zip = Selecciona el .zip del plugin
# plugins-safe = Plugins are off for this start
# plugins-access = Permissions
# plugins-items = Contributions
# plugins-upgrade = Made for another version of Impulse
# plugins-upgrade-hint = Install it again to get one that works here. Your settings stay.
# outdated, English now: No plugins yet
plugins-none = ningún plugin instalado
plugins-approve-title = ¿Instalar { $name } { $version }?
plugins-replaces = reemplaza la versión { $version }
plugins-hosts = Descarga de
plugins-links = Enlaces a
plugins-no-hosts = ninguno
plugins-new = Nuevo
# outdated, English now: Check the requested access. A plugin can send data it reads to the listed hosts. Install only plugins you trust.
plugins-sandbox = El sandbox limita el acceso a los sitios de la lista. Instala solo plugins de confianza.
plugins-approve = Aprobar
plugins-cancel = Cancelar
plugins-version = versión { $version } · ocupa { $size }
plugins-remove = Quitar
# plugins-storage = Saved data: { $size }. Disable the plugin to clear its data.
# plugins-clear-storage = Clear
# plugins-first = Move to front
plugins-value = valor
# plugins-progress = Progress
# A part and the plugin that adds it: "Try counter, from Boss timers".
# plugins-from = { $part }, from { $plugin }
# The head over what plugins add to a menu or a search.
# plugins-group = From plugins
# plugins-part-menu = { $part }: what adds it, move, turn off
# The head over a plugin's name: this part is added by it.
# plugins-part-by = Added by
# plugins-part-late = It did not answer in time
# plugins-part-failed = It ran into an error
# plugins-part-at = At { $time }.
# plugins-part-at-own = At { $time }. Impulse's own card can stand in.
# plugins-part-old = These numbers are from { $time }
# plugins-part-old-late = The last try to refresh them ran past its time.
# plugins-part-old-failed = The last try to refresh them failed.
# plugins-part-refused = { $plugin } could not do that now
# plugins-try-again = Try again
# plugins-use-own = Use Impulse's own
# plugins-see-why = See why
# plugins-turn-off = Turn off
# plugins-move-up = Move { $name } up
# plugins-move-down = Move { $name } down

## Resources

media-pictures = Imágenes
media-pictures-hint = imágenes de juegos y de marcadores
media-tiles = Fondos de mapa
media-tiles-hint = imágenes que forman el fondo de los mapas que has abierto
media-videos = Videos
media-videos-hint = videos de los marcadores
resources-reading = Calculando espacio...
resources-in-use = En uso
resources-in-use-hint = todo lo que Impulse guarda en este PC
resources-clear = Vaciar
resources-on-restart = Al reiniciar
resources-clears-on-restart = Se vacía al reiniciar
resources-clear-caches = Vaciar cachés
resources-clear-caches-hint = no borra los datos de la lista de abajo
resources-clear-all = Vaciar todo
resources-limit = Límite multimedia
resources-limit-hint = al superarlo, se borra lo que lleva más tiempo sin usarse
resources-limit-500m = 500 MB
resources-limit-1g = 1 GB
resources-limit-2g = 2 GB
resources-limit-5g = 5 GB
resources-limit-10g = 10 GB
resources-limit-none = Sin límite
resources-kept = Se conserva
resources-progress = Progreso del mapa
resources-progress-hint = tus marcadores y los que has marcado como encontrados
resources-synced = sincronizado
resources-hotkeys = Atajos
resources-hotkeys-hint = las combinaciones de teclas que has asignado
resources-logs = Logs
resources-logs-hint = hasta dos archivos, disponibles en el panel Log
resources-reset = Restablecer
resources-reset-title = Restablecer atajos
resources-reset-ask = Todas las teclas que asignaste volverán a las originales del trainer.
resources-data-folder = Carpeta de datos
resources-open = Abrir
resources-map-delete = Eliminar
resources-map-shown = En pantalla
resources-delete-title = ¿Eliminar los datos de este mapa?
resources-delete-ask = { $name }: se borrarán de este PC lo que encontraste, tus marcadores, grupos y packs.
resources-unused = Imágenes y clips sin usar
resources-unused-hint = ningún marcador apunta a ellos
resources-clean-up = Limpiar
resources-bytes = { $size } B
resources-kilobytes = { $size } KB
resources-megabytes = { $size } MB
resources-gigabytes = { $size } GB
resources-terabytes = { $size } TB
uninstall-title = Desinstalar Impulse
uninstall-hint = la app y todo lo que guarda en este PC
uninstall = Desinstalar
uninstall-body = Impulse se cierra y se elimina junto con todo lo que guarda en este PC. No se puede deshacer.
uninstall-data = Tus mapas, atajos, ajustes, inicios de sesión y descargas
uninstall-app = La app
uninstall-rule = Quitar la regla de firewall del panel remoto
uninstall-rule-hint = Windows te pedirá permiso.
uninstall-drive = Borrar la copia de Google Drive
uninstall-drive-hint = La sincronización también se detiene en tus otros PC. Lo que ya tienen se queda allí.
uninstall-stays = Tus juegos, sus partidas guardadas y Wand no se tocan.
uninstall-step-copy = Preparando...
uninstall-step-rule = Esperando a Windows...
uninstall-step-drive = Vaciando Google Drive...
uninstall-denied = Windows no deja que Impulse elimine su propio archivo. Inicia Impulse como administrador e inténtalo de nuevo.
uninstall-failed = Impulse no pudo iniciar su desinstalación. No se ha eliminado nada en este PC.
uninstall-rule-declined = La regla del firewall necesita tu permiso. Inténtalo de nuevo o desmárcala para dejarla.
uninstall-rule-failed = No se pudo quitar la regla del firewall. Desmárcala para dejarla.
uninstall-drive-failed = Google Drive no se vació del todo. Inténtalo de nuevo o desmárcalo para dejar lo que queda.
uninstall-in-use = Algo sigue usando un archivo de Impulse. Cierra los juegos que abriste con él y pulsa Reintentar. Cancelar deja el resto donde está.

## Log

log-title = Log
log-error = Error
log-warn = Warn
log-info = Info
log-debug = Debug
log-filter = filtrar el log
log-follow = Seguir
log-copy-all = Copiar todo
log-copy = Copiar { $count }
log-copied = Copiado
log-clear = Vaciar
log-folder = Carpeta
log-detail-empty = Haz clic en una fila para leer y seleccionar el texto completo

## About

about-version = Versión { $version }
about-tagline = Gratis y de código abierto
about-intro = Impulse lo desarrolla una sola persona en su tiempo libre. Es gratis y de código abierto. Una estrella, un reporte de error o un café lo mantienen vivo.
about-github = GitHub
about-github-hint = lee el código, sigue las versiones y deja una estrella para que más gente lo encuentre.
about-star = Estrella
about-discord = Discord
about-discord-hint = haz una pregunta, pide un juego o una función y charla con otros usuarios.
about-join = Unirse
about-bug = ¿Encontraste un error?
about-bug-hint = abre un issue con lo que pasó y lo que esperabas. El Log de la barra de estado ayuda.
about-report = Reportar
about-support = Apoyar Impulse
about-support-hint = es gratis y de código abierto; un café paga el tiempo que lleva cada actualización.
about-coffee = Invitar un café
about-contact = Contacto
about-contact-hint = para cualquier otra cosa o algo privado: { $address }
about-email = Correo

## Updates

update-title = Actualizaciones
update-state-idle = versión { $version }
update-state-current = tienes la última versión, { $version }
update-state-checking = buscando actualizaciones...
update-state-available = la versión { $version } está disponible
update-state-available-unreached = la versión { $version } está disponible, pero no se pudo acceder a la lista de versiones
update-state-downloading = descargando la { $version }...
update-state-ready = la { $version } está lista: reinicia Impulse para instalarla
update-state-permission = La { $version } está lista. Pulsa Reiniciar ahora y Windows te pedirá permiso para instalarla.
update-check-failed = no se pudo conectar con la lista de versiones
update-install-failed = no se pudo instalar la actualización
update-check = Comprobar
update-changelog = Cambios
update-channel = Canal de actualización
update-channel-hint = las versiones previas llegan antes y pueden ser inestables; volver a estable nunca instala una versión anterior
update-channel-stable = Estable
update-channel-pre = Versión previa
update-auto = Buscar actualizaciones
update-auto-hint = al iniciar y cada pocas horas; solo se pide la lista de versiones, no se envía nada sobre ti
update-title-available = Actualización disponible
update-title-new = Novedades de la { $version }
update-from-to = de la { $current } a la { $latest }
update-later = Más tarde
update-restart = Reiniciar ahora
update-close = Cerrar
update-busy = hay un trainer en marcha: la actualización se instala al cerrar Impulse
update-at-quit = la actualización se instala al salir de Impulse
update-no-notes = sin notas de la versión
update-chip-available = Actualizar { $version }
update-chip-downloading = Descargando...
update-ask-title = ¿Reiniciar para actualizar a { $version }?
update-ask = Si no, se instala al cerrar Impulse.
update-ask-permission = Solo un administrador puede cambiar la carpeta de Impulse, así que Windows te pedirá permiso. Mueve Impulse.exe a otra carpeta y las actualizaciones se instalarán solas.
update-changelog-hint = qué cambió en cada versión
update-open = Abrir

## Help

help = Ayuda
help-filter = buscar en la ayuda
help-tour = Recorrido
help-no-match = Sin resultados: pregunta en Discord
tour-next = Siguiente
tour-done = Listo
tour-back = Atrás
tour-skip = Saltar paso
tour-exit = Terminar recorrido
tour-missing = No está en pantalla: salta este paso o termina el recorrido.
tour-onboarding-title = Primeros pasos
tour-onboarding-keywords = empezar inicio básicos resumen dónde recorrido bienvenida
tour-onboarding-search = Busca aquí cualquier juego con trainer o pulsa Ctrl K desde cualquier parte.
tour-onboarding-search-own = Encuentra tus juegos aquí o pulsa Ctrl K desde cualquier parte.
tour-onboarding-add = ¿Falta un juego en la lista? Añádelo aquí con su ejecutable.
tour-onboarding-links = Únete a nuestro Discord para enterarte de las novedades, reporta errores en GitHub o apoya a Impulse haciéndote patrocinador.
tour-onboarding-log = ¿Algo falló? Aquí el log muestra el motivo. Adjúntalo cuando abras un issue.
tour-onboarding-hotkey = Haz clic en una tecla para asignarla. El icono del teclado abre más asignaciones.
tour-onboarding-hotkeys = Los atajos funcionan con el juego en marcha. Haz clic derecho en una tecla para ver opciones.
tour-onboarding-settings = Abre Ajustes para configurar el overlay, los atajos, los sonidos, el idioma y el aspecto de Impulse.
tour-onboarding-remote = Controla tus mods desde tu teléfono o desde el navegador del overlay de Steam.
tour-onboarding-help = ¿Atascado? Aquí tienes recorridos y respuestas, y también puedes abrirlos con F1.
tour-map-title = El mapa
tour-map-view = Elige aquí lo que muestra el mapa, o guarda tus filtros como una vista para volver a ellos con un clic. Los packs también pueden incluir sus propias vistas.
tour-map-menus = Haz clic derecho en una fila para mostrar solo ese grupo, marcar todos sus marcadores como encontrados o editar un grupo que creaste. Haz clic derecho en el mapa para añadir tu propio marcador o teletransportarte allí si el trainer lo permite.
tour-map-pins = Los marcadores del mapa pueden aparecer en el propio juego. Este botón abre sus ajustes, igual que Ctrl P.
tour-map-pins-on = Actívalos aquí. Después, este panel también mostrará su aspecto y distancia.
tour-map-layers = Cambia el estilo del mapa y elige qué muestra.
tour-map-more = Este menú guarda los marcadores en tu posición, los packs y los atajos del mapa. Ábrelo para seguir.
tour-map-pin-here = Con el juego en marcha, pon un marcador donde estás, con captura de pantalla si quieres. Ambos tienen atajos que también funcionan dentro del juego.
tour-map-packs = ¿El mapa está desactualizado o le faltan detalles? Un pack de otro jugador añade sus marcadores, oculta los que ya no están en el juego y mueve los que cambiaron de sitio. Importa uno aquí o exporta el tuyo para compartirlo. Puedes desactivar un pack cuando quieras, y tus propios marcadores se quedan tal cual.
tour-map-again = Puedes repetir este recorrido desde aquí cuando quieras.

## Wand

wand-store-maps = Mapas
wand-store-maps-hint = marcadores, regiones e iconos
wand-store-catalog = Catálogo
wand-store-catalog-hint = los juegos y el nombre de tu cuenta
wand-store-trainers = Trainers
wand-store-trainers-hint = listas de mods
wand-store-trainer-files = Archivos de trainer
wand-store-trainer-files-hint = DLL de los trainers descargadas del CDN
wand-store-browser = Navegador
wand-store-browser-hint = caché de WebView2
wand-engine = Trainers de Wand
wand-mod-broken = Este mod está marcado como roto para este trainer.
wand-engine-hint = Trainers del catálogo de Wand, ejecutados por su entorno. Necesita tu cuenta de Wand y sus componentes.
wand-engine-tag = Wand
wand-engine-about = Trainers del catálogo de Wand para miles de juegos, con notas de versión, comprobación de la compilación del juego y mapas con tu posición.
wand-engine-needs-account = tu cuenta de Wand
wand-engine-needs-parts = componentes de Wand, descargados al pulsar Descargar
wand-folder = Carpeta de Wand
wand-folder-hint = de aquí se cargan los archivos de los trainers
wand-folder-empty = esta carpeta no contiene trainers de Wand
wand-folder-unset = faltan los archivos de los trainers de Wand
wand-folder-real = Wand instalado
wand-folder-ours = Copia propia de Impulse
wand-part-files = Archivos de trainer
wand-part-files-site = O instala Wand desde su web
wand-part-files-about = Archivos de Wand que ejecutan los trainers, unos 70 MB
wand-part-files-real = Leídos del Wand instalado, que se actualiza solo
wand-part-files-ours = Guardados y actualizados por Impulse
wand-part-browser = WebView2 Runtime
wand-part-browser-about = Navegador de Microsoft para iniciar sesión, unos 300 MB
tables-name = Tablas de trucos
tables-kind = Tabla de Cheat Engine
tables-kind-about = Una tabla es un archivo .CT que comparten los jugadores. Tu propio Cheat Engine la ejecuta oculto; puede que no encaje con todas las versiones del juego.
tables-kind-off = Off restaura el código del juego, no los valores que escribió un mod
tables-engine = Tablas CE
tables-engine-hint = Tablas que importas o que aportan los plugins, ejecutadas ocultas por tu propio Cheat Engine. Requiere tener Cheat Engine instalado.
tables-engine-tag = CE
tables-engine-about = Tablas que comparten los jugadores (archivos .CT) para juegos que no cubre el catálogo o mejores trainers. Tu propio Cheat Engine las ejecuta ocultas.
tables-engine-needs-install = Cheat Engine, instalado por ti
tables-engine-needs-tables = tablas que descargues, o un plugin que las incluya
tables-folder = Carpeta de Cheat Engine
tables-folder-hint = desde donde se copia el Cheat Engine para las tablas
tables-folder-empty = no hay Cheat Engine en esta carpeta
tables-folder-ours = esta es la copia de Impulse, elige la instalación de Cheat Engine
tables-folder-old = Cheat Engine { $version } es demasiado antiguo, las tablas necesitan la { $oldest } o posterior
tables-part-about = ejecuta tablas de trucos, unos 90 MB
tables-part-site = Descárgalo desde la web de su creador
tables-read-failed = Cheat Engine no pudo leer esta tabla
tables-start-failed = Cheat Engine no se inició
tables-get-changed = el instalador descargado no es el de Cheat Engine que Impulse conoce
tables-get-unfinished = el instalador de Cheat Engine no terminó
tables-not-a-table = no es una tabla de Cheat Engine
tables-step-checked = Archivo comprobado
tables-step-checked-detail = { $count ->
    [one] una tabla de Cheat Engine, { $count } registro
   *[other] una tabla de Cheat Engine, { $count } registros
}
tables-step-copying = Copiando Cheat Engine para Impulse
tables-step-copying-detail = una vez, solo la primera vez
tables-step-reading = Leyendo la tabla
tables-step-reading-detail = aproximadamente un segundo
tables-taken = Este archivo ya es la tabla { $name }
tables-changed = Esta tabla cambió desde que se comprobó el archivo
tables-ce-closed = Cheat Engine se cerró
tables-set-refused = Puede que la tabla no encaje con esta versión del juego
tables-unreached = Aún sin alcanzar: sigue jugando e inténtalo de nuevo
tables-text-long = { $count ->
    [one] Máximo 1 carácter
   *[other] Máximo { $count } caracteres
}
tables-bytes-long = { $count ->
    [one] Máximo 1 byte
   *[other] Máximo { $count } bytes
}
tables-bytes-bad = Bytes hex, como 90 90 ??
tables-ungrouped = General
tables-freeze = Congelar
tables-unsupported-lua = Lua
tables-unsupported-other = otro tipo
tables-lua-about = { $count ->
    [one] Un registro de { $name } ejecuta Lua
   *[other] { $count } registros de { $name } ejecutan Lua
}. Lua puede hacer en este PC todo lo que puedes hacer tú. Confía en esta tabla solo si confías en su procedencia.
tables-lua-about-start = { $count ->
    [0] { $name } ejecuta Lua al iniciarse
    [one] { $name } ejecuta Lua al iniciarse, y también un registro
   *[other] { $name } ejecuta Lua al iniciarse, y también { $count } registros
}. Lua puede hacer en este PC todo lo que puedes hacer tú. Confía en esta tabla solo si confías en su procedencia.
tables-trust-changed = Esta tabla ha cambiado mientras tanto
wand-files-unsigned = un archivo descargado no está firmado por WeMod
wand-files-in-use = en uso, para el trainer primero
wand-browser-unfinished = el instalador de WebView2 no terminó
wand-category-challenge = Mods de desafío
wand-category-enemies = Enemigos
wand-category-game = Juego
wand-category-inventory = Inventario
wand-category-physics = Física
wand-category-player = Jugador
wand-category-stats = Stats
wand-category-teleport = Teletransporte
wand-category-vehicles = Vehículos
wand-category-weapons = Armas
wand-signed-out = tu sesión de Wand ha caducado: vuelve a iniciar sesión
wand-not-installed = no has iniciado sesión en Wand
wand-login-refused = correo, usuario o contraseña incorrectos
wand-login-unchecked = no se aceptó la verificación de seguridad, inténtalo de nuevo
wand-login-unfinished = no se completó la verificación de seguridad, inténtalo de nuevo
wand-form-google = Una cuenta creada con Google aún no tiene contraseña: restablécela para definir una.
wand-form-wine = O copia %APPDATA%\wemod desde un PC con Windows donde hayas iniciado sesión en Wand a ~/.local/share/impulse/Roaming/wemod y vuelve a abrir la app.
wand-probe-failed = la prueba de conexión con Wand también falló. Revisa tu conexión y la configuración de la VPN o del proxy
wand-probe-ok = la prueba de conexión con Wand funcionó, pero la solicitud a la API falló por un motivo desconocido
wand-proxy-missing = la carpeta de Wand no tiene GameLauncher.exe, actualiza Wand o indica su carpeta actual
wand-proxy-failed = no se pudo preparar el juego para iniciarlo sin su anticheat
wand-proxy-restart = el anticheat del juego está en ejecución: cierra el juego e inícialo con el trainer
wand-service-silent = El servicio de Wand no respondió, actualiza Wand o indica su carpeta actual
wand-service-blocked = Algo en este PC bloquea las conexiones locales. Revisa tu antivirus, VPN o AdGuard
wand-service-taken = Hay otro trainer todavía en ejecución en el juego: reinicia el juego e inténtalo de nuevo
wand-activate-unsupported = este trainer necesita la forma de carga propia de Wand, que aún no es compatible
wand-trainer-file-missing = archivo del trainer no encontrado (404): abre el juego de nuevo o ejecuta el trainer una vez en Wand

## Panel

panel-drawer-close = Cerrar
panel-enter-fullscreen = Entrar en pantalla completa
panel-exit-fullscreen = Salir de pantalla completa
panel-search-clear = Borrar la búsqueda
panel-link-open = En línea
panel-link-connecting = Conectando
panel-link-lost = Sin conexión
panel-connection-title = Conexión
panel-connection-pairing = Para vincular otro dispositivo, abre el panel remoto con el botón del teléfono en la barra de título de Impulse y escanea el QR desde ese dispositivo.
panel-connection-follows = El idioma y el tema siguen a Impulse.
panel-connection-address = PC
panel-connection-link = Enlace
panel-connection-since = Desde
panel-link-lost-body = Se perdió el enlace. Los mods esperan hasta que Impulse responda de nuevo.
panel-placeholder-refused = No se pudo vincular el dispositivo
panel-placeholder-refused-body = El código ya se usó, caducó o hubo demasiados intentos. Vuelve a escanear el QR en Impulse.
panel-placeholder-outdated = Recarga la página
panel-placeholder-outdated-body = Impulse se actualizó y el panel aún tiene la versión anterior.
panel-placeholder-reload = Recargar
panel-placeholder-offline = Sin conexión
panel-offline-step-1 = Abre Impulse en tu PC.
panel-offline-step-2 = Pulsa el botón del teléfono en la barra de título.
panel-offline-step-3 = Activa el acceso móvil y escanea el código QR.
panel-offline-step-4 = Mantén este dispositivo en la misma red.
panel-placeholder-connecting = Conectando con Impulse
panel-placeholder-pick = Elige un juego
panel-placeholder-pick-body = No hay ningún juego abierto. Abre la biblioteca y elige uno.
panel-placeholder-browse = Abrir la biblioteca
panel-library-title = Biblioteca
panel-library-count = { $count ->
    [one] { $count } juego
   *[other] { $count } juegos
}
panel-library-search = Buscar juegos
panel-library-playing = En juego
panel-library-favorites = Favoritos
panel-library-all = Todos los juegos
panel-library-live = Activo
panel-library-no-match = Ningún juego coincide con «{ $query }»
panel-library-empty = La biblioteca está vacía.
panel-game-start = Iniciar el juego y el trainer
panel-game-stop = Parar el trainer
panel-game-favorite = Añadir a favoritos
panel-game-unfavorite = Quitar de favoritos
panel-run-idle = Inactivo
panel-run-starting = Iniciando
panel-run-live = Trainer activo
panel-run-stopping = Parando
panel-run-failed = Error
panel-run-start = Iniciar
panel-run-attach = Conectar trainer
panel-run-stop = Parar
panel-session = Sesión
panel-session-on = { $on ->
    [one] { $on }/{ $toggles } activo
   *[other] { $on }/{ $toggles } activos
}
panel-sheet-none = Aún no hay trainer
panel-sheet-none-body = Aún no hay trainer para este juego. Impulse te lo indicará en la biblioteca en cuanto salga uno.
panel-sheet-pending = Cargando mods
panel-sheet-failed = Lista de mods no disponible
panel-sheet-search = Buscar mods
panel-sheet-start-first = Inicia el juego para usar los mods.
panel-sheet-no-match = Ningún mod coincide con «{ $query }»
panel-sheet-refused = { $count ->
    [one] 1 mod no se aplicó: puede que el trainer no encaje con esta versión del juego
   *[other] { $count } mods no se aplicaron: puede que el trainer no encaje con esta versión del juego
}
panel-sheet-refused-body = Aparecen marcados abajo para esta sesión.
panel-sheet-matches = { $count ->
    [one] { $count } resultado
   *[other] { $count } resultados
}
panel-section-mods = { $count ->
    [one] { $count } mod
   *[other] { $count } mods
}
panel-section-unsupported = { $count ->
    [one] { $count } no compatible: { $kinds }
   *[other] { $count } no compatibles: { $kinds }
}
panel-section-unsupported-found = { $count ->
    [one] { $count } no compatible
   *[other] { $count } no compatibles
}
panel-cheat-pin = Fijar { $name }
panel-cheat-unpin = Desfijar { $name }
panel-cheat-keys = Atajos: { $keys }
panel-cheat-collections = Colecciones: { $names }
panel-off = Off
panel-on = On
panel-cheat-waits = Activa { $name } primero
panel-cheat-unsupported = No compatible
panel-cheat-refused = No aplicado
panel-cheat-sent = Enviado: { $value }
panel-cheat-game = Juego: { $value }
panel-actions-reset = Reset
panel-collections-all = Todos
panel-collections-activate = Activar
panel-collections-off = Desactivar
panel-collections-empty = Aún no tiene mods
panel-reset-title = ¿Desactivar todos los mods?
panel-reset-body = Se desactivan todos los mods ahora. Tus fijados y colecciones se mantienen.
panel-cancel = Cancelar
panel-control-press = Activar
panel-control-apply = Aplicar
panel-control-add = Añadir
panel-control-choose = Elegir…
panel-control-send = Enviar
panel-control-value-placeholder = valor
panel-control-text-placeholder = texto
panel-control-bytes-placeholder = bytes hex
panel-control-staged = Sin aplicar
panel-control-value = { $name }: valor
panel-control-decrease = Reducir { $name }
panel-control-increase = Aumentar { $name }
panel-control-no-options = Sin opciones
panel-notes = Notas
panel-note-dismiss = Descartar
panel-scan = Escanear código QR
panel-map = Mapa
panel-map-loading = Cargando mapa
panel-map-failed = No se pudo cargar el mapa
panel-map-retry = Reintentar
panel-map-missing = Faltan partes del mapa
panel-map-browse = Lugares
panel-map-search = Buscar lugares y grupos
panel-map-search-in = Buscar en este grupo
panel-map-view = Vista
panel-map-view-count = { $view } ({ $count })
panel-map-built-in = Integradas
panel-map-my-views = Mis vistas
panel-map-everything = Todo
panel-map-nothing = Nada
panel-map-custom = Personalizado
panel-map-unlisted = Vista guardada
panel-map-changed = Modificada
panel-map-found = Encontrado
panel-map-unfound = Pendientes
panel-map-found-in = Encontrado · { $group }
panel-map-progress = { $done } / { $total } · { $percent }%
panel-map-on-map = En el mapa
panel-map-show-only = Mostrar solo esto
panel-map-teleportable = Solo con teletransporte
panel-map-my-pins = Mis marcadores
panel-map-pack-pins = Marcadores de packs
panel-map-manage = Mostrar grupos ocultos y vacíos
panel-map-matches = Mostrar solo grupos con coincidencias
panel-map-layers = Capas
panel-map-style = Estilo del mapa
panel-map-labels = Nombres de lugares
panel-map-regions = Regiones
panel-map-clusters = Agrupar por cercanía
panel-map-groups = Grupos
panel-map-empty = Ningún lugar coincide
panel-map-zoom-in = Acercar
panel-map-zoom-out = Alejar
panel-map-tilt = Inclinar
panel-map-fit = Restablecer vista
panel-map-card-failed = No se pudieron cargar los detalles
panel-map-photo = Foto
panel-map-photo-failed = No se pudo cargar esta foto
panel-map-mine = Mi marcador
panel-map-above = Sobre el suelo
panel-map-below = Bajo tierra
panel-map-stack = Lugares aquí
panel-map-next = Siguiente
panel-map-previous = Anterior
panel-map-track = Seguir
panel-map-stop = Parar
panel-map-follow = Seguir al jugador
panel-map-unfollow = Dejar de seguir
panel-map-teleport = Teletransportar
panel-map-teleport-confirm = ¿Teletransportar a { $name }?
panel-map-start = Trainer inactivo
panel-map-teleport-done = Teletransportado
panel-map-no-fix = Esperando la posición del jugador
panel-map-no-height = Altura del jugador no disponible
panel-map-refused = No se pudo realizar. Revisa el mapa en tu PC.

## Android app

android-pair-title = Vincular con tu PC
android-pair-body = En Impulse en tu PC, pulsa el botón del teléfono en la barra de título y escanea su código QR.
android-scan = Escanear código QR
android-scan-prompt = Apunta al código QR en Impulse
android-scan-wrong = No es un código QR de Impulse
android-connecting = Conectando con Impulse
android-unreachable-title = No se puede conectar con Impulse
android-unreachable-body = Comprueba que Impulse esté abierto con el acceso móvil activado y en la misma red.
android-retry = Reintentar
android-camera-off-title = Sin acceso a la cámara
android-camera-off-body = Permite el acceso a la cámara en los ajustes para escanear el código QR.
android-network-off-title = Sin acceso a la red local
android-network-off-body = Permite el acceso a dispositivos cercanos en los ajustes para conectar con tu PC.
android-settings = Abrir ajustes
android-webview-old-title = Actualiza Android System WebView
android-webview-old-body = Esta versión es demasiado antigua para mostrar el panel.
android-update = Actualizar
android-app-update = Hay una nueva versión de la app
android-app-update-failed = No se pudo actualizar
android-close = Cerrar

## SYNC
sync-title = Tus mapas en cada PC
sync-intro = Inicia sesión con Google una vez. Los marcadores encontrados y los que crees te siguen a cualquier PC con Impulse.
sync-connect = Conectar Google Drive
sync-reconnect = Reconectar
sync-waiting = Completa el inicio de sesión en tu navegador.
sync-open-again = Abrir navegador de nuevo
sync-cancel = Cancelar
sync-refused = No se conectó nada.
sync-not-connected = No se pudo iniciar sesión. Inténtalo de nuevo.
sync-unreachable = No se pudo conectar con Google Drive.
sync-note-folder = Solo la carpeta oculta de Impulse en tu Drive. El resto de tus archivos queda fuera de su alcance.
sync-note-newest = Gana el cambio más reciente, marcador por marcador. Sin preguntar.
sync-note-disconnect = Desconéctate cuando quieras. Lo sincronizado se queda en este PC.
sync-kept = Sincronizado
sync-kind-maps = Progreso del mapa y marcadores
sync-kind-maps-hint = marcadores encontrados, los tuyos, grupos e iconos
sync-kind-files = Imágenes y clips
sync-kind-files-hint = la multimedia de tus marcadores
sync-kind-keys = Atajos
sync-kind-keys-hint = las teclas de la app y de cada trainer
sync-connected = Google Drive, conectado
sync-disconnect = Desconectar
sync-state-synced = Sincronizado
sync-state-synced-now = Sincronizado ahora mismo
sync-state-synced-minutes = Sincronizado hace { $n } min
sync-state-synced-hours = Sincronizado hace { $n } h
sync-state-syncing = Sincronizando
sync-state-unchecked = Aún sin sincronizar
sync-state-offline = Sin conexión
sync-state-signed-out = Vuelve a iniciar sesión
sync-state-full = Google Drive está lleno
sync-state-failed = Falló la última sincronización
sync-about-synced = comprueba cada pocos minutos y cuando cambias algo
sync-about-manual = la sincronización automática está desactivada
sync-about-checking = comprobando Google Drive
sync-about-progress = mapa { $done } de { $of }
sync-about-files = imágenes y clips, { $done } de { $of }
sync-about-writing = guardando en Google Drive
sync-about-offline = los cambios esperan aquí hasta que vuelva la conexión
sync-about-offline-manual = pulsa Sincronizar ahora cuando vuelva la conexión
sync-about-failed = reintentando en unos minutos
sync-about-failed-manual = pulsa Sincronizar ahora para reintentar
sync-about-unchecked = pulsa Sincronizar ahora para enviar lo que cambió aquí
sync-about-pending = aún no se ha hecho la primera comprobación
sync-signed-out-title = Google ya no acepta la sesión guardada.
sync-signed-out-hint = No se pierde nada: los cambios esperan en este PC.
sync-full-title = Google Drive está lleno.
sync-full-hint = No se sincroniza nada hasta que haya espacio.
sync-files-full-hint = Las imágenes y clips esperan espacio libre. El progreso y los marcadores siguen sincronizándose.
sync-now = Sincronizar ahora
sync-in-drive = En Google Drive
sync-in-drive-hint = todo lo que Impulse guarda ahí
sync-in-drive-of = todo lo que Impulse guarda ahí, de tus { $size }
sync-auto = Sincronizar automáticamente
sync-auto-hint = al cambiar algo, al iniciar y cada pocos minutos
sync-stays = Se queda en cada PC: cámara y vista, instalaciones, ventana.
sync-privacy = Política de privacidad

## Table search

# your-tables-find = Find tables
# your-tables-get-finder = Get a plugin that finds them
# your-tables-none-hint = { $about } A plugin can look for one on the sites players use.
# discovery-hint = { $count ->
#     [one] The name goes to the site below, through { $plugin }. Nothing else does.
#    *[other] The name goes to the { $count } sites below, through { $plugin }. Nothing else does.
# }
# discovery-query = Name of the game
# discovery-col-table = Table
# discovery-col-version = For version
# discovery-col-date = Date
# discovery-col-site = Site
# discovery-site-found = { $count ->
#     [one] { $count } found
#    *[other] { $count } found
# }
# discovery-site-none = Nothing there
# discovery-site-wait = { $minutes ->
#     [one] Busy, again in { $minutes } minute
#    *[other] Busy, again in { $minutes } minutes
# }
# discovery-site-closed = Lets no programs in
# discovery-site-open = Open
# discovery-unchecked = Impulse does not check what a table does. Your Cheat Engine runs its scripts.
# discovery-add = Add
# discovery-added = Added
# discovery-in-library = { $file } is in your tables
# discovery-use = Use it for { $game }
# discovery-search = Search
# discovery-long = Sites often use a shorter name. Try { $name }, or import a file you have.
# discovery-loading = Looking for tables…
# discovery-downloading = Downloading table…
# discovery-empty = No site has a table under this name
# discovery-unavailable = Enable the tables engine to import a table.

# plugins-draft = Draft
# plugins-draft-hint = Runs a plugin from your folder and reloads it on every save, for this session only. You approve its access first.
# plugins-watch = Watch a folder
# plugins-digest = Digest
# plugins-watch-warning = Whoever can change this folder can run code with this access
# plugins-watch-approve = Approve and watch
# plugins-watching = Watching for this session: { $folder }
# plugins-watch-stop = Stop watching
# plugins-watch-review = Watching stopped: the draft asks for more
# plugins-watch-stopped = Watching stopped. Check the plugin and its folder before starting again.

# plugins-by = by { $author }
# plugins-adds = What it adds
# plugins-adds-dock = A dock in the overlay
# plugins-adds-panel = A panel on the game page
# plugins-adds-status = A line in the status bar
# plugins-adds-menu = An entry in a game's menu
# plugins-adds-command = A command in search
# plugins-adds-settings = A page of its own settings
# plugins-adds-looks = { $count ->
#     [one] A look in Appearance
#    *[other] { $count } looks in Appearance
# }
# plugins-adds-effects = Moving effects. They follow your Motion setting: still when reduced, off when none
# plugins-adds-maps = Maps for your games
# plugins-adds-pins = A pin style, on the map and in the game
# plugins-adds-pack = Cheat Engine tables that come with it
# plugins-adds-tables = A search for Cheat Engine tables, on the page of a game that has none
# plugins-adds-home = A full-screen home, in place of the library and the game page
# plugins-adds-session = The session view, in place of Impulse's own
# plugins-adds-found = What marks pins found, in place of Impulse's own
# plugins-adds-search = Results in search
# plugins-adds-background = Runs on a schedule
# plugins-adds-automation = Runs by itself
# plugins-approve-sub = by { $author }, from { $repo }. { $size }.
# plugins-trust = Install only plugins you trust.
# access-none = Asks for nothing
# access-sum-sees = Sees { $what }. It connects to nothing, so nothing leaves this PC.
# access-sum-sends = It can send your data out
# access-sum-sends-what = It reads { $what }, and it connects to { $hosts }. What it reads, it can send there.
# access-group-sends = It can send to { $host }
# access-group-changes = It changes
# access-group-sees = It sees
# access-group-connects = Connects to
# access-group-also = Also
# access-read-games = Your list of games: names, favorites, how many mods
# access-read-game = Which game is open
# access-read-run = Whether a game is running
# access-read-sheet = The open game's mods and collections
# access-read-values = The values you set in mods
# access-read-map = Which map is open and how much is found
# access-read-player = Where you are in the game, while a map shows it
# access-read-settings = Two settings: the banner and the trainer filter
# access-sees-games = Sees your list of games: names, favorites, how many mods
# access-sees-game = Sees which game is open
# access-sees-run = Sees whether a game is running
# access-sees-sheet = Sees the open game's mods and collections
# access-sees-values = Sees the values you set in mods
# access-sees-map = Sees which map is open and how much is found
# access-sees-player = Sees where you are in the game, while a map shows it
# access-sees-settings = Sees two settings: the banner and the trainer filter
# access-write-favorite = Adds and removes favorites
# access-write-selection = Opens a game's page, leaves a full-screen home and looks for games again
# access-write-collection = Turns collections on and off in a running game
# access-write-value = Changes mods in a running game
# access-write-found = Marks pins as found
# access-write-setting = Changes those two settings
# access-run = Starts games you press
# access-event-pin = Acts when a pin is found
# access-background = Runs on a schedule while Impulse is open
# access-storage = Keeps up to { $size } of its own data
# access-hosts = Connects to { $hosts }
# access-links = Opens links to { $hosts } in your browser
# plugins-update-title = Update { $name }?
# plugins-update-sub = from { $old } to { $new }, by { $author }, from { $repo }. { $size }.
# plugins-update-more = It asks for more: now it can send your data out
# plugins-group-new = New access
# plugins-group-before = As before
# plugins-group-parts = Parts
# plugins-gone = Gone
# plugins-update-keep = Keep { $version }
# plugins-update-approve = Approve and update
# plugins-watch-title = Watch { $name } for this session?
# plugins-watch-private = Impulse reloads what is saved there without asking again. Use a private folder, not a shared or synced one.
# access-table = Sees the game name you search for
# access-query = Sees what you search for
# access-found = Sees pins while you play to mark them as found
# access-search-out = Searching sends the game name you type to the sites below. It sees nothing else of yours.
# access-sum-empty = Asks for nothing. It reads nothing and connects to nothing.
# access-sum-changes = { $what }. It connects to nothing.
# access-sum-both = { $what }. It also sees { $reads }. It connects to nothing.
# access-event-live = Acts when mods go live
# access-event-end = Acts when a session ends
# plugins-trust-site = Install it only if you trust the author and the site.
# plugins-no-author = Author not named
# plugins-watch-foot = If its access changes, watching stops and asks.
# plugins-update-foot = { $version } stays as it is if you leave it.
# plugins-what-changed = What changed
# plugins-local = This PC
# plugins-path = Folder
# plugins-item = { $place }: { $title }

# plugins-kind-all = All
# plugins-kind-themes = Themes
# plugins-kind-interface = Interface
# plugins-kind-maps = Maps
# plugins-kind-tables = Tables
# plugins-kind-automation = Automation
# plugins-kind-pins = Pin styles
# plugins-kind-tools = Tools
# plugins-place-home = Home
# plugins-place-session = Session
# plugins-place-found = Found pins
# plugins-place-page = On the game page
# plugins-place-overlay = In the overlay
# plugins-place-status = In the status bar
# plugins-place-menu = Game menu
# plugins-place-command = Commands
# plugins-place-background = Schedule
# plugins-place-search = Search
# plugins-place-settings = Settings

# plugins-browse = Browse plugins
# plugins-search = search by name, author or text
# plugins-count = { $count ->
#         [one] One plugin
#        *[other] { $count } plugins
#     }
# plugins-count-of = { $shown } of { $count }
# plugins-sort-name = By name
# plugins-sort-new = Newest first
# plugins-kind-more = More { $count }
# plugins-repo-all = All repositories
# plugins-works-here = Works here
# plugins-none-match = Nothing matches { $query }
# plugins-none-match-hint = { $count ->
#         [one] One repository was searched.
#        *[other] { $count } repositories were searched.
#     } A plugin from elsewhere can be added by its link.
# plugins-offline-copy = Offline. This is the copy from { $when }.
# plugins-repo-stale = { $name } did not answer. Its copy is from { $when }.
# plugins-no-description = No description
# plugins-no-readme = The author wrote no description
# plugins-not-stated = Not stated
# plugins-about = About
# plugins-changes = { $count ->
#     [0] Changes
#    *[other] Changes { $count }
#     }
# plugins-settings = Settings
# plugins-size = Size
# plugins-license = License
# plugins-source = Source
# plugins-support = Author
# plugins-can = What it can do
# plugins-looks = Looks / { $count }
# plugins-needs-app = Needs Impulse { $version }, this is { $current }
# plugins-needs-app-older = Version { $version } of this plugin still works here.
# plugins-withdrawn = { $repo } withdrew { $version } on { $date }
# plugins-withdrawn-reason = Its reason: { $reason }. Impulse turned it off here.
# plugins-two-repos = Two repositories have it
# plugins-follow = Use this one
# plugins-followed = Followed
# plugins-download-progress = { $done } of { $size }
# plugins-next-theme = Installed. Its look is not on yet
# plugins-next-place = Installed. Impulse's own { $place } is still in place
# plugins-next-tables = { $name } works now
# plugins-use = Use it
# plugins-show-where = Show me where
# plugins-not-now = Not now
# plugins-fail-network = Nothing was downloaded
# plugins-fail-hash = The file is not the one the repository listed
# plugins-fail-manifest = Its manifest has a mistake
# plugins-report = Report to copy
# plugins-tab-installed = Installed
# plugins-tab-places = Places
# plugins-tab-repos = Repositories
# plugins-tab-authors = For authors
# plugins-add = Add
# plugins-update = Update
# plugins-count-themes = { $count ->
#         [one] One theme
#        *[other] { $count } themes
#     }
# plugins-looking = Looking at what is there
# plugins-looking-hint = Impulse reads the list from { $host }. Nothing about you is sent.
# plugins-reading = Reading { $name }
# plugins-open = Open
# plugins-off = Turn off
# plugins-older = Install { $version }
# plugins-needs = Needs { $version }
# plugins-not-linux = Not on Linux
# plugins-not-windows = Not on Windows
# plugins-withdrawn-label = Withdrawn
# plugins-stale = Its repository did not answer
# plugins-offline = No connection
# plugins-offline-detail = Installed plugins work as they are. New ones and updates wait for the network.
# plugins-empty-catalog = No plugins in these repositories
# plugins-clear-search = Clear the search
# plugins-by-link = Add by link
# plugins-grid-back = All themes
# plugins-percent = { $count } %
# plugins-away = { $host } did not answer.
# plugins-interrupted = The download stopped at { $done }. Nothing was installed.
# plugins-no-space = No room on drive { $drive }
# plugins-space = It needs { $needed }, { $free } is free.
# plugins-bad-file = Impulse threw it away. Nothing was installed. The author may have replaced it a moment ago.
# plugins-again = Read the repository again
# plugins-failed = The plugin was not installed
# plugins-notes = The same settings are in Settings, Plugins, { $name }.
# plugins-yours = Yours
# plugins-next-fill = One thing to fill in before it works
# plugins-came-from = Comes from
# plugins-from-installed = { $from }, installed { $installed }
# plugins-from-checked = { $from }, installed { $installed }, checked { $checked }
# plugins-other-hint = Using the other one installs its copy of this plugin. You approve it first, and keep your settings.
# plugins-none-here = Nothing here works on this PC
# plugins-details = Details
# plugins-nothing-read = No repository answered
# plugins-next-use = Use in place of Impulse's own
# plugins-no-date = Date not stated
# plugins-support-link = Support
# plugins-no-readme-hint = What it adds and what it can do is shown above.

# plugins-own = Impulse's own
# plugins-repo-skipped = { $count ->
#         [one] One entry cannot be read
#        *[other] { $count } entries cannot be read
#     }
# plugins-repo-line-skipped = { $line }. { $count ->
#         [one] One entry cannot be read:
#        *[other] { $count } entries cannot be read:
#     }
# plugins-repo-why = see why
# plugins-file-at = { $file }, line { $line }, column { $column }
# plugins-field = { $field } is not a field.
# plugins-field-hint = { $field } is not a field. Did you mean { $near }?

# plugins-trying = Trying { $name }
# plugins-trying-hint = Yours comes back unless you keep this one
# plugins-try-keep = Keep
# plugins-try-back = Back to { $look }
# look-in-use = In use
# look-yours = Yours
# look-more = More themes
# look-effects = Its effects move with Motion, now { $motion }. Reduced keeps them still, None takes them away.
# look-by-impulse = Impulse
# look-browse = In Browse

# plugins-none-hint = A plugin adds to Impulse or takes the place of a part of it: a look, a home, maps, a search for tables. You see what it can do before it is installed.
# plugins-add-file = Add from a link or a file
# plugins-updates = { $count ->
#         [one] One update
#        *[other] { $count } updates
#     }
# plugins-updates-ask = { $count ->
#         [one] One asks for more access
#        *[other] { $count } ask for more access
#     }
# plugins-check = Check now
# plugins-checked = Checked { $when }
# plugins-update-all = Update all
# plugins-review = Review
# plugins-out = { $version } is out. Nothing new in access
# plugins-out-asks = { $version } is out and asks for more access
# plugins-updating = { $count ->
#         [one] Updating one plugin
#        *[other] Updating { $count } plugins
#     }
# plugins-updated = { $count } updated
# plugins-updated-row = Updated to { $version } just now
# plugins-whats-new = What's new
# plugins-on-not-in-place = On, but Impulse's own { $place } is in place
# plugins-one-at-a-time = One at a time
# plugins-one-hint = Turning one on turns the other off
# plugins-order = Order
# plugins-approved-on = You approved this on { $date }
# plugins-saved = Saved data
# plugins-clear-off = Turn it off to clear
# plugins-files = Files
# plugins-open-folder = Open the folder
# plugins-other-repos = Other repositories
# plugins-remove-title = Remove { $name }?
# plugins-remove-body = Its files go from this PC, { $size }.
# plugins-remove-keep = Keep its settings and saved data
# plugins-remove-keep-hint = { $size }. They are there if you install it again.
# plugins-stopped = Stopped after { $count } failures in a row, { $when }
# plugins-stopped-title = It stopped after { $count } failures in a row
# plugins-turn-on-again = Turn on again
# plugins-write-author = Write to the author
# plugins-changed = Its files are not the ones you approved
# plugins-reinstall = Install { $version } again
# plugins-safe-title = This start runs without plugins
# plugins-safe-hint = The last start did not finish. { $name } was starting when Impulse closed, so it may be the reason.
# plugins-safe-rest = Turn { $name } off, start the rest
# plugins-safe-all = Start all
# plugins-waits = Waits for the next start
# plugins-offline-hint = Installed plugins work. Last checked { $when }.
# plugins-on-pc = On this PC
# plugins-page = Its page
# plugins-part-position = { $place }, { $position } of { $count }
# plugins-no-update = Up to date
# plugins-always = Always
# plugins-see = See plugins
# plugins-no-start = The last start did not finish. You can start the plugins again here.
# plugins-save-first = It asks what to do with its settings and saved data
# plugins-faults = What failed
# plugins-disabled = Not running
# plugins-copy = Copy
# plugins-offline-label = Offline
# plugins-moving = position
# plugins-mods = Mods
# plugins-more-menu = More actions
# plugins-update-wait = Waiting to update
# plugins-home-help = The library and the game page
# plugins-session-help = The card beside the map
# plugins-found-help = What counts as found while you play
# plugins-page-help = Under the map, left to right
# plugins-overlay-help = Top right, downwards
# plugins-status-help = After the state
# plugins-checked-never = Not checked yet
# plugins-on-off = { $name }: on or off

# plugins-add-title = Add a plugin or a repository
# plugins-add-link = Link
# plugins-add-placeholder = owner/name, a GitHub link or an index.json
# plugins-add-look = Look
# plugins-add-looking = Looking at { $host }
# plugins-add-hint = Impulse looks what is there and tells you before it adds anything.
# plugins-add-local = From this PC
# plugins-drop = or drop one on the window
# plugins-drop-now = Drop to add { $file }
# plugins-found-repo = { $name }, a repository
# plugins-found-trust = Whoever runs it decides what it offers. Each plugin still asks you before it is installed.
# plugins-add-repo = Add repository
# plugins-found-one = One plugin, not a repository. Impulse looks at this address for its updates.
# plugins-see-page = See its page
# plugins-found-none = Nothing for Impulse there
# plugins-found-none-hint = The address answers, but it has no index.json and no manifest.json.
# plugins-not-address = This is not an address. Try owner/name, a GitHub link or the address of an index.json.
# plugins-repo-line = { $count ->
#         [one] One plugin
#        *[other] { $count } plugins
#     }, read { $when }
# plugins-repo-silent = Did not answer since { $date }. { $count ->
#         [one] One plugin in the last copy
#        *[other] { $count } plugins in the last copy
#     }
# plugins-repo-moved = It moved to { $address }
# plugins-repo-remove = Remove { $name }?
# plugins-repo-remove-body = { $count ->
#         [one] One plugin from it is installed. It stays and works, and gets no more updates.
#        *[other] { $count } plugins from it are installed. They stay and work, and get no more updates.
#     }
# plugins-direct = Plugins followed by their own address
# plugins-reloaded = Reloaded at { $time }, in { $ms } ms
# plugins-not-loaded = This save did not load: { $count ->
#         [one] one mistake
#        *[other] { $count } mistakes
#     }
# plugins-not-loaded-hint = The save from { $time } keeps running. Impulse tries again on the next save.
# plugins-log = Log
# plugins-check-folder = Check a plugin
# plugins-guide = The author's guide
# plugins-drop-detail = You see what it can do before it is installed.
# plugins-repo-add = Add a repository
# plugins-repo-add-hint = A link to it is enough
# plugins-repo-intro = A repository is a list of plugins at an address. Whoever runs it decides what it offers. Impulse reads it when it checks for updates, and keeps the last copy for when it cannot.
# plugins-repo-known = This repository is already on the list.
# plugins-repo-reread = Read again
# plugins-repo-move = Follow the new address
# plugins-repo-problem = { $entry }, line { $line }: { $why }
# plugins-repo-unread = Not read yet
# plugins-start-rest = Start the rest
# plugins-watch-access = Access you approved
# plugins-guide-hint = The parts a plugin can add, the widgets, six small examples
# plugins-publish-hint = A GitHub repository with an index.json is a repository of plugins. The guide has the file.
# plugins-check-hint = Reads the manifest and says what is wrong. Runs nothing.
# plugins-ok = Nothing to fix
# plugins-show-how = Show me how
# plugins-log-all = All
# plugins-log-warnings = Warnings
# plugins-log-errors = Errors
# plugins-log-clear = Clear
# plugins-level-info = info
# plugins-level-warn = warn
# plugins-level-error = error
# plugins-reloads = Reloads
# plugins-slowest = Slowest draw
# plugins-problems = Problems
# plugins-stay = Stay stopped
# plugins-resume = Review and go on
# plugins-browse-search = Search the repositories you have
# plugins-install-file = Install this file
# plugins-install-local = Impulse does not check for updates to a plugin from a file or folder.

# plugins-publish = Publish
# plugins-slow = { $part }, { $ms } ms of { $max }
# plugins-log-empty = No messages
# plugins-watch-ended = Stopped at { $time }

# plugins-find-copy = From the repository
# plugins-file-listed = The repositories also list a plugin with this ID. Install from there to get updates. The files may differ.
# plugins-not-installed = No changes were made.

# plugins-check-app = Check for app updates
# plugins-see-space = See what takes space
# plugins-my-draft = It is my draft
# plugins-source-stale = You see the copy from { $when }. Installing needs the site back.
# plugins-failed-update = { $version } was not installed. Your version still works.
# plugins-page-missing = This plugin is no longer listed.
# plugins-looks-short = { $count } looks
# plugins-was-starting = Was starting when Impulse closed
# plugins-next-dock = Its dock is in the overlay
# plugins-next-dock-hint = It shows over a running game, in the top right corner.
# plugins-next-panel = Its panel is on the game page
# plugins-next-panel-hint = It shows under the map, for the games it knows.
# plugins-next-status = Its line is in the status bar
# plugins-next-status-hint = It shows at the bottom, after the state.
# plugins-next-settings = Its page is in Settings
# plugins-next-settings-hint = It has a tab of its own there.
# plugins-next-maps = { $count ->
#         [one] One of your games has a map now
#        *[other] { $count } of your games have a map now
#     }
# plugins-next-map-open = Open the map of { $game }
# plugins-next-save = Save and start
# plugins-place-it = Place it
# plugins-where-empty = It has nothing to show there now.


# your-tables-change-failed = The table list could not be changed.
# your-tables-save-failed = The table list could not be saved. The changes are here until you close Impulse.
# your-tables-moved = { $count ->
#     [one] Moved one table
#    *[other] Moved { $count } tables
# }
# your-tables-held = { $name }: stop the running trainer first.
# your-tables-removed = { $name } removed from this game
# your-tables-use-many = { $name } is used now, the others wait in the game's list
# your-tables-reading = Reading
# your-tables-mods-imported = { $mods }, { $when }
# your-tables-mods-code = { $mods }, code { $code }
# your-tables-find-more = Choose from your tables
# discovery-site-unavailable = Unavailable
# discovery-site-searching = Searching…
# discovery-site-until = Busy until { $time }
# discovery-not-table = Not a table
# discovery-games = { $count ->
#     [one] One game
#    *[other] { $count } games
# }

# discovery-by = by { $author }
# discovery-not-said = Not said
# discovery-keep = Keep looking
# discovery-open-page = Open its page
# discovery-short = Search for { $name }
# discovery-dropped = A table you find in the browser can be dropped on this window.
# discovery-runs = Cheat Engine will run it with the game, hidden.
# discovery-pending = Searching, { $count } so far
# discovery-next = More files
# discovery-too-long = This name is too long. Try a shorter name.
# discovery-no-site = Nothing for this game
# discovery-stopped = Stopped
# your-tables-clear = Clear
# your-tables-actions = Actions for { $name }
# your-tables-description = Mods: { $mods }. Code: { $code }. Used by: { $usage }.
# your-tables-in-group = in { $group }
# your-tables-out-of = { $count } of { $total }
# your-tables-delete-linked = { $used ->
#     [one] One of them serves
#    *[other] { $used } of them serve
#     } { $count ->
#     [one] one game
#    *[other] { $count } games
#     }: { $games }.
# your-tables-not-changed = Not changed: { $why }
# your-tables-choose-game = Choose a game
# your-tables-in-progress = { $file }: { $stage }
# your-tables-loading = Reading { $file }…
# your-tables-deleting = Deleting tables…
# your-tables-delete-unused = None of them serve a game now.
# plugins-next-find = Find tables for a game
# plugins-see-approved = See what it could do
# plugins-turned-off = Turned off
# access-data-game = the open game
# access-data-games = your list of games
# access-data-run = session activity
# access-data-sheet = mods and collections
# access-data-values = your mod values
# access-data-map = map progress
# access-data-player = your position in the game
# access-data-settings = banner and trainer filter settings
# access-data-pins = pin activity
# access-data-table = the game name you search for
# access-data-query = your searches
# plugins-next-finder-hint = Type a game's name in the finder to look for tables.
# plugins-numbered = { $name } / { $count }
# plugins-in-place = In place
# plugins-waiting-network = { $version } is known, and waits for the network
# plugins-awaiting-review = { $name } waits for your review
# plugins-no-connections = Connects to nothing
# plugins-changed-detail = { $count } of { $total } files changed on this PC. Impulse does not run them. Your settings stay.
# plugins-watch-kept = The save from { $time } keeps running until you decide or close Impulse.
# plugins-load-failed-at = Not loaded at { $time }
# plugins-read-again = Look again
# plugins-group-removed = Access no longer requested
# plugins-new-parts = New parts
# plugins-watch-changed = Watching stopped: the draft changed
# plugins-watch-id = The draft has a different plugin ID.
