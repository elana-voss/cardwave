# 0.5.2

Un aspecto más tranquilo para los textos de una tarjeta, y arreglos.

- Los textos de una tarjeta se apoyan en un fondo suave, sin bordes ni líneas entre ellos, en Escaparate, Detalles, la página del personaje junto a un chat y una traducción. El texto en el que escribes tiene un solo aro alrededor.
- En Downtempo, Outrun y Retrowave, un campo en el que escribes ya no muestra dos marcos.
- Retrowave usa la fuente normal de la app en todas partes, y sus palmeras ya no se cortan.
- Junto a un chat, la página del personaje ya no muestra "Empezar un chat con este mensaje"; la página propia del personaje lo conserva.
- Escaparate muestra los tokens de una tarjeta y el día en que se editó, cada uno en su propia línea.
- En Detalles, el panel Campos y su botón se quedan mientras se muestra una traducción.
- Una palabra larga en un título o en una lista ya no se sale de su texto.

# 0.5.1

Arreglos de fallos encontrados después de 0.5.0.

- "Tema de la app" y "Colores de los mensajes" del menú Ver se quedan dentro de una ventana estrecha.
- Ir atrás o adelante a una tarjeta, un lorebook o un chat que muestra otra pestaña cambia a esa pestaña.
- Un menú de clic derecho se cierra al ir atrás o adelante o al cambiar de pestaña.
- Al borrar el chat abierto desde la barra lateral, o un lorebook en su editor, se mantienen el aviso "movido a la Papelera" y su Deshacer.
- Los prompts cambiados, añadidos o borrados en otra ventana se ven al momento; una entrada de un prompt borrada y recuperada con Deshacer conserva sus versiones anteriores.
- Cuando otra ventana añade o quita una parte de una tarjeta, "Traducir del [idioma]" y las herramientas de la tarjeta entera actúan sobre el texto correcto.
- Una descarga de modelo que se cortó justo al final ya no vuelve a empezar desde el principio.
- Al quitar una voz, la lectura en voz alta ya no puede empezar a mitad; si un archivo no se puede quitar, Cardwave lo dice, y Quitar otra vez termina.
- Las listas de nombres usan los separadores de tu idioma.

# 0.5.0

Los presets de SillyTavern se pueden importar como prompts, la tarjeta de un personaje en otro idioma se puede traducir al abrir un chat, y los personajes creados juntos siguen más reglas de escritura.

- Biblioteca › Prompts lista los prompts. "Importar presets de SillyTavern" en Crear lee archivos de presets, varios a la vez. Las entradas de un prompt se pueden activar o desactivar, mover, editar, añadir y borrar. "Default" no se puede cambiar; duplícalo para hacer uno propio.
- Una tarjeta puede tener un prompt propio, y un chat puede elegir uno en su panel lateral. Toda tarjeta sin prompt propio usa Default.
- Cuando la tarjeta de un personaje está en otro idioma que Cardwave, el chat muestra "Este personaje está en [idioma]. ¿Traducir la tarjeta?" con "Traducir" y "Ahora no".
- "Crear un personaje juntos" escribe con más reglas de escritura y revisa cada saludo para ver qué te hace hacer, ver, sentir o decir. Una tarjeta de juego corta ya no se envía a repasar por su longitud.
- Ajustes › Voces lee con los modelos más recientes de Pocket TTS de Kyutai para inglés, francés, alemán, italiano, portugués y español. Al crear una voz a partir de una grabación, un aviso recuerda usar solo una voz que se pueda copiar.
- Ajustes › Herramientas tiene "Nombres por respuesta" y "Enviar a la IA las etiquetas del nombre" para la herramienta de nombres.
- Cuando una actualización no puede abrir tus datos, Cardwave indica qué versión instalar antes. "Actualizar de todos modos" deja tus datos en el ordenador, intactos.
- Cuenta › Compartir avisa cuando otros dispositivos acceden a Cardwave sin cifrado.
- Se han corregido muchos fallos menores.

# 0.4.2

Las entradas del lorebook pueden mantenerse en secreto para algunos personajes, y un modelo de edición puede pulir la respuesta de un personaje antes de mostrarla.

- «Más ajustes» de una entrada del lorebook tiene «Lo saben»: solo los personajes que nombres ahí conocen la entrada. Si lo dejas vacío, la conoce todo el mundo.
- «Prosa más pulida» en Ajustes › Avanzado hace que el modelo de edición recorte lo que sobra en la respuesta de un personaje en un juego de rol antes de mostrarla.
- «Top K» y «Min P» en Ajustes › Avanzado, para los modelos en Este equipo.
- La ventana del acompañante muestra Detener en lugar de Enviar mientras se escribe una respuesta.
- «Usado en esta respuesta» muestra las entradas del lorebook, los recuerdos y las herramientas en grupos; un grupo largo muestra sus tres primeros, y «Mostrar todo» abre el resto.
- Cuando Windows sigue bloqueando otros dispositivos, Cuenta › Compartir indica dónde permitir Cardwave en el Firewall de Windows.
- En Linux, una carpeta en la que escribieron los comandos de una tarea de programación sigue cerrada a los comandos de otros proyectos después de vaciar la caché.
- Se han corregido muchos fallos menores.

# 0.4.1

Las respuestas empiezan antes y terminan como deben, y los comandos de las tareas de programación están mejor aislados.

- Una respuesta ya no espera mientras se carga la lista de modelos, lo que podía retrasar la primera respuesta del día.
- Una respuesta cortada en su límite de longitud ya no pierde el final de un diálogo ni su última frase completa. Si al continuarla no llega nada más, queda como estaba.
- En Ajustes, Búsqueda dice cuánto queda por leer hasta haberlo leído todo, y solo entonces que está lista.
- «Citar» toma el texto que has seleccionado, y una cita en espera desaparece con su chat.
- En una tarea de programación, un paso cuya respuesta quedó cortada, ilegible o rechazada ya no cuenta como hecho.
- Lo que escribe un comando de una tarea de programación ya no abre ninguna carpeta a los comandos de otros proyectos.
- En Linux, detener un comando de una tarea de programación termina todo lo que inició, y los programas de paquetes npm con ámbito funcionan.
- Las páginas web se leen con las celdas de sus tablas separadas, la sangría de su código y su título correcto.
- Cuando un proveedor rechaza desactivar el razonamiento, se mantiene el nivel que habías elegido.
- En Linux, Cardwave te dice cuándo no se puede acceder al almacén de contraseñas de tu ordenador.
- Se han corregido muchos fallos menores.

# 0.4.0

Las respuestas se leen en voz alta con dos voces, tu ordenador te avisa cuando una respuesta está lista y la búsqueda encuentra las palabras de tus chats.

- Leer en voz alta usa ahora dos voces: lo que dice un personaje, con su propia voz, y el resto, con la voz predeterminada. Un personaje sin voz recibe por sí solo una adecuada; elige otra en la página Voces, en «Voces de los personajes».
- Mientras estás en otro programa, tu ordenador te avisa cuando una respuesta está lista o ha fallado, o cuando una herramienta espera tu permiso. «Notificaciones» en Ajustes lo desactiva.
- La lista de chats muestra tres puntos grises en un chat cuya respuesta se está escribiendo y un punto azul hasta que abres la nueva respuesta.
- La búsqueda (Ctrl+K) ahora encuentra también palabras en los mensajes de tus chats, en «Mensajes».
- En la página Chats, «Seleccionar» archiva varios chats a la vez o los mueve a la Papelera.
- Nuevo en el menú de un mensaje: «Citar» lo lleva a tu próximo mensaje.
- La página de un personaje muestra las imágenes de todos sus chats, con un filtro por chat. Una imagen se abre en grande, con flechas y un enlace a su chat.
- Nuevo en el menú de un personaje: «Jugar como este personaje» lo convierte en una de tus personas.
- En «Usado en esta respuesta», el panel lateral del chat lista ahora también los recuerdos que usó una respuesta y, debajo, lo que se memorizó de ella.
- Un modelo de chat que no puede ver imágenes recibe ahora una descripción de cada una y, en un chat más largo, las imágenes antiguas se envían como descripciones breves, lo que ahorra tokens. La configuración inicial elige un modelo auxiliar que ve imágenes si tu proveedor tiene uno barato.
- Claude con tu propia clave de Anthropic tiene ahora niveles de pensamiento, caché de prompts y herramientas, y sus palabras aparecen a medida que se escriben.
- Los tokens de una respuesta son ahora los que cuenta tu propio proveedor, y el chat ajusta a ellos sus mensajes antiguos. En un chat largo con el panel lateral abierto, la línea «Los mensajes anteriores ya no se envían a la IA» muestra desde dónde lee la IA.
- Cuenta › Compartir muestra un código QR para escanear con el teléfono y te dice cuándo el Firewall de Windows bloquea otros dispositivos: «Permitir en esta red» los deja entrar.
- «Nombres para personajes nuevos» tiene una lista más grande, nunca da un nombre que ya está en el chat y deja fuera los que escribas en «Nombres excluidos», en Ajustes › Avanzado.
- Cada botón y línea de menú en gris dice por qué lo está, y «Copiar» en Acerca de Cardwave copia la versión.

# 0.3.3

Cardwave ahora sabe cuánto lee cada IA de una vez, y puedes elegir cuánto piensa y dar color a tus chats.

- En Ajustes › Proveedores, un modelo que puede pensar más o menos ahora ofrece Desactivado, Ligero, Normal o Profundo, guardado para cada modelo. Donde un proveedor no puede desactivar el pensamiento de un modelo, Cardwave te lo dice.
- Novedad en el menú Ver: «Colores de los mensajes» (Desactivados, Claros u Oscuros) muestra el diálogo entre comillas, la cursiva, la negrita, los enlaces y el código en sus propios colores, en el chat de un personaje y en el acompañante.
- Una respuesta cortada en su límite de longitud ahora termina en su última frase completa. Una respuesta que se detiene en el propio límite de la IA se conserva tal como llegó, con una línea gris debajo que lo indica, y «Continuar esta respuesta» sigue desde su última palabra.
- Cuando el modelo auxiliar no puede conservar la memoria de un chat, el chat te dice por qué.
- Los chats largos con un modelo Claude a través de OpenRouter o NanoGPT cuestan menos y responden antes, gracias al almacenamiento en caché del prompt.
- En una tarea de programación, las líneas de cada paso están en tu idioma, y las páginas web se leen con más precisión.
- Cada respuesta se ajusta a lo que su modelo puede leer. Cardwave toma el tamaño de su lista de modelos integrada, o se lo pregunta a la propia IA si está en tu ordenador (LM Studio, Ollama o KoboldCpp) o en tu red local. Antes, cada modelo recibía 128.000 tokens.
- Un chat largo con un modelo que lee más conserva ahora más de su historial.
- Si no se conoce el tamaño de una IA, la respuesta te lo dice, y lo indicas una vez como tamaño de contexto en Ajustes › Avanzado. Hasta entonces no se envía nada.
- El tamaño de contexto en Ajustes › Avanzado limita ahora lo que se envía a cualquier modelo.

# 0.3.2

La cara del acompañante cobra vida, y responde cuando lo tocas.

- Una figura 3D con formas de cara parpadea, te mira y muestra en su cara sus sentimientos y su voz, en VRM, GLB y FBX.
- Sin voz, los labios del acompañante se mueven igualmente mientras llega una respuesta.
- Haz clic en la cabeza del acompañante, en una mano u otra parte de su cuerpo: se sobresalta y el personaje responde en su bocadillo. Un doble clic sigue abriendo el chat.
- En cualquier tamaño, el acompañante está de pie, se tumba y camina con los pies sobre el borde inferior de la ventana, y ya no se desliza al caminar.
- Una figura VRM que añades nombra a su creador.
- El panel lateral del chat lista cada herramienta que usó una respuesta, en «Usado en esta respuesta».
- Nuevo en Ajustes › Avanzado › Herramientas para la IA: «Nombres para personajes nuevos» hace que la IA tome el nombre de cada personaje nuevo de una gran lista que encaja con la cultura, la época y el género.

# 0.3.1

Una pequeña corrección para Linux.

- Cuando la lectura en voz alta no puede empezar en Linux, Cardwave ahora te pide reinstalarlo, en lugar de pedir un componente de Microsoft que Linux no tiene.

# 0.3.0

Cardwave en Linux.

- Cardwave funciona en Linux: la página de la versión tiene un AppImage, que funciona en la mayoría de los ordenadores con Linux, y un .deb, que se instala en Ubuntu y Debian.
- También en Linux, las caras se encuentran en tu tarjeta gráfica, el micrófono funciona en la ventana de Cardwave y las herramientas de programación de la IA ejecutan comandos.
- Pequeñas correcciones: los botones de la parte superior de una página caben en una ventana estrecha, y el menú de la cuenta sigue abierto mientras cargan tus cuentas.

# 0.2.0

Cardwave en tu teléfono y muchas correcciones.

- Abre Cardwave desde cualquier lugar: con Tailscale, Cuenta › Compartir muestra la dirección para abrirlo en tu teléfono o en otro ordenador, y cada pantalla cabe en un teléfono.
- Los recuerdos pertenecen a un personaje y a tu persona: cambiar la persona de un chat empieza recuerdos nuevos, y al volver encuentras los anteriores.
- El acompañante se mueve más: muchos más movimientos, elegidos según su ánimo, y cuatro sentimientos más: asustado, juguetón, tímido y cansado.
- Las figuras 3D se dibujan con WebGPU donde tu ordenador lo admite.
- Puedes restaurar una copia de seguridad ya en el primer inicio, y una copia restaurada conserva su contraseña.
- Ajustes más ordenados: las herramientas de la IA pasaron a Avanzado, y las pestañas se pueden desactivar en Ajustes › Apariencia.
- Los textos de un personaje muestran «Haz clic para editar» al señalarlos, y el icono de la barra de tareas llena su cuadro.
- Muchas correcciones halladas en una revisión de toda la aplicación.

# 0.1.3

Pequeñas correcciones.

- Abrir Cardwave cuando ya está abierto trae su ventana al frente, y cuando no puede iniciarse porque otros programas usan sus puertos, lo dice.
- Más fácil de leer: las palabras de los botones azules y los avisos de campos vacíos en el tema oscuro, tus iniciales en el tema claro.
- Chats: los dados, las elecciones al azar y las variables de un mensaje enviado se mantienen igual en cada respuesta posterior.
- Las fechas y horas de la biblioteca y de la página de un personaje siguen tu idioma.
- El dictado oye incluso una sola palabra corta, y las frases largas sin puntuación se leen enteras en voz alta.

# 0.1.2

Más correcciones, de una tercera ronda de pruebas.

- Recuerdos: lo que cambiaste o borraste se mantiene cuando se edita un mensaje anterior, y al renombrar un personaje o una persona se conserva lo que recuerdan.
- Chats: las palabras escritas mientras se envía un mensaje siguen en el campo, el dictado conserva sus últimas palabras al cambiar de pestaña, y las fechas de los saludos siguen tu idioma.
- Mensajes más claros cuando un modelo de este ordenador no pasa su prueba, cuando falla el servidor de una descarga y cuando no se puede terminar de buscar actualizaciones.
- Las pestañas caben en una ventana estrecha, sea como sea que se haya estrechado.

# 0.1.1

Correcciones de una segunda ronda de pruebas.

- Copias de seguridad: una restauración espera al trabajo que sigue en marcha, y el archivo de copia lleva tu propia fecha.
- Primer inicio: un proveedor añadido en Ajustes pasa a elegir sus modelos, una clave rechazada se indica como rechazada, y configurar de nuevo con una clave corregida mantiene un solo proveedor.
- Chats: un personaje demasiado largo para el modelo se avisa en lugar de omitirse; las imágenes adjuntas se reducen una vez y siguen adjuntas al salir del chat.
- La pantalla de contraseña y el inicio de sesión de otros dispositivos en tu idioma, y ajustes que caben en el ancho de un móvil.
- Muchas correcciones menores en textos, pestañas, imágenes e importaciones.

# 0.1.0

Cardwave, hecho de nuevo desde cero: chatea con los personajes de tu biblioteca, con modelos en este equipo o en un proveedor.

- Tu biblioteca: importa tarjetas de SillyTavern y CCV4 o crea las tuyas, y encuéntralas por sus palabras o por su significado.
- Chats con uno o varios personajes, que hablan por turnos o responden por sí solos, con versiones, otros caminos, personas y lorebooks.
- Cualquier proveedor: pega una clave de API y Cardwave sabe de quién es, o elige un modelo GGUF en este equipo.
- Recuerdos: los personajes recuerdan lo que pasó en tus chats.
- Voces: las respuestas se leen en voz alta en este equipo, con la voz propia de cada personaje, y dictado.
- Herramientas, según las actives: búsqueda en la web, los archivos de una carpeta, imágenes.
- Doce idiomas, un tema claro y uno oscuro, una contraseña y copias de seguridad.
