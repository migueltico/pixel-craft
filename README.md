<h1 align="center"><img src="icons/icon.png" width="40" height="40" alt=""> Pixel Craft</h1>

<p align="center">Editor de pixel art en Rust para dibujar sprites, animarlos cuadro a cuadro y llevarlos a tu juego.</p>

<p align="center">
  <strong><a href="https://github.com/migueltico/pixel-craft/releases/latest/download/Pixel-Craft-Windows-x64.zip">Descargar para Windows x64</a></strong>
  &nbsp;·&nbsp; <a href="docs/control-ia.md">Control por IA</a>
  &nbsp;·&nbsp; <a href="docs/diseno.md">Diseño del editor</a>
</p>

![Pixel Craft con el zorro Lumbre en el lienzo, los sprites a la izquierda y la caminata en la línea de tiempo](docs/editor.png)

## Probá la caminata de Lumbre

<img align="right" src="docs/caminata.png" width="144" height="144" alt="Lumbre camina en un bucle de cuatro cuadros">

1. Extraé el ZIP y abrí **Pixel Craft.exe**. El proyecto de ejemplo **Bosque de Ámbar** trae tres sprites editables. Podés volver a él desde **Archivo → Abrir ejemplo**.
2. En la biblioteca, elegí **Fauna → Lumbre → Caminata** y tocá **Espacio**. La animación que ves aquí usa los mismos cuatro cuadros del editor. Cada uno dura 125 ms y el paso completo dura medio segundo.
3. Pausá con **Espacio**, elegí el segundo cuadro y pulsá **O**. La piel de cebolla te deja ver dónde estaba la pata en la pose anterior mientras dibujás la siguiente.
4. Para probar otra marcha, elegí la **pose base** de Lumbre y usá **Crear animación**. La nueva secuencia tiene sus propios cuadros. Podés volver a la caminata original desde la biblioteca.

## El espacio de trabajo

En **Biblioteca**, el **+** del proyecto o de una carpeta crea ahí un sprite, importa un PNG o añade una subcarpeta. El **+** de un sprite crea una animación a partir de su **Pose base**. También podés usar el clic derecho sobre la fila. Cada diálogo muestra su destino. Por ejemplo, **Mi granja / Cultivos / Tomate** al crear una animación para Tomate.

El encabezado del lienzo muestra el sprite y su pose o animación. Abajo figuran la capa activa y el número de cuadro. Arrastrá sprites entre carpetas, animaciones entre filas y capas por su nombre en el inspector o en la línea de tiempo.

La barra sobre el lienzo cambia con la herramienta. Con el **selector mágico (W)** elegí **Lazo mágico** y **Sumar** o **Restar** antes de rodear los píxeles. En ventanas estrechas, la forma se elige en el desplegable de la misma barra. **Opciones** reúne las acciones sobre la selección.

El **Inspector** tiene vistas de **Capas**, **Animación**, **Cebolla** y **Huesos**. En **Capas**, el ojo controla la visibilidad y la fila activa determina qué opacidad y efectos editás. **Organizar** permite renombrar, duplicar o reordenar esa capa. La vista previa tiene su propio espacio plegable bajo las propiedades.

## Dibujar

| En el lienzo | Acción inicial |
| --- | --- |
| Clic izquierdo y arrastrar | Dibujar con la herramienta seleccionada |
| Clic derecho y arrastrar | Borrar al dibujar. Con **Huesos (K)**, un clic derecho sobre un tramo permite insertar una articulación. |
| Ctrl + clic derecho | Tomar el color visible y seguir con la herramienta anterior |
| Mayús + clic izquierdo y arrastrar | Trazar una línea entre dos puntos |
| Clic central y arrastrar | Desplazar el lienzo en cualquier nivel de zoom |

**F1 → Ratón** permite reasignar los botones y sus modificadores. **Guardar atajos** conserva esa configuración entre proyectos. Al dejar el puntero sobre una herramienta ves su función, su tecla y los gestos asignados.

- **Trazo y formas.** Activá **Píxel perfecto** con el lápiz o la goma de 1 px. Usá **L**, **R** y **U** para líneas, rectángulos y elipses.
- **Selección y movimiento.** **M** delimita una región. **V** desplaza sus píxeles o el dibujo de la capa si trabajás sin selección.
- **Color.** El clic izquierdo sobre una muestra elige el color principal y el derecho elige el secundario. **X** los intercambia. **D** crea un degradado con niveles y tramado ajustables. El **+** de **Paleta** añade muestras y categorías. Arrastrá los colores a **Cielo**, **Césped** o las categorías que creés. El banco del proyecto guarda hasta 256 colores por paleta. El divisor sobre la paleta ajusta su altura.

## Dibujar tiles y simetrías

En **Lienzo → Mosaico** elegí **X**, **Y** o **X e Y**. Podés pintar o seleccionar sobre las copias vecinas y atravesar la costura en un solo gesto. El marco naranja delimita el tile que se guarda y exporta. **Espejo** refleja el trazo y **Simetría radial** lo repite en 2, 4 u 8 sectores. Podés desplazar el centro en pasos de medio píxel.

Al crear un proyecto elegí el tamaño inicial y la paleta. Hay lienzos cuadrados de 8, 16, 24, 32, 48, 64, 96 y 128 px. También podés escribir un ancho y un alto distintos. Los sprites nuevos parten del tamaño de ese proyecto. Para cambiarlo, abrí el menú de la raíz y elegí **Tamaño para sprites nuevos**.

## Seleccionar y aplicar un degradado

| Herramienta | Gesto |
| --- | --- |
| **Marco (M)** | Arrastrá para seleccionar un rectángulo o elegí **Elipse** sobre el lienzo para rodear un ojo o una pelota. |
| **Lazo (Q)** | Dibujá el contorno a mano alzada y soltá para cerrarlo. |
| **Selector mágico (W)** | Elegí **Marco**, **Elipse** o **Lazo mágico** sobre el lienzo y rodeá la zona. Solo se seleccionan los píxeles pintados, incluso si están separados. Los huecos transparentes quedan libres. |
| **Selección por color (C)** | Tocá una muestra en el lienzo y ajustá la tolerancia con la rueda o el deslizador. **Acumular muestras** añade más colores. Podés limitar la búsqueda a la selección anterior. |

Para sombrear un ojo, rodealo con **Q**, elegí **Opciones → Solo pintados** si querés respetar sus huecos, y pulsá **D**. Arrastrá en la dirección de la luz. El contorno animado blanco y negro recorre las islas seleccionadas y sus huecos. **Sumar**, **Restar** e **Intersecar** permiten afinar la selección. **Esc** la quita.

![Contorno animado de la selección sobre la pata de Lumbre](docs/seleccion.gif)

## Esqueletos e IK

Abrí **Archivo → Abrir ejemplo de IK** para probar la pata articulada de Lumbre. Con **Huesos (K)**, la barra sobre el lienzo alterna entre **Editar esqueleto** y **Posar**.

### Trazar y ajustar una cadena

1. En **Editar esqueleto**, hacé clic donde nace el hueso y luego en la rodilla, el tobillo y la punta del pie. También podés arrastrar desde el origen hasta la primera articulación y continuar con clics.
2. **Enter** o **Esc** guarda los tramos en los que ya hiciste clic y quita la prolongación que sigue al puntero. **Retroceso** quita el último punto. **Descartar trazo** abandona toda la cadena en curso. Podés darles un nombre antes de terminar.
3. Hacé clic en un extremo para resaltarlo. Arrastralo o ajustá sus coordenadas **X** e **Y** en el inspector. Los tramos que comparten esa articulación continúan unidos y los extremos restantes conservan su lugar. Los dibujos de las poses guardadas se conservan.
4. Elegí un tramo y pulsá **Continuar** para crear una rama desde su punta. Para insertar una articulación entre dos puntos existentes, hacé clic derecho sobre el tramo. **Propiedades del hueso** permite renombrarlo, cambiar su padre o ajustar la influencia de la unión.

![Edición del esqueleto de Lumbre con el tramo y sus píxeles vinculados en el inspector](docs/esqueleto-edicion.png)

### Decidir qué píxeles mover

- **Selección exacta**. Seleccioná el hueso y pulsá **Elegir con lazo**. Rodeá los píxeles de la capa y pulsá **Vincular selección**. También podés dibujar la máscara con cualquier selector antes de pulsar **K**. El vínculo reemplaza el grupo del hueso en el cuadro activo. **Mostrar vínculo** resalta sus píxeles y muestra cuántos tiene.
- **Área del hueso**. Seleccioná **Origen**, **Punta** o **Tramo**, ajustá los radios y elegí el perfil redondo, recto, cuadrado o elíptico. El contorno naranja muestra los píxeles dentro del perfil. Pulsá **Vincular área**. El alcance decide qué píxeles se capturan. **Influencia px** decide cómo se doblan cerca del pivote.
- **Una selección para toda la cadena**. Dibujá la máscara antes de crear los tramos. Al pulsar **Enter**, cada píxel pintado de la máscara queda vinculado al tramo más cercano. Así podés seleccionar una pata completa una sola vez.

### Posar y retocar

En **Posar**, **Giro (FK)** rota un hueso y sus descendientes. **Objetivo (IK)** dobla la cadena al arrastrar su extremo. El inspector permite ajustar el número de tramos y el sentido de flexión. Arrastrar la raíz traslada el conjunto.

**Aplicar aquí** guarda la pose en el cuadro actual. **+ Cuadro con pose** la guarda en una copia. Podés usar **Retocar con lápiz** para ajustar píxeles de ese hueso en ese cuadro y **Guardar una postura** para reutilizarlos en otra animación del sprite.

![Lumbre en modo Posar con el control de objetivo IK](docs/esqueleto-ik.png)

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

**Guardar** conserva el proyecto editable en un archivo `.pixelcraft`. Con **Exportar** podés sacar un cuadro, un clip o las animaciones de un sprite.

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
