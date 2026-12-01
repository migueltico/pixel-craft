# Pixel Craft · Diseño por resultados y especificación

La unidad de trabajo es una animación utilizable en un juego. Para cada resultado observable (ODD), la especificación (SDD) fija el propietario de los datos, las operaciones y una prueba. Las tres etapas comparten un proyecto y un editor.

## 1. MVP · Crear y entregar un sprite animado

| Resultado | Función y dependencia | Criterio de aceptación |
| --- | --- | --- |
| Mantener el arte de varios personajes en un proyecto | La biblioteca selecciona personaje, pose base, animación y capa. Cada clip empieza con una copia de la base. | Editar el segundo cuadro y comprobar que la base y otro clip conservan sus píxeles. |
| Dibujar con precisión | Herramientas de lápiz, goma, relleno y cuentagotas sobre una celda RGBA. La paleta y el tamaño del pincel son comunes al lienzo. | Dibujar con el izquierdo, borrar con el derecho y tomar color con Ctrl + derecho. La herramienta principal sigue seleccionada. |
| Usar el resultado en un juego | Proyecto editable y exportación de PNG transparente con regiones y duración de cada cuadro. | Guardar, volver a abrir y reproducir la animación exportada con las duraciones originales. |

## 2. Profesionalización · Herramientas, capas y tiempo

| Resultado | Función y dependencia | Criterio de aceptación |
| --- | --- | --- |
| Definir duración y número de cuadros | Crear o reconfigurar por tiempo total o FPS. Reparto uniforme o proporcional, crecimiento por copia o vacío. El cuadro individual conserva su propia duración. | Seis cuadros en 1 000 ms repartidos por igual suman exactamente 1 000. Al acortar un clip, Deshacer recupera sus cuadros. |
| Entender y manipular el tiempo | Regla en milisegundos, cursor arrastrable, miniaturas con duración proporcional, pistas por capa, arrastre para reordenar y altura ajustable. | Seleccionar una celda actualiza el lienzo y la capa. Mover un cuadro arrastra su dibujo y su duración. |
| Personalizar la entrada | Ocho combinaciones de Ctrl, Mayús y Alt por tres botones. F1 muestra el editor y los atajos de teclado. Cada herramienta tiene una descripción junto a sus atajos. | Reasignar el clic derecho y volver a abrir el programa con la misma asignación. |
| Editar siluetas y color | Recta, rectángulo, elipse, píxel perfecto a 1 px, mover capa o selección y degradado cuantizado con tramado opcional. Paletas predefinidas y propias por proyecto. | El degradado respeta la región y sus colores extremos. Cambiar de paleta conserva el arte existente. |
| Componer capas | Duplicación a través de todas las poses, orden, opacidad, visibilidad, ajustes de tono, saturación, brillo y contraste. Fusión normal, multiplicar, trama, superponer o suma. | Cambiar el tono de una capa afecta la vista previa y la exportación. Al restablecer los efectos reaparecen los colores originales. |

## 3. Ampliación · Autoría, animación avanzada e integración

| Resultado | Función y dependencia | Criterio de aceptación |
| --- | --- | --- |
| Estudiar el movimiento durante la edición | Piel de cebolla con hasta ocho referencias anteriores y ocho siguientes, composición con tintes o con colores originales, opacidad, capa actual y orden delante/detrás. | Cambiar la posición de la cebolla modifica la captura del editor. El PNG exportado conserva solo el arte. |
| Trabajar por segmentos | Etiquetas con nombre, color y extremos inclusivos. La reproducción y su vista previa respetan el rango seleccionado. La cebolla puede envolver el rango. Fusionar dos cuadros une sus píxeles por capa y conserva su duración total. | Reproducir una etiqueta de dos cuadros y observar únicamente esos índices. Tras fusionar, los rangos siguen siendo válidos. |
| Intercambiar con motores | Atlas de un personaje con todas sus animaciones, regiones, tiempos y etiquetas en JSON. Recurso Godot 4 SpriteFrames con tiempos individuales. | Cargar el recurso en AnimatedSprite2D y cotejar las regiones y los tiempos con el JSON. |
| Recuperar y automatizar | Borrador atómico por ventana, revisión del documento, lotes reversibles y MCP local compartido por la interfaz y el cliente de IA. | Leer desde MCP los píxeles pintados con el ratón. Un lote fallido conserva el estado de partida. |

### Selección y articulaciones en 0.3

| Resultado | Datos y operación | Criterio de aceptación |
| --- | --- | --- |
| Recuperar todos los cuadros al volver a mostrar una capa | La visibilidad pertenece al personaje. Inspector, biblioteca, lienzo, cebolla y miniaturas comparten texturas identificadas por la instantánea del proyecto que las generó. | Alternar cuatro veces el ojo de Dibujo en la caminata de Lumbre. Los cuatro cuadros tienen la misma visibilidad y la selección temporal se conserva. |
| Aplicar color dentro de una silueta | La sesión guarda un rectángulo o tramos inclusivos por fila. Marco, elipse, lazo, alfa y tolerancia de color generan la misma máscara. Lápiz, goma, formas, relleno, degradado y movimiento la consumen. | Degradar un anillo y conservar el centro y el exterior. Un relleno en una isla de la selección se detiene ante una interrupción. Una máscara vacía afecta a cero píxeles. |
| Fijar qué píxeles pertenecen a cada hueso | Captura por máscara exacta o por segmento con extremos redondeados y alcance en píxeles. El grupo se fija al vincular y se puede ampliar en cada cuadro. | Mover dos grupos vecinos, uno ligado por alcance y otro por una máscara de un píxel, y comprobar las coordenadas del píxel libre entre ellos. |
| Añadir una articulación a un dibujo animado | Un corte interior reparte el grupo de referencia, las correcciones y cada postura guardada. El hijo distal recibe los descendientes anteriores. Los pivotes conectan en la cuadrícula. | Dividir la pierna de Lumbre y cotejar los píxeles y las duraciones de todos sus cuadros. Resolver una nueva pose con los cuatro tramos. |
| Doblar una pata de forma reversible | El personaje conserva el grupo nombrado, capa, pivote, extremo y píxeles de referencia. Cada cuadro puede tener una posición, giro y corrección independientes. El arrastre previsualiza en memoria. La aplicación explícita entra en el historial. | Crear un segundo cuadro girado 90°, deshacer y rehacer. Al mover la pata reaparece el dibujo que había debajo. |
| Reutilizar píxeles retocados | Una postura guardada conserva los píxeles y el sistema de coordenadas en que se corrigieron. Las poses se rasterizan desde esa referencia por muestreo inverso y vecino más cercano. El atlas usa la misma celda compuesta que la pantalla. | Añadir un píxel al pie, borrar otro, guardar, reabrir, reutilizar la postura en un segundo clip y comparar el PNG exportado con el cuadro editado. |

Un grupo se vincula a una capa del personaje. Al dibujar sobre un grupo activo, los píxeles añadidos entran en la corrección de ese cuadro. Los fondos y las otras articulaciones conservan sus propios datos. Las poses copiadas mantienen sus grupos y los cuadros nuevos vacíos empiezan sin ellos. Una copia de capa recibe huesos independientes. El formato 3 conserva los píxeles rasterizados para el dibujo y la exportación, junto con el fondo y los grupos que permiten volver a posar la articulación.

### Edición del esqueleto en 0.4

| Resultado | Interacción y estado | Criterio de aceptación |
| --- | --- | --- |
| Dibujar una pierna de corrido | Una secuencia de puntos en la capa activa produce un hueso por tramo. Enter o Esc confirma los tramos ya marcados. Retroceso quita el último punto y Descartar trazo abandona el borrador. Continuar une una rama a la punta seleccionada. | Cuatro puntos producen tres huesos conectados y un paso de deshacer. Cancelar conserva las claves y el dibujo previo. |
| Ajustar una articulación en reposo | El origen y la punta se arrastran en Editar esqueleto. El origen de un hijo y la punta de su padre representan la misma articulación. | Mover la rodilla ajusta ambos tramos, conserva los otros extremos y mantiene los píxeles de los cuadros ya dibujados. |
| Identificar y cambiar los píxeles de un hueso | La máscara exacta usa los píxeles pintados de la capa activa, incluidos los grupos discontinuos. El alcance usa la distancia al tramo. El inspector muestra el número de píxeles vinculados y permite resaltarlos. | Reasignar el grupo conserva el aspecto del cuadro. Al posar, un píxel liberado queda en su posición. Deshacer recupera el vínculo anterior. |
| Posar un cuadro | La barra alterna Editar esqueleto y Posar. El hueso activo y el destino del retoque a lápiz son propiedades independientes. FK e IK comparten la previsualización y la acción de aplicar. | Aplicar en una copia añade un solo cuadro y conserva el original. |
| Reconocer herramientas y comandos | Cada herramienta usa un pictograma SVG integrado en el ejecutable y un tooltip. Archivo tiene nombre fijo. El título del proyecto y la navegación por sus personajes tienen su propio lugar. | Abrir o renombrar un proyecto conserva el rótulo Archivo. |

### Esqueleto y cinemática inversa

Cada hueso puede tener un padre y varios hijos dentro del personaje. Un vínculo sitúa el pivote del hijo en la punta del padre. La jerarquía admite ramas y capas distintas y valida que las uniones sean acíclicas. Eliminar la capa de un padre desvincula a los hijos que sobreviven. Al girar un tramo con FK, la rotación se propaga a sus descendientes. Los cuadros y las correcciones siguen editándose por separado.

El objetivo de IK controla el extremo del tramo seleccionado. Una cadena de dos huesos se resuelve mediante la ley de cosenos. Para cadenas más largas se alternan pasadas hacia el anclaje y hacia el objetivo mediante FABRIK. Se conservan las longitudes en coordenadas continuas y al aplicar la pose se redondean los pivotes a la cuadrícula y los giros a grados enteros. La flexión admite el lado actual, izquierda o derecha. [FABRIK, Aristidou y Lasenby](https://www.andreasaristidou.com/publications/papers/FABRIK.pdf)

El radio de influencia pertenece a la unión. Dentro del radio, un peso suave combina los giros del padre y del hijo según la distancia al pivote. El muestreo inverso conserva los colores de la paleta. Las pruebas cubren extremos alcanzables e inalcanzables, las dos direcciones de flexión, la continuidad del pivote, el rechazo de ciclos y la equivalencia entre vista previa, pose aplicada y proyecto reabierto.

### Distribución del editor

La barra situada sobre el lienzo presenta los controles de la herramienta activa. Marco, lazo y selector mágico comparten los modos Nueva, Sumar, Restar e Intersecar. Con Lazo mágico, el contorno dibujado se combina con el alfa de la capa y después con la selección anterior. En una ventana estrecha, las opciones pasan a una segunda fila sobre el lienzo y los controles menos frecuentes se agrupan en un menú. [Barra contextual de Aseprite](https://aseprite.org/docs/context-bar/) · [Selecciones de Krita](https://docs.krita.org/en/user_manual/selections.html)

La biblioteca navega del proyecto a sus carpetas, sprites, poses base y clips. Cada rama puede plegarse. El inspector agrupa las propiedades de la capa, la animación, las referencias de cebolla y el hueso. La barra de herramientas, el inspector, la línea de tiempo y el cliente MCP leen la misma selección del documento. Un cambio de herramienta de dibujo conserva la sección elegida del inspector. [Paneles del editor de Godot](https://docs.godotengine.org/en/stable/getting_started/introduction/first_look_at_the_editor.html) · [Inspector de Godot](https://docs.godotengine.org/en/stable/tutorials/editor/inspector_dock.html)

## Entidades y relaciones

| Entidad | Propiedades y reglas | Propietario |
| --- | --- | --- |
| Proyecto | Versión del formato, nombre, carpetas con identificador y padre opcional, tamaño predeterminado para sprites nuevos, hasta 64 paletas con nombre, una activa, hasta 256 muestras por paleta y categorías opcionales y sprites ordenados. | Archivo `.pixelcraft` |
| Personaje | Nombre, ancho y alto fijos en píxeles, capas ordenadas de fondo a frente, una pose base y clips. | Proyecto |
| Capa | Nombre, visibilidad, opacidad de 0 a 255, mezcla y ajustes de color. Su posición identifica una celda en cada pose del mismo personaje. | Personaje |
| Clip | Nombre único en el personaje, hasta 32 etiquetas y uno o más fotogramas ordenados. | Personaje |
| Fotograma | Duración en ms y una celda por capa. Los proyectos anteriores pueden incluir una fase opcional. Copiar crea una versión que se puede editar por separado. | Pose base o clip |
| Celda | Píxeles RGBA, del extremo superior izquierdo por filas. Transparencia real y dimensiones del personaje. | Fotograma y capa |
| Etiqueta | Nombre único del clip, primer y último índice inclusivos, color RGB. | Clip |
| Selección | Personaje, base o clip, fotograma y capa activa. El cambio de selección actualiza las vistas en conjunto. | Sesión de edición |

## Comunicación entre componentes

La biblioteca selecciona el contexto de trabajo. El lienzo envía un trazo completo como un comando. El núcleo en Rust aplica el cambio, lo valida y publica el proyecto y la selección resultantes. La línea de tiempo, el inspector, las miniaturas y la vista previa leen esos mismos datos. La paleta ofrece muestras a cualquier personaje. Los colores ya pintados conservan su valor RGBA.

El inspector de animación, la selección de celdas y las etiquetas editan los mismos cuadros. La piel de cebolla, el patrón de transparencia y la cuadrícula son ayudas del lienzo. El exportador compone únicamente las capas visibles del personaje. Una animación derivada conserva una copia de la pose en el momento de crearla. Los cambios posteriores en la base sirven a los clips nuevos.

La aplicación de escritorio se escribe en Rust. El mismo ejecutable dibuja la interfaz nativa con egui, abre los diálogos del sistema y puede actuar como servidor MCP por entrada y salida estándar. El modelo, el historial y el compositor se comparten entre el lienzo y la IA. El ejecutable incorpora el arte editable del ejemplo.

## Contratos de implementación

| Componente | Entrada y salida | Regla comprobable |
| --- | --- | --- |
| Modelo y edición | Proyecto, selección y operación → selección resultante y proyecto validado | 1–128 px por lado, 1–64 personajes, hasta 64 clips por personaje, 1–128 cuadros por clip, hasta 16 capas y 16 MiB de píxeles lógicos por documento. Un archivo inválido conserva el documento abierto. |
| Historial | Un trazo, una operación o un lote → una entrada | Hasta 48 entradas de deshacer. Las celdas de las copias comparten almacenamiento hasta su primera modificación. Editar después de deshacer inicia una nueva rama del historial. |
| Lienzo | Entrada de puntero, herramienta y selección → comando de edición | La cuadrícula, la selección y las referencias visuales se dibujan solo en el editor. Las referencias toman sus imágenes del mismo compositor que el sprite. Las etiquetas conservan sus posiciones temporales al reordenar cuadros y se ajustan al insertar, quitar o fusionar. |
| Reproducción | Lista ordenada de duraciones → sucesión cíclica de cuadros | Cada duración se expresa entre 20 y 10 000 ms. Pausar permite editar el cuadro visible. La vista previa pequeña tiene reproducción independiente. |
| Recuperación | Proyecto y selección válida → borrador local | Se escribe primero un temporal y se sustituye el archivo terminado. Las ventanas simultáneas tienen borradores separados. |
| Exportación | Personaje, alcance, columnas y opción Godot → carpeta de archivos | Los casos son cuadro, clip y personaje. El exportador termina la carpeta antes de publicarla. Repetir la exportación crea otra carpeta. |
| Autoría por IA | JSON-RPC por stdio → herramientas MCP tipadas | El editor aplica los comandos en su hilo de edición. Si se informa una revisión esperada y el documento cambió, el lote devuelve un error. Cada resultado visual se obtiene de los píxeles reales. |

## Verificación de la entrega en Windows

| Recorrido | Resultado observado |
| --- | --- |
| Edición en la ventana | Dibujar una línea de cuatro píxeles en la base, crear una caminata, seleccionar la línea en el segundo cuadro y arrastrarla. El cliente MCP leyó las cuatro coordenadas nuevas. Deshacer desde el editor restauró las originales. |
| Recuperación y guardado | Interrumpir la aplicación con un proyecto sin guardar, volver a abrirla y guardar desde el diálogo nativo. El archivo recuperado conservó los dos cuadros y los píxeles comprobados. |
| Cliente de IA | El SDK de MCP descubrió las 13 herramientas y obtuvo tanto los píxeles como una captura de la ventana. Las pruebas en Rust ejercitan la edición por lotes, la revisión del documento, el historial y la exportación. |
| Motor de juego | Godot 4.6.2 cargó el recurso exportado en un `AnimatedSprite2D`. Se reprodujeron tres animaciones y se cotejaron las regiones y duraciones de sus diez cuadros con el manifiesto. |

En el ejecutable 0.2 se comprobó el arranque maximizado en Windows, la combinación de borrador y cuentagotas, la reasignación del botón derecho, el ajuste de seis cuadros a 1 000 ms y la reproducción de una etiqueta de dos cuadros. El formato de proyecto 2 abre los documentos de la versión 1 con efectos neutros, sin etiquetas y con las muestras originales.

En la versión 0.3 se alternó cuatro veces el ojo sobre la caminata de Lumbre y se compararon los cuatro cuadros RGBA y las miniaturas restauradas. En la ventana nativa, el lazo mágico sumó dos partes de un anillo, la resta recuperó la máscara inicial y el degradado conservó el hueco. El clic derecho subdividió la pierna sin alterar el dibujo de los tres cuadros. También se probó la navegación de la biblioteca entre la animación Reposo de Lumbre y la pose base de Musgo, y la barra contextual con el editor maximizado y en una ventana de 1212 × 763 píxeles de contenido.

En 0.4, las pruebas de entrada recorren los controles visibles del editor con eventos de puntero y teclado. Trazan una cadena, corrigen una unión compartida, crean una rama, descartan un trazo, vinculan un píxel mediante el lazo y aplican una pose en un cuadro nuevo. La comparación RGBA cubre la selección, los píxeles liberados y los dibujos de cuadros anteriores. Otra prueba abre Archivo, renombra el proyecto y vuelve a encontrar los mismos comandos.

Las pruebas funcionales cubren el editor y sus archivos. La facilidad de aprendizaje queda pendiente de una prueba de uso con artistas.

### Organización y dibujo en la versión 0.5

| Resultado | Datos, comportamiento y relaciones | Comprobación |
| --- | --- | --- |
| Saber dónde se aplicará una acción | El proyecto contiene carpetas anidadas. El sprite tiene una carpeta opcional y posee la base, las animaciones y la pila de capas. Cada menú parte de su fila y cada diálogo muestra la ruta de su destino. El encabezado identifica sprite y animación, la barra de estado identifica cuadro y capa. | Desde Tomate, usar el + de otro sprite. El diálogo nombra ese otro sprite y al aceptar aparece allí su animación. |
| Reordenar sin perder trabajo | El arrastre usa la misma operación reversible de biblioteca, inspector, línea de tiempo y MCP. Al trasladar un clip entre sprites del mismo tamaño, el editor reconcilia capas y huesos utilizados. Conserva la composición de ambos sprites y rechaza conflictos de nombres, propiedades u orden antes de aplicar el traslado. | Comparar píxeles, claves, etiquetas y tiempos del clip trasladado y de la pose base. Deshacer y volver a abrir. |
| Ver exactamente qué está seleccionado | El contorno sigue los lados expuestos de la máscara de píxeles. Conserva islas diagonales independientes y bucles interiores. El renderer reutiliza los contornos mientras la máscara sea la misma y avanza los guiones con el reloj del editor. | Probar las 512 máscaras de 3 × 3 píxeles y fotografiar una misma selección en dos instantes. |
| Controlar el alcance de una articulación | Cada tramo tiene radio en origen y punta de 0 a 64 px. El perfil interpola el ancho y usa terminaciones redondas, rectas, cuadradas o un perfil elíptico. El inspector indica qué extremo editar. Vincular área emplea la misma prueba geométrica que la visualización. Selección exacta usa la máscara rasterizada. | Capturar más píxeles cerca de una rodilla ancha que en la punta. Subdividir e interpolar el radio de la nueva unión. |
| Organizar colores por proyecto | Cada categoría referencia colores de la paleta activa. Una muestra puede quedar sin categoría. La paleta guardada incluye sus categorías y orden. Quitar una categoría conserva sus muestras. | Arrastrar un color, guardar la paleta, cambiar a otro banco y recuperar nombres, posiciones y muestras. |
| Pintar a través de una costura | Mosaico repite la vista en X, Y o ambos. El trazo se rasteriza en coordenadas continuas y regresa a la celda original mediante módulo. Relleno, formas, selección, degradado y píxel perfecto respetan la máscara y los ejes habilitados. Espejo y simetría radial comparten un centro de medio píxel. | Cruzar desde la columna 14 a la 17 en un tile de 16 px. Solo cambian 14, 15, 0 y 1. El archivo exportado conserva un único tile. |
| Empezar a la escala adecuada | El proyecto guarda las dimensiones de creación. Los presets cuadrados y los campos independientes de ancho y alto comparten el rango 1 a 128 px. El botón central desplaza el lienzo en los dos ejes, incluso al ajustar a ventana. | Crear un proyecto rectangular, crear otro sprite y comprobar el tamaño propuesto. Desplazar el lienzo y volver a centrar. |

El formato 4 abre proyectos de las versiones 1, 2 y 3. Los sprites anteriores aparecen en la raíz y las paletas anteriores aparecen sin categorías. Los huesos que tenían un único alcance lo usan como radio en ambos extremos. Los colores y los dibujos del archivo conservan sus valores.

La vista de mosaico y los ejes de espejo toman como referencia las convenciones del editor de sprites. [Modo mosaico de Aseprite](https://aseprite.org/docs/tiled-mode/) · [Simetría de Aseprite](https://www.aseprite.org/docs/symmetry/)

### Acciones de dibujo, paletas y cuadros en la versión 0.6

| Resultado | Implementación y alcance | Comprobación |
| --- | --- | --- |
| Elegir el patrón antes de dibujar | Radial, Espejo y Mosaico tienen botones independientes en la cabecera. Cada uno muestra su estado. Radial y Espejo comparten el centro, definido en medios píxeles. Las guías se dibujan sobre la vista. | Activar cuatro sectores, espejo vertical y mosaico en ambos ejes. Ajustar la ventana desde la esquina conserva el dibujo y los tres modos. |
| Conocer el destino antes de soltar un cuadro | Cada mitad de una miniatura identifica un hueco de inserción. La miniatura flotante muestra el cambio de puesto. La banda de destino atraviesa las pistas. En los bordes se desplaza el tiempo visible. | Mover el primero al final y de vuelta. Comprobar dibujos por capa, duración, selección y Deshacer. Esc, soltar fuera del panel y una revisión externa cancelan el arrastre. |
| Organizar y editar paletas por su nombre | El proyecto guarda una colección ordenada y el índice de la paleta activa. Cada fila tiene acciones propias. Los colores y las categorías pertenecen a una paleta. Una transferencia valida el destino antes de modificar el origen. | Crear dos paletas, añadir muestras desde el + de una fila inactiva, mover una categoría completa, guardar y reabrir. Si ya existe una categoría con ese nombre, ambas paletas conservan su contenido. |

El formato 5 conserva los bancos guardados de los formatos anteriores y las muestras que estuvieran en uso. Si esas muestras diferían de los bancos guardados, se recuperan en su propia paleta. La numeración visual puede empezar en 0 o en 1. Los comandos de edición siguen recibiendo índices desde cero.

La herramienta de simetría dispone de un sitio fijo en la barra de opciones, siguiendo la convención de acceso directo a simetría de Photoshop. [Pintar patrones simétricos en Photoshop](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/create-fill-with-patterns/paint-symmetrical-patterns.html)

### Referencias de diseño

El uso de resultados comprobables y contratos por funcionalidad adapta el enfoque de desarrollo por resultados. [ODD y SDD](https://github.com/klappy/klappy.dev/blob/main/odd/odd-compared.md)

La estructura de pistas y la comparación entre poses toman como referencias la línea de tiempo y las opciones de piel de cebolla de Aseprite. [Línea de tiempo](https://aseprite.org/docs/timeline/) · [Piel de cebolla](https://aseprite.org/docs/onion-skinning/)

La integración con Godot representa la duración relativa de cada cuadro con respecto a la velocidad del clip. [SpriteFrames de Godot](https://docs.godotengine.org/en/stable/classes/class_spriteframes.html)
