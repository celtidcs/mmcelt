Modo de inspección

Para qué sirve

El modo de inspección permite manejar MMCelt desde otro programa sin ver la pantalla. La aplicación
arranca entera, con su interfaz real, pero sin ventana y sin tarjeta gráfica: en lugar de leer el
ratón y el teclado, recibe peticiones en JSON por la entrada estándar y responde por la salida
estándar con lo que vería una persona. Está pensado para que un programa de pruebas, o un agente que
no puede mirar la pantalla, pulse botones, abra menús, escriba, arrastre, espere y compruebe el
resultado tal como lo haría alguien sentado delante.

Lo hace con la biblioteca inspeccion-egui, que va en bibliotecas/inspeccion-egui y sirve para
cualquier aplicación hecha con egui. El protocolo completo (las peticiones, las respuestas, el estado
de la pantalla, cómo se indica dónde actuar y los códigos de fallo) está en su README.md. Este
documento cuenta solo lo propio de MMCelt: cómo se arranca, qué añade al estado, sus acciones
propias y sus límites.

Cómo se arranca

La orden es:

mmcelt --inspeccion --carpeta <ruta> [--idioma <etiqueta>]

La carpeta es obligatoria y tiene que existir. Es la única en la que la inspección lee y escribe:
los mapas que se abren y se guardan, las capturas que se guardan en archivo, y también las
preferencias y las copias de recuperación de la propia aplicación, que van a la subcarpeta
.mmcelt-inspeccion. La inspección empieza siempre en limpio, con las preferencias de fábrica y el
mapa de ejemplo, y no lee ni escribe las preferencias ni las copias de recuperación del perfil de
quien la ejecuta, así que se puede lanzar sin miedo en un equipo de trabajo.

El idioma se da con una etiqueta como las del sistema: es, en, fr, de, ru o zh, con o sin región
(en-GB, zh_CN). Sin ella la interfaz sale en castellano. La pantalla simulada mide al empezar lo
mismo que la ventana inicial de la aplicación, 1280 por 800 puntos, y se puede cambiar con una
petición.

Si los argumentos no valen, el proceso escribe el fallo en JSON por la salida de errores y termina
con el código 2. Una sesión que termina con normalidad, porque se pide salir o porque se cierra la
entrada, termina con el código 0, y un fallo al leer o escribir la entrada o la salida, con el 1.

Quien maneja el proceso tiene que leer cada respuesta antes de mandar la siguiente petición o de
dejar de leer, y terminar con {"accion":"salir"}. Una respuesta trae el estado entero de la
pantalla y ocupa decenas de kilobytes: si nadie la lee, llena la tubería de la salida y el proceso
se queda bloqueado.

Lo que MMCelt añade al estado

En cada respuesta, el campo aplicacion del estado lleva lo propio de MMCelt:

mapa: titulo, ruta (relativa a la carpeta), cambios_sin_guardar, bloqueado_por_agente y
seleccionada.

lienzo: rect, zoom, paso_a_paso y foco (la tarjeta en foco de la visión paso a paso).

tarjetas: cada una con id, titulo, padre, rect en pantalla, en_pantalla, seleccionada, foco, nitida
(falso si la visión paso a paso la atenúa por estar fuera del vecindario del foco), plegada, oculta
y opacidad_del_titulo, la opacidad con que se pintó de verdad su título en el último fotograma.

idioma, mensaje_de_estado y avisos_de_error.

mensaje_de_estado es el último mensaje de la barra de estado, se vea todavía o no. La barra lo
muestra ocho segundos de reloj real, no del reloj simulado de la inspección, así que el campo puede
seguir trayendo un mensaje que ya no está en pantalla. Mientras se ve, aparece también en textos.

Las acciones propias

abrir_mapa abre un mapa por su ruta relativa a la carpeta, sin diálogo, y espera a que termine de
cargarse. Si ya hay otra apertura en curso, la respuesta es accion_rechazada.

{"accion":"abrir_mapa","ruta":"ejemplo.mmcelt"}

guardar_mapa guarda el mapa abierto en una ruta relativa a la carpeta, como «Guardar como» tras
elegir el destino, y espera a que termine. En el resultado, pedido dice si el guardado llegó a
empezar (la aplicación puede pararse antes a preguntar, por ejemplo si el destino está en otra
carpeta que el archivo actual) y correcto, si terminó bien.

{"accion":"guardar_mapa","ruta":"copia.mmcelt"}

{"ok":true,"referencia":null,"resultado":{"pedido":true,"correcto":true},"estado":{...}}

Las dos rechazan con ruta_no_permitida las rutas que salen de la carpeta, como cualquier ruta del
protocolo. guardar_mapa rechaza además un destino que sea un enlace simbólico.

Un ejemplo completo

Esta sesión selecciona un pilar del mapa de ejemplo, le crea un hijo con el tabulador, enciende la
visión paso a paso desde su menú y pulsa la tarjeta nueva. Las coordenadas de las tarjetas se toman
del estado anterior.

{"accion":"estado"}
{"accion":"clic","x":812.0,"y":402.5}
{"accion":"tecla","tecla":"Tab"}
{"accion":"clic","etiqueta_contiene":"Ver y Diseño"}
{"accion":"clic","etiqueta":"Visión paso a paso"}
{"accion":"clic","x":1010.0,"y":402.5}
{"accion":"salir"}

En la penúltima respuesta, aplicacion.lienzo.foco es el identificador de la tarjeta nueva, y las
tarjetas que quedan fuera de su vecindario tienen nitida en falso y una opacidad_del_titulo menor
que la del foco.

Cómo está hecho

La parte genérica es la biblioteca inspeccion-egui, en bibliotecas/inspeccion-egui: lee las
peticiones, convierte cada gesto en la secuencia de fotogramas que lo reproduce, ejecuta los
fotogramas con un reloj simulado, describe la pantalla y pinta las capturas.

Lo propio de MMCelt está en src/inspeccion. El módulo src/inspeccion/mod.rs arranca la inspección
desde la línea de órdenes, y el adaptador, en src/inspeccion/mmcelt, implementa el rasgo
AplicacionInspeccionable de la biblioteca. Su fotograma es exactamente el de la aplicación de
escritorio, la misma función que llama la ventana normal, así que lo que se inspecciona es la
interfaz de verdad y no una imitación. Añade las tarjetas, el estado del mapa y las acciones
abrir_mapa y guardar_mapa.

Límites

Los diálogos nativos del sistema, los de abrir, guardar y elegir carpeta, no se pueden mostrar sin
ventana. En el modo de inspección están desactivados y responden como si la persona hubiera
cancelado. Para abrir y guardar están las peticiones abrir_mapa y guardar_mapa.

Los rectángulos de las tarjetas se calculan con la misma estimación de tamaño y la misma conversión
de coordenadas que usa el lienzo para dibujarlas, no se leen de la imagen.

La salida a la red y a otros programas no se corta. La comprobación de versión nueva no se arranca,
pero las opciones de la interfaz que lanzan un agente de terminal o abren un enlace en el navegador
sí lo harían si se pulsan. El registro de errores de la aplicación se sigue escribiendo junto al
ejecutable, fuera de la carpeta de la inspección, como en la aplicación normal.

Los límites de la captura y del reloj simulado son los de la biblioteca y están en su README.md.
