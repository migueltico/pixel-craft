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

## Entidades y relaciones

| Entidad | Propiedades y reglas | Propietario |
| --- | --- | --- |
| Proyecto | Versión del formato, nombre, paleta activa, hasta 32 paletas propias y personajes ordenados. | Archivo `.pixelcraft` |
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

Las pruebas funcionales cubren el editor y sus archivos. La facilidad de aprendizaje queda pendiente de una prueba de uso con artistas.

### Referencias de diseño

El uso de resultados comprobables y contratos por funcionalidad adapta el enfoque de desarrollo por resultados. [ODD y SDD](https://github.com/klappy/klappy.dev/blob/main/odd/odd-compared.md)

La estructura de pistas y la comparación entre poses toman como referencias la línea de tiempo y las opciones de piel de cebolla de Aseprite. [Línea de tiempo](https://aseprite.org/docs/timeline/) · [Piel de cebolla](https://aseprite.org/docs/onion-skinning/)

La integración con Godot representa la duración relativa de cada cuadro con respecto a la velocidad del clip. [SpriteFrames de Godot](https://docs.godotengine.org/en/stable/classes/class_spriteframes.html)
