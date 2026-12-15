# 🏁 Primeros Pasos en MMCelt

¡Te damos la bienvenida a **MMCelt**! Esta aplicación es tu espacio de trabajo visual para organizar ideas complejas, diseñar proyectos de software y colaborar mano a mano con modelos de inteligencia artificial mediante mapas mentales interactivos.

MMCelt parte de un mapa mental —una idea central y ramas que salen de ella— y le añade dos cosas
más: conexiones con nombre entre ramas distintas, para decir que una cosa depende de otra o que la
bloquea, y un estado y una prioridad en cada rama. Eso último es lo que permite que un agente de
inteligencia artificial lea el mapa, trabaje sobre él y te lo devuelva.

Un mapa mental es una representación gráfica de tus ideas: comienzas con un **nodo central** (el núcleo de tu proyecto) y vas sacando ramas hacia los lados (nodos hijos para desarrollar temas, nodos hermanos para alternativas y conexiones cruzadas para dependencias).

### 🎮 Cómo moverte por el lienzo y descubrir la ayuda:
- **Desplazamiento (Pan):** Mantén pulsado el **botón central del ratón** (rueda) o el **botón derecho** y arrastra en cualquier dirección para mover la vista.
- **Zoom:** Gira la **rueda del ratón** hacia adelante o atrás. El zoom se centrará en la posición de tu cursor.
- **Seleccionar un nodo:** Haz **un clic izquierdo** sobre cualquier caja de nodo.
- **Buscar un nodo:** Pulsa `Ctrl + F` y escribe parte de su título o de una etiqueta.
- **Centrar la vista:** Pulsa `Inicio` en cualquier momento (o ve a `🎨 Ver y Diseño` → `🎯 Centrar Vista en el Nodo Central`).
- **Visión paso a paso:** Marca `🎨 Ver y Diseño` → `Visión paso a paso` y pulsa una tarjeta: se ven nítidos ella, su padre, sus hermanos, sus hijos y las tarjetas unidas a ella por una conexión cruzada, y el resto queda atenuado. Pulsa un hijo para avanzar por la rama, un hermano para ir de lado o el padre para volver; la vista se centra en cada paso y una rama plegada se abre mientras pasas por ella. En este modo el clic solo recorre: la tarjeta elegida queda seleccionada y lleva un anillo, pero no se mueve ni se abre su título, el clic derecho también enfoca sin abrir el menú y el teclado no crea ni borra tarjetas. Elegir una tarjeta en la búsqueda del panel también la enfoca. `Esc` o un clic en el fondo quitan el foco. El modo no cambia el contenido del mapa ni deja pasos que deshacer, y arranca apagado. Eso sí, como al seleccionarla, la tarjeta que enfocas pierde el resalte de lo nuevo de la IA, y si cierras MMCelt sin guardar te pregunta si quieres guardar.
- **🍪 Galletas de Ayuda para Principiantes:** MMCelt incluye notas flotantes contextuales que te guían discretamente con consejos y atajos. Si las descartas y quieres volver a verlas, reactívalas en cualquier momento desde `❓ Ayuda` → `🍪 Galletas de Ayuda para Principiantes`.

### 🧭 Por dónde continuar:
1. Haz clic en el nodo central y pulsa `Espacio` (o doble clic) para renombrar tu proyecto.
2. Pulsa `Tabulador` para crear tus primeros pilares estratégicos (nodos hijos) y `Intro` para añadir alternativas (nodos hermanos).
3. Abre `✏️ Edición` → `🧭 Proyecto e instrucciones para la IA` para explicarle a la IA el objetivo de tu proyecto en la pestaña **Proyecto**.
