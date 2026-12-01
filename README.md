<h1 align="center"><img src="icons/icon.png" width="40" height="40" alt=""> Pixel Craft</h1>

<p align="center">Editor de pixel art en Rust para dibujar personajes, animarlos cuadro a cuadro y llevarlos a tu juego.</p>

<p align="center">
  <strong><a href="https://github.com/migueltico/pixel-craft/releases/latest/download/Pixel-Craft-Windows-x64.zip">Descargar para Windows x64</a></strong>
  &nbsp;·&nbsp; <a href="docs/control-ia.md">Control por IA</a>
  &nbsp;·&nbsp; <a href="docs/diseno.md">Diseño del editor</a>
</p>

![Pixel Craft con el zorro Lumbre en el lienzo, los personajes a la izquierda y la caminata en la línea de tiempo](docs/editor.png)

## Probá la caminata de Lumbre

<img align="right" src="docs/caminata.png" width="144" height="144" alt="Lumbre camina en un bucle de cuatro cuadros">

1. Extraé el ZIP y abrí **Pixel Craft.exe**. El proyecto de ejemplo **Bosque de Ámbar** trae tres personajes editables. Podés volver a él desde el menú con el nombre del proyecto eligiendo **Abrir ejemplo**.
2. En la biblioteca, elegí **Lumbre → Caminata** y tocá **Espacio**. La animación que ves aquí usa los mismos cuatro cuadros del editor. Cada uno dura 125 ms y el paso completo dura medio segundo.
3. Pausá con **Espacio**, elegí el segundo cuadro y pulsá **O**. La piel de cebolla te deja ver dónde estaba la pata en la pose anterior mientras dibujás la siguiente.
4. Para probar otra marcha, elegí la **pose base** de Lumbre y usá **Crear animación**. La nueva secuencia tiene sus propios cuadros. Podés volver a la caminata original desde la biblioteca.

## El espacio de trabajo

La **Biblioteca** muestra cada personaje como una rama. Desplegala para abrir su **Pose base** y sus animaciones. El menú **Añadir** crea personajes y animaciones e importa sprites. Los archivos se guardan desde la barra principal.

La barra sobre el lienzo cambia con la herramienta. Con el **selector mágico (W)** elegí **Lazo mágico** y **Sumar** o **Restar** antes de rodear los píxeles. En ventanas estrechas, la forma se elige en el desplegable de la misma barra. **Opciones** reúne las acciones sobre la selección.

El **Inspector** tiene vistas de **Capas**, **Animación**, **Cebolla** y **Huesos**. En **Capas**, el ojo controla la visibilidad y la fila activa determina qué opacidad y efectos editás. **Organizar** permite renombrar, duplicar o reordenar esa capa. La vista previa tiene su propio espacio plegable bajo las propiedades.

## Dibujar

| En el lienzo | Acción inicial |
| --- | --- |
| Clic izquierdo y arrastrar | Dibujar con la herramienta seleccionada |
| Clic derecho y arrastrar | Borrar al dibujar. Con **Huesos (K)**, un clic derecho sobre un tramo permite insertar una articulación. |
| Ctrl + clic derecho | Tomar el color visible y seguir con la herramienta anterior |
| Mayús + clic izquierdo y arrastrar | Trazar una línea entre dos puntos |
| Clic central y arrastrar | Desplazar el lienzo ampliado |

**F1 → Ratón** permite reasignar los botones y sus modificadores. **Guardar atajos** conserva esa configuración entre proyectos. Al dejar el puntero sobre una herramienta ves su función, su tecla y los gestos asignados.

- **Trazo y formas.** Activá **Píxel perfecto** con el lápiz o la goma de 1 px. Usá **L**, **R** y **U** para líneas, rectángulos y elipses.
- **Selección y movimiento.** **M** delimita una región. **V** desplaza sus píxeles o el dibujo de la capa si trabajás sin selección.
- **Color.** El clic izquierdo sobre una muestra elige el color principal y el derecho elige el secundario. **X** los intercambia. **D** crea un degradado con niveles y tramado ajustables. El botón **+** añade una muestra. En **Paletas** podés cambiar de paleta o guardar la tuya en el proyecto.

## Seleccionar y aplicar un degradado

| Herramienta | Gesto |
| --- | --- |
| **Marco (M)** | Arrastrá para seleccionar un rectángulo o elegí **Elipse** sobre el lienzo para rodear un ojo o una pelota. |
| **Lazo (Q)** | Dibujá el contorno a mano alzada y soltá para cerrarlo. |
| **Selector mágico (W)** | Elegí **Marco**, **Elipse** o **Lazo mágico** sobre el lienzo y rodeá la zona. Solo se seleccionan los píxeles pintados, incluso si están separados. Los huecos transparentes quedan libres. |
| **Selección por color (C)** | Tocá una muestra en el lienzo y ajustá la tolerancia con la rueda o el deslizador. **Acumular muestras** añade más colores. Podés limitar la búsqueda a la selección anterior. |

Para sombrear un ojo, rodealo con **Q**, elegí **Opciones → Solo pintados** si querés respetar sus huecos, y pulsá **D**. Arrastrá en la dirección de la luz. El borde naranja marca los píxeles que pueden cambiar. **Sumar**, **Restar** e **Intersecar** permiten afinar la selección. **Esc** la quita.

## Esqueletos e IK

Para probar la cinemática inversa, abrí el menú con el nombre del proyecto y elegí **Abrir ejemplo de IK**. Lumbre ya tiene muslo, pierna y pie conectados. En **Objetivo (IK)**, arrastrá el extremo del pie y elegí **Aplicar aquí** o **+ Cuadro con pose**.

![Lumbre con una cadena de tres huesos, el radio de influencia del tobillo y el inspector de IK](docs/esqueleto-ik.png)

### Armar tu propia articulación

1. Rodeá la parte que querés mover, por ejemplo la pata desde la rodilla hasta el pie. Elegí **Vincular hueso**, escribí un nombre y arrastrá en el lienzo desde la rodilla hasta la punta del pie. Pulsá **Crear hueso**.
2. Con **Huesos (K)**, arrastrá la punta para girar o el pivote para trasladar. Podés ajustar **X**, **Y** y **Giro** en el inspector. **Aplicar aquí** guarda la pose en el cuadro actual. **+ Cuadro con pose** conserva ese cuadro y aplica el cambio en una copia.
3. Usá **Retocar con lápiz** para añadir, recolorear o borrar píxeles del hueso. Al volver a girarlo, esos retoques viajan con él. **Terminar** devuelve la edición a la capa completa.
4. En **K**, abrí **Guardar una postura**, escribí el nombre y pulsá **Guardar postura**. En otra animación del mismo personaje, elegí el mismo hueso y la postura guardada, ubicá el pivote y aplicá.

Para vincular una pieza por proximidad, elegí **Nuevo hueso → Área del hueso** en la barra superior. En **Huesos**, ajustá **Alcance px**, nombrá el grupo y arrastrá del pivote a la punta. El contorno naranja marca el área de captura. **Selección exacta** vincula únicamente los píxeles de la máscara que dibujaste. **Píxeles vinculados → Incorporar píxeles** permite ampliar un grupo en el cuadro activo.

Con **K**, hacé **clic derecho sobre el tramo** donde querés una articulación. Ajustá la posición si hace falta, nombrá el segundo hueso y pulsá **Insertar**. Los dos tramos comparten el pivote nuevo. La operación conserva los dibujos y tiempos de todos los cuadros y se puede deshacer.

Para encadenar piezas, elegí un **Padre** al crear el siguiente hueso. El pivote del hijo se une al extremo del padre, incluso entre capas. Si ambos están en la misma capa, el hijo puede tomar píxeles de la selección del padre según la distancia a cada tramo. En **Unión con el padre**, **Influencia px** ajusta la transición de giro cerca de la unión. Con cero, la pieza gira rígidamente.

**Giro (FK)** mueve un hueso y sus descendientes. **Objetivo (IK)** mueve el extremo de una cadena con el anclaje fijo. Elegí cuántos huesos participan y hacia qué lado se flexiona. Si el objetivo está fuera del alcance, la cadena se extiende conservando la longitud de sus tramos.

La rotación toma los colores originales por vecino más cercano. El pivote funciona como articulación fija y cada cuadro conserva sus píxeles editables. El formato `.pixelcraft` 3 abre proyectos de las versiones 1 y 2.

## Animación y capas

| Para | En el editor |
| --- | --- |
| Mostrar u ocultar una capa | El ojo del inspector y el de la pista actúan sobre la misma capa en todos los cuadros. Un punto atenuado en la pista indica que la celda contiene dibujo oculto. |
| Ajustar el ritmo | En **Configurar animación**, indicá la cantidad de cuadros, la duración total o los FPS. Podés repartir el tiempo por igual, conservar las proporciones o editar un cuadro individual. |
| Trabajar con poses | Cada columna de la línea de tiempo ocupa el tiempo real de su cuadro. Elegí una celda para activar el cuadro y la capa, arrastrá una miniatura para reordenar o recorré la regla para revisar un instante. El borde superior ajusta la altura del panel. |
| Repetir una parte | Marcá el inicio y el fin con una etiqueta en **Bucle**. **Espacio** reproduce ese tramo. **Animación completa** vuelve al clip entero. |
| Comparar siluetas | En **Cebolla**, elegí cuántos cuadros anteriores y siguientes ver, su tinte y opacidad, si van delante o detrás del sprite y si siguen la etiqueta. También podés aislar la capa activa o ver las referencias con sus colores originales. |
| Combinar dos cuadros | **Fusionar con el siguiente** superpone el arte por capa y suma las dos duraciones. |
| Ajustar el color de una capa | Duplicá o reordená capas y probá tono, saturación, brillo, contraste o cinco modos de fusión. Los efectos se pueden reajustar y los píxeles de origen se conservan. |

<details>
  <summary>Ver los tintes y controles de piel de cebolla</summary>

  ![Inspector de piel de cebolla con los controles de referencias, posición, tinte y opacidad](docs/cebolla.png)
</details>

## Llevar los sprites a tu juego

**Guardar** conserva el proyecto editable en un archivo `.pixelcraft`. Con **Exportar** podés sacar un cuadro, un clip o las animaciones de un personaje.

| Archivo exportado | Uso |
| --- | --- |
| `sprites.png` | Atlas de los cuadros con transparencia |
| `animaciones.json` | Regiones del atlas, duraciones en milisegundos y etiquetas para tu motor |
| `animaciones.tres` | Recurso opcional `SpriteFrames` para Godot 4 |

En Godot, copiá la carpeta exportada dentro de tu proyecto y, una vez importado el PNG, asigná `animaciones.tres` a la propiedad **Sprite Frames** de un `AnimatedSprite2D`.

## Editar con una IA

El botón **IA** copia la configuración MCP de la ventana abierta para pegarla en tu cliente. El agente puede leer un cuadro como imagen, pintar sobre una capa, editar la línea de tiempo y exportar el resultado. Los cambios aparecen en el editor y comparten el historial de deshacer.

> «A partir de la pose base de Lumbre, creá una segunda caminata de cuatro cuadros y cambiá solo las patas. Mostrame las poses antes de exportar».

El mismo ejecutable admite `--mcp --headless` para trabajar en un borrador independiente en segundo plano. La documentación incluye los argumentos, las coordenadas y ejemplos de edición. [Consultar el contrato MCP](docs/control-ia.md)

## Compilar desde el código

Ejecutá estos comandos desde la raíz del repositorio con Rust y Cargo instalados.

```sh
cargo run --release --locked
cargo test --release --locked
```

La interfaz nativa está escrita en Rust con egui y eframe. El ejecutable incorpora el arte del ejemplo y acepta un archivo `.pixelcraft` como primer argumento. La variable `PIXEL_CRAFT_DATA_DIR` permite elegir dónde guardar los borradores y las sesiones.

<details>
  <summary>Incluir la prueba de escritorio en Windows</summary>

  En PowerShell, ejecutá la suite con su propio directorio de datos. La prueba deja las capturas y el atlas en `target/verificacion`.

  ```powershell
  $env:PIXEL_CRAFT_DATA_DIR = Join-Path $PWD 'target/verificacion/datos'
  cargo test --release --locked -- --include-ignored
  Remove-Item Env:PIXEL_CRAFT_DATA_DIR
  ```
</details>

Las tres etapas del proyecto, las relaciones entre biblioteca, lienzo y línea de tiempo, y los criterios de aceptación se describen en la especificación. [Diseño ODD/SDD](docs/diseno.md)
