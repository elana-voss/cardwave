### Las palabras de la interfaz en español: la biblioteca, la tarjeta y los lorebooks; traducidas de en.library.ftl,
### con la lista de palabras de es.ftl. `$many` llega en plural masculino o femenino: sin adjetivo que concuerde.

## sort-filter (library/sort-filter.ts)

sort-filter-apply = Aplicar
sort-filter-clear-all = Quitar todo
sort-filter-sort-by = Ordenar por
sort-filter-find-a-tag = Buscar una etiqueta
sort-filter-tags = Etiquetas
sort-filter-tags-every = Se muestran los personajes con todas las etiquetas que elijas.
sort-filter-no-tags-to-choose = No hay etiquetas para elegir.

## card-block (card/card-block.ts)

card-untitled = Sin título
card-user-stand-in = Visitante
card-block-keep = Conservar
card-block-undo = Deshacer
card-block-show-all = Mostrar todo
card-block-restore-this-version = Restaurar esta versión
card-block-now = Ahora
card-block-no-earlier-versions-yet = Aún no hay versiones anteriores.

## card-box (card/card-box.ts)

card-box-chat-moved-to-trash = Chat movido a la Papelera.
card-box-move-chat-to-trash = Mover el chat a la Papelera
card-box-move-to-trash = Mover a la Papelera
card-box-remove-from-this-card = Quitar de este personaje
card-box-this-characters-own = { " " }· propio de este personaje
card-box-copy-to-library = Copiar a la biblioteca

## card-expressions (card/card-expressions.ts)

card-expressions-add-expressions = Añadir expresiones
card-expressions-expressions-removed-from-this = Expresiones quitadas de este personaje.

## card-figure (card/card-figure.ts)

card-figure-add-a-3d-figure = Añadir una figura 3D
card-figure-3d-figure-removed-from = Figura 3D quitada de este personaje.
card-figure-for = Se usa para
card-figure-a-3d-figure-is = Una figura 3D es un archivo .vrm, .glb o .fbx.

## card-languages (card/card-languages.ts)

card-languages-translate-the-card = Traducir el personaje
card-languages-translate = Traducir
card-languages-its-lorebook-too = También su lorebook
card-languages-choose-a-language = Elige un idioma.

## card-modes (card/card-modes.ts)

card-modes-all-modes = Todos los modos
card-modes-a-text-for-each = Un texto para cada modo
card-modes-mode = Modo
card-modes-the-texts-below-are = Los textos de abajo son los que usa este modo.
card-modes-a-mode-needs-a = Un modo necesita un nombre.
card-modes-default = { " " }· predeterminado
card-modes-first-default = Rol
card-modes-make-default = Hacer predeterminado
card-modes-add-mode = Añadir una forma de chatear
card-modes-modes = Modos
card-modes-a-chat-starts-in = Un modo es otra forma de comportarse de este personaje, con sus propios textos. Un chat empieza en el modo predeterminado y cambia solo según avanza la historia.

## card-page (card/card-page.ts)

card-page-card-info = Información de la tarjeta

## card-picture (card/card-picture.ts)

card-picture-card-picture = Imagen del personaje
card-picture-card-picture-click-to = Imagen del personaje: haz clic para elegir una imagen o suelta una aquí
card-picture-card-picture-tap-to = Imagen del personaje: toca para elegir una imagen
card-picture-make-a-picture = Crear una imagen
card-picture-name-first = Primero ponle nombre al personaje
card-picture-earlier-pictures = Imágenes anteriores
card-picture-click-or-drop-a = Haz clic para elegir una imagen o suelta una aquí
card-picture-tap-to-choose = Toca para elegir una imagen
card-picture-drop-to-use-this = Suelta para usar esta imagen
card-picture-set-up-an-image = Configura primero un modelo de imágenes, en{ " " }
card-picture-settings-models = Ajustes › Modelos
card-picture-previous-picture = Imagen anterior
card-picture-next-picture = Imagen siguiente
card-picture-use-this-picture = Usar esta imagen
card-picture-make-another-picture = Volver a dibujar con estas palabras
card-picture-write-the-description-again = Que la IA describa la imagen de nuevo
card-picture-what-the-picture-shows = Lo que muestra la imagen
card-picture-making-a-picture = Creando una imagen…
card-picture-the-picture-made = La imagen nueva
card-picture-reading-the-card = Leyendo la tarjeta…
card-picture-no-answer = Tu proveedor no respondió en 30 segundos. Pulsa «Que la IA describa la imagen de nuevo» para preguntar otra vez.
card-picture-no-earlier-pictures = No hay imágenes anteriores.

## card-texts (card/card-texts.ts)

card-texts-add-greeting = Añadir un primer mensaje
card-texts-greeting-deleted-earlier-versions = Primer mensaje eliminado. Sus versiones anteriores (el reloj) pueden recuperarlo.
card-texts-first-message = Primer mensaje
card-texts-delete-this-greeting = Eliminar este primer mensaje
card-texts-start-with-this-greeting = Empezar un chat con este mensaje
card-texts-talkativeness = Locuacidad
card-texts-talkativeness-in-percent-from = Locuacidad, en porcentaje, de 0 a 100
card-texts-creator-notes = Notas del creador

## card-tools (card/card-tools.ts)

card-tools-the-card-has-no = El personaje no tiene texto que cambiar.
card-tools-no-changes = Sin cambios.
card-tools-ai-tools-for-the = Herramientas de IA para el personaje

## held-dialog (card/held-dialog.ts)

held-dialog-from-a-file = Desde un archivo…
held-dialog-from-files = Desde archivos…

## add-character (library/add-character.ts)

add-character-add-a-character = Añadir un personaje
add-character-archived = Archivados
add-character-search-characters = Buscar personajes
add-character-name-or-tag = Nombre o etiqueta
add-character-name-tag-or-about = Nombre, etiqueta o de qué trata
add-character-holds-no-character = Este archivo no contiene ningún personaje con quien chatear (puede ser un lorebook).
add-character-add-to-the-chat = Añadir a un chat de grupo
add-character-in-the-new-chat = En este chat
add-character-start-chat = Empezar chat

## card-folder (library/card-folder.ts)

card-folder-change-the-cards-folder = Cambiar la carpeta de tarjetas
card-folder-c-users-you-cards =
    { $system ->
        [linux] /home/tu-nombre/Tarjetas
       *[other] C:\Users\tu-nombre\Tarjetas
    }
card-folder-its-card-files-and =
    Sus tarjetas, y las de sus subcarpetas, se importan a tu biblioteca, y también las que pongas en ella más adelante. { $system ->
        [linux] Para obtener la ruta de una carpeta en Linux, ábrela en tu gestor de archivos y pulsa Ctrl+L: la ruta aparece, lista para copiar.
       *[other] Para obtener la ruta de una carpeta en Windows, haz clic derecho sobre ella en el Explorador y elige Copiar como ruta de acceso.
    }
card-folder-use = Usar esta carpeta

## importing (library/importing.ts)

importing-imported = Importación
importing-html-title = ¿Quitar el HTML?
importing-html-cards = { $count ->
    [one] Una tarjeta que importaste contiene HTML.
    [many] { $count } de las tarjetas que importaste contienen HTML.
   *[other] { $count } de las tarjetas que importaste contienen HTML.
}
importing-html-kept = Al quitarlo se eliminan las etiquetas y los comentarios y se conservan sus palabras. La versión anterior de la tarjeta conserva el HTML.
importing-html-remove = Quitar el HTML
importing-html-keep = Conservar
importing-html-failed = No se pudo quitar el HTML de: { $cards }. { $reason }
importing-importing-cards = Importando tarjetas

## library-actions (library/library-actions.ts)

library-actions-add-document = Añadir un documento
library-actions-add-document-sub = La IA lo lee en los chats con este personaje
library-actions-favourite = Favorito
library-actions-unarchive = Desarchivar
library-actions-archive = Archivar
library-actions-in-trash = { " " }· en la Papelera
library-actions-import-lorebooks-in-the = Importar lorebooks a la biblioteca…
library-actions-add-lorebook = Añadir un lorebook
library-actions-add-lorebook-sub = Datos del mundo que la IA consulta mientras chatea
library-actions-export = Exportar
library-actions-export-card = Exportar como archivo de tarjeta

## play-as (card/play-as.ts)

play-as = Jugar como este personaje
play-as-done = “{ $name }” es ahora una de tus personas.

## list-screen (library/list-screen.ts)

list-screen-all = Todo
list-screen-all-but-archived = Todo menos lo archivado
list-screen-favourites = Favoritos
list-screen-show = Mostrar

## persona-form (library/persona-form.ts)

persona-form-none-yet = Aún no hay ninguno.
persona-form-remove-from-this-persona = Quitar de esta persona
persona-form-used-in-every-chat = Datos que la IA consulta mientras chateas como esta persona, además de los lorebooks de los personajes.
persona-form-add-picture = Añadir imagen
persona-form-description = Descripción
persona-form-description-hint = Lo que los personajes saben de ti: aspecto, edad, cómo hablas

## lore-own (card/lore-own.ts)

lore-own-copied-to-the-library = Copiado a la biblioteca.
lore-own-moved-to-the-library = Movido a la biblioteca.
lore-own-move-to-library = Mover a la biblioteca

## lore-tools (lorebook/lore-tools.ts)

lore-tools-ai-tools-for-the = Herramientas de IA para el lorebook
lore-tools-into-which-language = ¿A qué idioma?
lore-tools-every-entry-has-keywords = Todas las entradas tienen palabras clave.
lore-tools-no-entry-has-words = Ninguna entrada tiene palabras que cambiar.
lore-tools-ai-change = Propuesto por la IA
lore-tools-keywords = Palabras clave:{ " " }
lore-tools-secondary-keywords = Palabras clave secundarias:{ " " }

## lorebook-dialog (lorebook/lorebook-dialog.ts)

lorebook-dialog-messages-searched = Mensajes revisados
lorebook-dialog-how-many-of-the = Cuántos de los mensajes más recientes se revisan en busca de palabras clave. Déjalo vacío para 4.
lorebook-dialog-token-limit = Límite de tokens
lorebook-dialog-the-most-tokens-its = Los tokens que pueden ocupar sus entradas como máximo. Déjalo vacío para no poner límite.
lorebook-dialog-use-in-every-chat = Usar en todos los chats
lorebook-dialog-every-chat-with-a = Todos los chats con un personaje lo usan, además de los lorebooks propios del personaje. Un chat aún puede desactivarlo.

## lorebook-entry (lorebook/lorebook-entry.ts)

lorebook-entry-keywords = Palabras clave
lorebook-entry-always = Siempre
lorebook-entry-by-meaning = Por significado
lorebook-entry-keywords-said = Palabras clave: { $keywords }
lorebook-entry-this-lorebook-has-no = Este lorebook aún no tiene entradas.
lorebook-entry-this-lorebook-has-no-2 = Este lorebook no tiene esa entrada.
lorebook-entry-used-when = Se usa cuando
lorebook-entry-entry-name = Nombre de la entrada
lorebook-entry-name-the-entry = Ponle nombre a la entrada
lorebook-entry-delete-entry = Borrar entrada
lorebook-entry-entry-menu = Menú de la entrada
lorebook-lorebook-menu = Menú del lorebook
lorebook-entry-content = Contenido
lorebook-entry-entry-added = Entrada añadida.
lorebook-entry-the-entry-is-kept = Ponle nombre y luego escribe lo que la IA debe saber. Se guarda en cuanto tiene nombre; déjala vacía para no crear ninguna.
lorebook-entry-how-many-messages-before = 0: después del mensaje más reciente. 4: cuatro mensajes atrás.
lorebook-entry-position = Dónde lo lee la IA
lorebook-entry-secondary-count = Cómo cuentan las palabras clave secundarias
lorebook-entry-a-keyword-alone-is = Entonces una palabra clave sola no basta: las palabras clave secundarias también deben aparecer, según lo elegido arriba.
lorebook-entry-order = Orden
lorebook-entry-entries-with-a-higher = Las entradas con un número más alto van después en lo que lee la IA, y por eso pesan más.
lorebook-entry-chance = Probabilidad (%)
lorebook-entry-the-chance-that-the = La probabilidad de que la entrada se use cuando corresponde.
lorebook-entry-how-many-of-the = Cuántos de los mensajes más recientes se revisan en busca de las palabras clave. Déjalo vacío para usar el valor del lorebook.
lorebook-entry-more-settings = Más ajustes

## character (views/character.ts)

character-showcase = Escaparate
character-details = Detalles
character-facts = Datos
character-fields = Campos
character-show-fields = Mostrar los campos
character-hide-fields = Ocultar los campos
character-tag = Etiqueta
character-remove-tag = Quitar la etiqueta {$tag}
character-add-tag = Añadir etiqueta
character-tags-more = +{ $count } más
character-new-chat-needs = Escribe un nombre y un primer mensaje para empezar un chat
character-saved = Guardado
character-name-in-the-chat = Nombre en el chat
character-name-line = Nombre en el chat: { $name }
character-name = quien da nombre al título
character-creator = Creador
character-add-creator = Añadir creador
character-modes = Modos…
character-add-mode = Añadir una forma de chatear…
character-add-mode-sub = Otros textos para otro tipo de chat, como una historia
character-translate = Traducir…
character-translate-card = Traducir el personaje…
character-discard-card = Descartar personaje
character-card-menu = Menú del personaje
character-title = Título
character-click-to-edit = Haz clic para editar
character-name-the-card = Ponle nombre al personaje
character-summary = Resumen de una línea para la biblioteca
character-this-card-is-in = Este personaje está en la Papelera.{ " " }
character-more-texts = Más textos
card-new-help = O deja que la IA te ayude
card-new-generate-sub = Elige algunos rasgos; la IA escribe el personaje, su historia y el primer mensaje.
card-new-together-sub = Responde unas preguntas sobre lo que quieres; la IA escribe el personaje a partir de ellas.
character-describing = La IA está describiendo al personaje…

## library (views/library.ts)

library-list = Lista
library-gallery = Galería
library-discovery = Descubrir
library-by-need = Por necesidad
library-posters = Pósteres
library-i-need = Necesito…
library-need-hint = Elige una o varias. Se muestran los personajes con cualquiera de ellas.
library-need-clear = Borrar
library-need-sorts = “Por necesidad” ordena los personajes según lo bien que encajan.
library-need-none = La IA lee tus personajes para ordenarlos según lo que puedas necesitar. Aparecen aquí cuando termina.
library-need-reading = La IA está leyendo tus personajes · { $read } de { $of }
library-date-added = Fecha de incorporación
library-last-chat = Último chat
library-chatted = Chat: { $when }
library-continue-chat = Seguir el chat

## lorebook (views/lorebook.ts)

lorebook-lorebook-settings = Ajustes del lorebook
lorebook-entry = Entrada
lorebook-entries = Entradas
lorebook-new-entry = Nueva entrada
lorebook-find-an-entry = Buscar una entrada
lorebook-on = En uso
lorebook-this-cards-own = · propio de este personaje
lorebook-use-this-entry = Usar esta entrada

## lorebooks (views/lorebooks.ts)

lorebooks-name-description-or-entry = Nombre, descripción o entrada
lorebooks-in-every-chat = En todos los chats

## personas (views/personas.ts)

personas-name-or-description = Buscar una persona
personas-new-chats-start-without = Los chats nuevos empiezan sin persona.
personas-remove-as-default = Quitar como predeterminada
personas-set-as-default = Establecer como predeterminada

## card-box (card/card-box.ts)

card-box-expressions = Expresiones
card-box-3d-figure = Figura 3D
card-box-none-the-companion-shows = Aún ninguna · la figura propia de Cardwave representa al personaje
card-box-expressions-none = Aún ninguna · el chat muestra la imagen del personaje
card-box-this-cards-chats = Chats de este personaje
card-pictures = Imágenes de los chats
card-pictures-all-chats = Todos los chats
card-pictures-from = De { $chat }
card-pictures-picture-from = Imagen de { $chat }, { $when }
card-pictures-newer = Imagen más nueva
card-pictures-older = Imagen más antigua
card-pictures-show-all = Mostrar todas las imágenes

## importing (library/importing.ts)

importing-why = ¿Por qué?
importing-prompts-done = { $failed ->
    [0] { $count } prompts importados
   *[other] { $count } prompts: { $imported } importados, { $failed } fallidos
}

## lorebook-entry (lorebook/lorebook-entry.ts)

lorebook-entry-add-a-keyword = Añade una palabra clave y pulsa Intro
lorebook-entry-by-meaning-used-when = Por significado: se usa cuando el chat trata de lo mismo, aunque no aparezcan las palabras clave. Necesita el modelo de búsqueda (Ajustes › Modelos); sin él deciden las palabras clave.
lorebook-entry-secondary-keywords = Palabras clave secundarias
lorebook-entry-known-by = Lo saben
lorebook-entry-not-known-by = No lo saben
lorebook-entry-known-by-hint = Déjalo vacío para todos.
lorebook-entry-add-a-character = Añade un personaje
lorebook-entry-not-in-your-library = No está en tu biblioteca
lorebook-entry-also-by-tag = También por etiqueta: { $tags }
lorebook-entry-where-the-ai-reads = Dónde lee la IA la entrada: con los textos propios del personaje, o entre los mensajes del chat.
lorebook-entry-case-sensitive = Respetar mayúsculas y minúsculas
lorebook-entry-whole-words = Solo palabras completas

## character (views/character.ts)

character-example-dialogue = Diálogo de ejemplo

## lorebooks (views/lorebooks.ts)

lorebooks-search-lorebooks = Buscar lorebooks
lorebooks-couldnt-load = No se pudieron cargar tus lorebooks.

## personas (views/personas.ts)

personas-search-personas = Buscar personas
personas-couldnt-load = No se pudieron cargar tus personas.

## list-screen, what an empty list says (library/list-screen.ts)

list-screen-none-match = No hay { $many }{ $having } que coincidan con “{ $q }”.
list-screen-no-favorites-having = No hay favoritos{ $having }.
list-screen-no-favorites = Aún no hay favoritos.
list-screen-none-archived = No hay { $many }{ $having } en Archivados.
list-screen-all-archived = Tus { $many }{ $having } están en Archivados.
list-screen-none-having = No hay { $many }{ $having }.
list-screen-last-seen = { $about }: { $at }
list-screen-chats = chats
list-screen-lorebooks = lorebooks
list-screen-personas = personas
list-screen-prompts = prompts

sort-filter-sort-and-filter = Ordenar y filtrar
sort-filter-sort = Ordenar
sort-filter-tags-chosen = { $count ->
    [one] 1 etiqueta elegida
    [many] { $count } etiquetas elegidas
   *[other] { $count } etiquetas elegidas
}
sort-filter-by = por { $order }
sort-filter-name-chosen = { $name }: { $chosen }
sort-filter-no-tags-match = Ninguna etiqueta coincide con “{ $typed }”.

card-folder-none = Archivos de tarjetas de una carpeta y sus subcarpetas, importados a tu biblioteca

library-actions-document-added = “{ $name }” añadido a { $to }.
library-actions-kind-pdf = PDF
library-actions-kind-word = Word
library-actions-kind-markdown = Markdown
library-actions-kind-text = Texto
library-actions-done-archived = “{ $title }” archivado: está en Mostrar › Archivados.
library-actions-done-unarchived = “{ $title }” desarchivado.
library-actions-done-trashed = “{ $title }” movido a la Papelera.
library-actions-exported = { $what } exportado.
library-actions-exported-to = { $what } exportado a { $folder }.
library-actions-exported-alone = { $what } exportado solo con { $alone }: un archivo de tarjeta contiene un único personaje.
library-actions-exported-to-alone = { $what } exportado a { $folder } solo con { $alone }: un archivo de tarjeta contiene un único personaje.
library-actions-quoted = “{ $name }”

## The library's characters (views/library.ts)

library-with-tags = { " " }con { $count ->
    [one] la etiqueta
    [many] las etiquetas
   *[other] las etiquetas
} { $named }
library-characters = personajes
library-with-needs = { " " }para las necesidades que elegiste
library-no-cards = Aún no hay personajes. Crea uno o importa una tarjeta de personaje (un archivo PNG o JSON de una web de tarjetas o de otra app de chat).
library-couldnt-load = No se pudieron cargar tus personajes.
library-as = como { $names }

## add-character (library/add-character.ts)

add-character-the-library-has-no = La biblioteca aún no tiene personajes.
add-character-in-this-chat = En este chat
add-character-added = Añadido
add-character-add-to-the-chat-2 = Añadir a { $title } a un chat de grupo
add-character-chat-with = Chatear con { $title }
add-character-add = Añadir a { $title }
add-character-remove = Quitar a { $name }
add-character-with = Chatear con
add-character-change = Cambiar

## importing (library/importing.ts)

importing-importing = Importando { $some }
importing-imported-2 = Importación completada: { $some }{ $lost }
importing-of = { $imported } de { $count }{ $lost }
importing-brings-a-lorebook = Trae un lorebook: { $name }
importing-in-the-library-as = En la biblioteca como “{ $made }”
importing-importing-2 = Importando…
importing-the-lorebook-is-in = El lorebook está en la biblioteca como “{ $copy }”.
importing-looking-for-card-files = Buscando archivos de tarjetas…
importing-importing-3 = Importando { $cards }
importing-imported-3 = Importación completada: { $cards }{ $had }{ $lost }
importing-failed = { " " }· { $failed } con error
importing-failed-2 = { " " }· { $count } con error
importing-already-in-the-library = { " " }· { $skipped } ya en la biblioteca
importing-some = { $kind ->
    [card] { $count ->
        [0] Ninguna tarjeta
        [one] 1 tarjeta
        [many] { $count } tarjetas
       *[other] { $count } tarjetas
    }
    [lorebook] { $count ->
        [0] Ningún lorebook
        [one] 1 lorebook
        [many] { $count } lorebooks
       *[other] { $count } lorebooks
    }
    [prompt] { $count ->
        [0] Ningún prompt
        [one] 1 prompt
        [many] { $count } prompts
       *[other] { $count } prompts
    }
   *[file] { $count ->
        [0] Ningún archivo
        [one] 1 archivo
        [many] { $count } archivos
       *[other] { $count } archivos
    }
}
importing-one = “{ $title }” importado.
importing-open = Abrir
importing-one-with-lorebook = “{ $title }” importado. Trae el lorebook “{ $name }”.
importing-done-of = { $done } de { $found }{ $lost }

## personas (views/personas.ts)

personas-no-personas-yet-a = Aún no hay personas. Una persona es quien eres en un chat: un nombre y una descripción.
personas-added = “{ $name }” añadida.
personas-new-chats-start-as = Los chats nuevos empiezan como “{ $name }”.

## persona-form (library/persona-form.ts)

persona-form-remove-from-this-persona-2 = Quitar { $name } de esta persona

## character (views/character.ts)

character-edited = editado { $day }
character-continue-chat = Continuar el chat
character-rating-sfw = Para todos
character-rating-suggestive = Sugerente
character-rating-nsfw = Para adultos
character-rating-nsfw-extreme = Para adultos, extremo
character-by-2 = de { $creator }
character-tokens = { $count ->
    [one] { $shown } token
    [many] { $shown } tokens
   *[other] { $shown } tokens
}

## card-page (card/card-page.ts)

card-page-scenario = Escenario
card-page-instructions-for-the-ai = Instrucciones para la IA
card-page-instructions-after-the-chat = Instrucciones finales
card-page-the-description = quién es el personaje: aspecto, pasado, situación
card-page-the-personality = cómo piensa, habla y actúa el personaje
card-page-the-scenario = dónde y cuándo empieza el chat
card-page-example-dialogue = unas líneas que muestran cómo habla el personaje
card-page-the-system-prompt = instrucciones que la IA sigue en cada chat
card-page-instructions-after-the-chat-2 = instrucciones que la IA lee tras los últimos mensajes

## card-box (card/card-box.ts)

card-box-show-all = Mostrar los { $count }: { $key }
card-box-chat-ago = { " " }· { $ago }
card-box-copied-to-the-library = Copiado a la biblioteca como “{ $name }”.
card-box-remove-from-this-card-2 = Quitar { $name } de este personaje
card-box-copy-to-library-2 = Copiar { $name } a la biblioteca

## card-block (card/card-block.ts)

card-block-changed-as-asked = Cambiado según lo pedido
card-block-earlier-versions-of = Versiones anteriores de { $label }
card-block-ai-tools-for = Herramientas de IA para { $label }
card-block-empty-click-to-write = Vacío · { $what }
card-block-change-said = { $said } · { $counted }
card-block-deleted-greeting = Primer mensaje borrado
card-block-changes = { $count ->
    [0] sin cambios
    [one] 1 cambio
    [many] { $count } cambios
   *[other] { $count } cambios
}
card-block-translate-from = Traducir del { $from }
card-block-version-of = Versión de { $when }
card-block-deleted-greeting-of = Primer mensaje borrado de { $when }
card-block-translated-into = Traducido al { $given }

## art (art.ts)

art-is-not-a-png = “{ $name }” no es una imagen PNG, JPEG ni WebP. Elige otro archivo.
art-cannot-be-read-as = “{ $name }” no se puede leer como imagen. Elige otro archivo.
art-cannot-be-made-a = “{ $name }” no se puede usar como imagen. Elige otro archivo.

## card-text (card/card-text.ts)

card-text-improve-the-prose = Mejorar la redacción
card-text-improving-the-prose = Mejorando la redacción…
card-text-fix-grammar-and-spelling = Corregir gramática y ortografía
card-text-fixing-grammar-and-spelling = Corrigiendo gramática y ortografía…
card-text-make-it-shorter = Acortarlo
card-text-making-it-shorter = Acortándolo…
card-text-make-it-longer = Alargarlo
card-text-making-it-longer = Alargándolo…
card-text-translating = Traduciendo…
card-text-ask-for-a-change = Pedir un cambio…
card-text-changing-it = Cambiándolo…
card-text-what-should-change = ¿Qué debería cambiar?
card-text-edited-by-you = Editado por ti
card-text-restored = Restaurado
card-text-translated = Traducido
card-text-html-removed = HTML quitado

## card-texts (card/card-texts.ts)

card-texts-greeting-at = { $at } / { $count }
card-texts-the-first-message = el mensaje con el que empieza un chat
card-texts-first-message-empty = Vacío · el primer mensaje; los *asteriscos* ponen la narración en cursiva
card-texts-the-greeting = otro mensaje con el que puede empezar un chat
card-texts-notes-for-those-who = notas para quienes usan este personaje; la IA no las lee
card-texts-previous-greeting = Primer mensaje anterior
card-texts-next-greeting = Primer mensaje siguiente
card-texts-talkativeness-said = { $percent } % · con qué facilidad responde el personaje en un chat de varios en el que responde uno al azar
card-texts-note = Nota
card-texts-the-note = la nota

## card-languages (card/card-languages.ts)

card-languages-original = Original
card-languages-texts = { $count ->
    [one] 1 texto
    [many] { $count } textos
   *[other] { $count } textos
}
card-languages-translating-into = Traduciendo al { $name }: { $doing }…
card-languages-first-message = Primer mensaje { $at }
card-languages-of = { $ready } de { $texts }
card-languages-translated-into-keep-the = Traducido al { $name }: { $texts }{ $entries }. Conserva la traducción, o deshazla.
card-languages-numbered = { $name } { $at }
card-languages-its-lorebook = su lorebook
card-languages-and-entries = { " " }y { $count ->
    [one] 1 entrada de lorebook
    [many] { $count } entradas de lorebook
   *[other] { $count } entradas de lorebook
}

## card-tools (card/card-tools.ts)

card-tools-of-texts = { $working } · { $done } de { $count } textos

## held-dialog (card/held-dialog.ts)

held-dialog-cards = { $count ->
    [0] en ningún personaje
    [one] en 1 personaje
    [many] en { $count } personajes
   *[other] en { $count } personajes
}
held-dialog-added-to = “{ $name }” añadido a { $addedTo }.
held-dialog-item-about = { $about } · { $usedBy }
held-dialog-this-card = este personaje

## card-picture (card/card-picture.ts)

card-picture-from-a-file = Desde un archivo
card-picture-made = Creada por la IA
card-picture-of = { $at } de { $count }
card-picture-drawn-by = Dibujada por { $provider }. La IA leyó la tarjeta y escribió estas palabras; cambia la que quieras y vuelve a dibujar.
card-picture-drawn-here = Dibujada por un programa de este ordenador. La IA leyó la tarjeta y escribió estas palabras; cambia la que quieras y vuelve a dibujar.
card-picture-in-use = En uso
card-picture-tile = { $came } · { $on }

## card-expressions (card/card-expressions.ts)

card-expressions-moods = { $count ->
    [one] 1 expresión
    [many] { $count } expresiones
   *[other] { $count } expresiones
}
card-expressions-pack-moods = { " " }· { $moodCount }
card-expressions-search-packs = Buscar conjuntos
card-expressions-no-expression-packs-yet = Aún no hay expresiones: imágenes de los estados de ánimo del personaje, que el chat muestra según cada respuesta. Añade un conjunto desde archivos: un archivo zip (una carpeta comprimida) o las imágenes de una carpeta, cada una con el nombre de su estado de ánimo en inglés (joy.png, anger.png). Los estados: admiration, amusement, anger, annoyance, approval, caring, confusion, curiosity, desire, disappointment, disapproval, disgust, embarrassment, excitement, fear, gratitude, grief, joy, love, nervousness, optimism, pride, realization, relief, remorse, sadness, surprise y neutral, que se muestra cuando un estado no tiene imagen.

## card-figure (card/card-figure.ts)

card-figure-3d-figure-removed-from-2 = Figura 3D quitada de { $mode }.
card-figure-remove-from = Quitar { $name } de { $mode }
card-figure-search-figures = Buscar figuras
card-figure-no-3d-figures-yet = Aún no hay figuras 3D. Añade una desde un archivo: un modelo 3D de una persona que pueda moverse (un archivo .vrm, como los que hace VRoid Studio; también .glb o .fbx).
card-figure-in = { " " }· en { $mode }
card-figure-by = { " " }· de { $maker }
card-figure-made-by = de { $maker }
card-figure-the-card = El personaje
card-figure-what = La figura con la que el personaje aparece en la ventana del compañero.

## card-modes (card/card-modes.ts)

card-modes-modes-of = Modos de { $label }: { $modeTag }
card-modes-only = Solo { $one }
card-modes-adds-an-empty-for = Añade junto a este un { $label } vacío que solo usa { $join }
card-modes-the-card-has-a = El personaje ya tiene un modo “{ $typed }”.
card-modes-rename-mode = Renombrar modo

## modes (card/modes.ts)

modes-pictures = Imágenes
modes-let-the-ai-write = Dejar que la IA escriba herramientas
modes-coding-tasks = Tareas de programación
modes-group-chat-greeting = Saludo del chat de grupo
modes-automatic = { $mode } · automático
modes-group-chat-greeting-2 = Saludo del chat de grupo { $at }
modes-note = { $depth ->
    [one] Nota, 1 mensaje atrás
    [many] Nota, { $depth } mensajes atrás
   *[other] Nota, { $depth } mensajes atrás
}

## lorebooks (views/lorebooks.ts)

lorebooks-no-lorebooks-yet-make = Aún no hay lorebooks. Crea uno, o importa un archivo de lorebook (world info de SillyTavern, .json). Un chat lleva uno consigo con Opciones del chat › Añadir un lorebook.
lorebooks-entries = { $count ->
    [one] 1 entrada
    [many] { $count } entradas
   *[other] { $count } entradas
}
lorebooks-entries-named = { $count ->
    [one] 1 entrada: { $names }
    [many] { $count } entradas: { $names }
   *[other] { $count } entradas: { $names }
}
lorebooks-no-entries = Aún no hay entradas
lorebooks-in = en { $title }
lorebooks-used-by = Lo usa { $names }
lorebooks-in-chats = { $count ->
    [one] En 1 chat
    [many] En { $count } chats
   *[other] En { $count } chats
}
lorebooks-used-by-in-chats = Lo usa { $names } · { $count ->
    [one] en 1 chat
    [many] en { $count } chats
   *[other] en { $count } chats
}
lorebooks-not-used = Aún sin usar
prompts-default = Predeterminado
prompts-default-line = Los textos propios de la tarjeta en su orden habitual · toda tarjeta sin prompt lo sigue
prompt-card-about = Lo que recibe la IA en los chats de este personaje, y en qué orden
prompt-open = Abrir «{ $name }»
prompts-entries-on = { $on } de { $count } entradas activas
prompts-used-by = { $count ->
    [0] no lo usa ninguna tarjeta
    [one] lo usa 1 tarjeta
    [many] lo usan { $count } tarjetas
   *[other] lo usan { $count } tarjetas
}
prompts-delete-ask = ¿Eliminar «{ $name }»?
prompts-delete-ask-cards = ¿Eliminar «{ $name }»? { $count ->
    [one] Su tarjeta seguirá entonces el Predeterminado.
    [many] Sus { $count } tarjetas seguirán entonces el Predeterminado.
   *[other] Sus { $count } tarjetas seguirán entonces el Predeterminado.
}
prompts-deleted = «{ $name }» eliminado.
prompts-only-default = Importa presets de SillyTavern, un archivo JSON cada uno, varios a la vez, o crea el tuyo.
prompts-couldnt-load = No se pudieron cargar tus prompts.
prompts-search = Buscar prompts
prompts-name-or-entry = Nombre o entrada
prompts-prefer-prompt = Preferir las instrucciones de la tarjeta para la IA
prompts-prefer-instructions = Preferir las instrucciones finales de la tarjeta
prompts-prefer-hint = Donde una tarjeta las tiene, ocupan el lugar de las del prompt
prompts-came = { $count ->
    [one] 1 entrada
    [many] { $count } entradas
   *[other] { $count } entradas
} · { $on } activas
prompts-renamed = Importado como «{ $name }»: «{ $taken }» ya existía
prompts-refused-text-completion = Es un preset de text completion; solo los de chat completion tienen entradas.
prompts-refused-not-a-preset = No es un preset de SillyTavern
prompts-refused-broken = No se pudo leer el archivo
prompt-entry = Entrada
prompt-entries-label = Entradas
prompt-entries = Entradas · { $on } de { $all } activas
prompt-entries-all = Entradas · { $all }
prompt-new-entry = Nueva entrada
prompt-find-entry = Buscar una entrada
prompt-no-entry-found = Ninguna entrada coincide
prompt-head-entry = Entrada, en el orden en que la IA las lee
prompt-on = Activa
prompt-off = Inactiva
prompt-drag = Arrastra para mover
prompt-default-meta = Toda tarjeta sin prompt
prompt-default-line = Default no se puede cambiar. Duplícalo para hacer el tuyo.
prompt-name = Nombre del prompt
prompt-rename = Cambiar nombre
prompt-gone = Este prompt ya no existe.
prompt-entry-gone = Esta entrada se eliminó en otro lugar, así que tu cambio no se guardó.
prompt-entry-name = Nombre de la entrada
prompt-entry-menu = Menú de la entrada
prompt-delete-entry = Eliminar entrada
prompt-main = Instrucciones para la IA
prompt-post-history = Instrucciones finales
prompt-special-about = Todo prompt la tiene; se puede vaciar y desactivar, no eliminar.
prompt-role-system = Sistema
prompt-role-user = Tú
prompt-role-assistant = IA
prompt-said-as = Dicho como
prompt-where = Dónde
prompt-in-place = En su lugar
prompt-in-chat = En el chat
prompt-where-hint = En su lugar: donde está en la lista. En el chat: entre los mensajes del chat, tantos atrás como se indique abajo.
prompt-messages-back = Mensajes atrás
prompt-messages-back-hint = 0: tras el mensaje más reciente. 4: cuatro mensajes atrás.
prompt-text = Texto
prompt-empty = Vacía · aquí no se le dice nada a la IA
prompt-empty-special = Vacía · aquí no se le dice nada a la IA, salvo que la tarjeta tenga instrucciones propias
prompt-card-may-replace = La tarjeta puede reemplazar esto
prompt-may-replace-main = Las instrucciones propias de una tarjeta para la IA ocupan el lugar de este texto mientras «Preferir las instrucciones de la tarjeta para la IA» esté activado
prompt-may-replace-post = Las instrucciones finales propias de una tarjeta ocupan el lugar de este texto mientras «Preferir las instrucciones finales de la tarjeta» esté activado
prompt-off-main = Desactivado en todos los prompts: «Preferir las instrucciones de la tarjeta para la IA» está desactivado
prompt-off-post = Desactivado en todos los prompts: «Preferir las instrucciones finales de la tarjeta» está desactivado
prompt-from-card = De la tarjeta
prompt-from-persona = De tu persona
prompt-from-lorebooks = De los lorebooks
prompt-from-chat = Los mensajes del chat
prompt-slot-description = Descripción
prompt-slot-personality = Personalidad
prompt-slot-scenario = Escenario
prompt-slot-persona = Persona
prompt-slot-lorebook = Lorebooks
prompt-slot-examples = Ejemplos de diálogo
prompt-slot-chat = Chat
prompt-slot-description-about = La descripción de la tarjeta, tal como está escrita en su página.
prompt-slot-personality-about = La personalidad de la tarjeta, tal como está escrita en su página.
prompt-slot-scenario-about = El escenario de la tarjeta, tal como está escrito en su página.
prompt-slot-examples-about = Los ejemplos de diálogo de la tarjeta, tal como están escritos en su página.
prompt-slot-persona-about = La persona con la que chateas, tal como está escrita en su página.
prompt-slot-lorebook-about = Las entradas de los lorebooks que activan los mensajes más recientes.
prompt-slot-chat-about = Los mensajes del chat, el más reciente al final.
prompt-line-special = { $role } · la tarjeta puede reemplazar
prompt-line-in-place = { $role } · en su lugar
prompt-line-back = { $role } · { $count ->
    [one] { $count } mensaje atrás
    [many] { $count } mensajes atrás
   *[other] { $count } mensajes atrás
}

## lorebook (views/lorebook.ts)

lorebook-entries-2 = Entradas · { $count }
lorebook-on-2 = { $label } activado
lorebook-no-entries-yet = Aún no hay entradas.
lorebook-no-entry-found = No se encontró ninguna entrada.

## entry (lorebook/entry.ts)

entry-no-keywords = Sin palabras clave
entry-remove = Quitar { $key }

## lore-own (card/lore-own.ts)

lore-own-a-separate-lorebook-to = Un lorebook aparte para usar en otros sitios. Este personaje conserva el suyo.
lore-own-one-lorebook-in-the = Un solo lorebook en la biblioteca, que este personaje sigue usando. Los cambios se aplican en todos los sitios donde se usa.

## lore-tools (lorebook/lore-tools.ts)

lore-tools-write-missing-keywords = Escribir las palabras clave que faltan
lore-tools-writing-missing-keywords = Escribiendo las palabras clave que faltan…
lore-tools-fix-grammar-in-every = Corregir la gramática de todas las entradas
lore-tools-fixing-grammar-in-every = Corrigiendo la gramática de todas las entradas…
lore-tools-translate-the-lorebook = Traducir el lorebook…
lore-tools-translating-the-lorebook = Traduciendo el lorebook…
lore-tools-working = { $working } · { $many }
lore-tools-keywords-written = Palabras clave escritas
lore-tools-grammar-fixed = Gramática corregida
lore-tools-translated-into = Traducido al { $given }

## lorebook-entry (lorebook/lorebook-entry.ts)

lorebook-entry-any-of-these = cualquiera de estas
lorebook-entry-all-of-these = todas estas
lorebook-entry-none-of-these = ninguna de estas
lorebook-entry-not-all-of-these = no todas estas a la vez
lorebook-entry-what-the-ai-is = lo que se le dice a la IA cuando se usa la entrada
lorebook-entry-with-the-character = Con el personaje
lorebook-entry-at-depth-in-the = A una profundidad en el chat
lorebook-entry-entry-deleted = Entrada “{ $label }” borrada.
lorebook-entry-ai-change = Propuesto por la IA · { $said }
lorebook-entry-about = entrada de lorebook
# What an import says of a file it took with a flaw (ImportNote's codes).
import-note-asset = archivo
import-note-entries-not-a-list = no se pudieron leer las entradas del lorebook; el lorebook se dejó fuera
import-note-outlet-entries-off = las entradas de lorebook para una salida se importaron desactivadas ({ $count })
import-note-asset-only-linked = { $kind } “{ $name }” solo está enlazado, no forma parte de la tarjeta; no se descargó
import-note-asset-unreadable = { $kind } “{ $name }” no se pudo leer y se dejó fuera
import-note-unlisted-files = se dejaron fuera archivos adicionales dentro de la tarjeta ({ $count })
import-note-first-character-kept = Solo se conservó su primer personaje, “{ $name }”: Cardwave guarda un personaje por tarjeta.
import-note-misplaced = { $kind } está en una parte equivocada de la tarjeta ({ $file })
import-note-dangling = { $owner } remite a “{ $reference }”, que la tarjeta no contiene
import-note-unknown-placeholder = { $owner } tiene un marcador que Cardwave no conoce: { $placeholder }
import-note-missing-asset = { $owner } nombra el archivo “{ $file }”, que la tarjeta no contiene
