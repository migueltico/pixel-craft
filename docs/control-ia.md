# Autoría por IA

El cliente inicia el ejecutable con `--mcp`. El servidor descubre una ventana local del mismo perfil o la abre al solicitar la primera operación de autoría. La ventana recibe los cambios en el mismo hilo que procesa el lápiz y la línea de tiempo. El puente de escritorio escucha en loopback y usa una credencial aleatoria de sesión. El cliente recibe el contrato público mediante `initialize` y `tools/list`. [Transporte stdio de MCP](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)

El modo `--mcp --headless` permite generar, inspeccionar, guardar y exportar arte en segundo plano. La reproducción en tiempo real y la captura de la interfaz corresponden al modo de escritorio.

El zoom `0` ajusta el sprite a la ventana. Para recorrer una imagen ampliada, elegí un zoom entero y usá `pan`. El lienzo limita el desplazamiento según la parte que sobresale de la vista.

| Herramienta | Función |
| --- | --- |
| `project_info` | Devuelve sprites, capas, clips, fases y duraciones, paletas, etiquetas, duración total, FPS medios, inicio de cada cuadro, selección, revisión del documento, estado del historial y controles del editor. |
| `new_project`, `load_example`, `open_project`, `save_project` | Crear, cargar el ejemplo, abrir y guardar archivos. Para reemplazar trabajo pendiente se puede guardar primero o indicar `discard_unsaved: true`. |
| `select_context` | Selecciona sprite, clip, cuadro y capa. Los índices empiezan en cero. Un clip nulo elige la base y su cuadro es cero. |
| `apply_edits` | Aplica de 1 a 256 operaciones de pintura, píxeles RGBA, transformaciones, paleta, capas, sprites, clips y cuadros. `tools/list` publica las variantes y propiedades de cada operación. |
| `select_pixels` | Crea una máscara en la capa activa mediante contorno, opacidad o colores. Devuelve la selección exacta en `workspace.region`. |
| `history` | Deshace o rehace la misma entrada que los botones del editor. Un lote completo cuenta como una entrada. |
| `read_frame` | Devuelve un PNG del cuadro compuesto o de una capa y, opcionalmente, los bytes RGBA originales en base64. La escala de la imagen es entera y puede ir de 1 a 16. |
| `set_workspace` | Cambia las propiedades indicadas de herramienta, combinaciones de ratón, colores, píxel perfecto, degradado, zoom, selección, cebolla, etiqueta de reproducción y pestaña. |
| `capture_editor` | Devuelve una captura PNG de la ventana nativa, con la interfaz y el lienzo tal como se dibujan. |
| `import_png`, `export_atlas` | Importa una imagen editable o exporta un cuadro, clip o sprite a una carpeta local. Se usan rutas absolutas. |

## Crear las primeras dos poses

Consultá `project_info` y elegí el sprite. Este ejemplo de argumentos para `apply_edits` parte de la base del primer sprite. El primer paso crea el clip y cada paso posterior recibe la selección que devolvió el anterior.

```json
{
  "steps": [
    {
      "selection": { "character": 0, "clip": null, "frame": 0, "layer": 0 },
      "operation": { "type": "add_clip", "name": "Caminata de prueba" }
    },
    { "operation": { "type": "add_frame", "mode": "next" } },
    {
      "operation": {
        "type": "transform", "flip": false, "dx": 1, "dy": 0,
        "region": [12, 37, 8, 6]
      }
    },
    { "operation": { "type": "duration", "ms": 155, "all": false } }
  ]
}
```

La región usa `[x, y, ancho, alto]` en píxeles, con origen arriba a la izquierda. El ejemplo corresponde al lienzo de 48 × 48 de Lumbre. Para dibujar arte propio de una sola vez, `set_pixels` recibe `x`, `y`, `width`, `height` y `rgba`, una cadena base64 con cuatro bytes RGBA por píxel, por filas. Los pasos fallidos conservan el estado anterior de todo el lote.

Si el usuario y el agente editan simultáneamente, el agente puede tomar `revision` de `project_info` y pasarla como `expected_revision` a `apply_edits`. Un conflicto devuelve un error de herramienta que permite releer y decidir sobre el proyecto actualizado. `read_frame` devuelve un bloque de imagen MCP para revisar el movimiento. [Herramientas e imágenes en MCP](https://modelcontextprotocol.io/specification/2025-11-25/server/tools)

## Control del secuenciador y de las capas

| Operación de `apply_edits` | Argumentos y efecto |
| --- | --- |
| `configure_clip` | `frames` de 1 a 128 y `total_ms` entre 20 y 10 000 ms por cuadro. `spacing` admite `uniform` o `proportional`. `new_frames` admite `repeat` o `blank`. Reducir quita cuadros del final. |
| `set_tag`, `remove_tag` | Una etiqueta contiene `name`, `color`, `from` y `to`. Ambos índices son inclusivos desde cero. Pasá `original` al editar una existente. |
| `merge_next_frame` | Fusiona el cuadro seleccionado y el siguiente por capa y suma sus tiempos. |
| `set_effects`, `duplicate_layer` | `effects` admite `hue` de −180 a 180, `saturation` de 0 a 200, `brightness` y `contrast` de −100 a 100, y `blend` con `normal`, `multiply`, `screen`, `overlay` o `add`. Cada envío establece el conjunto de efectos. `duplicate_layer` recibe el nombre de la copia. |
| `gradient` | `from` y `to` en píxeles, `start_color`, `end_color`, de 2 a 64 `steps`, `dither` opcional y `region` opcional. |
| `paint` | Admite `pencil`, `eraser`, `fill`, `line`, `rectangle` y `ellipse`. `pixel_perfect: true` limpia esquinas del lápiz o del borrador de un píxel. |
| `set_palette`, `save_palette`, `use_palette` | Reemplazar las muestras por `colors`, guardar la selección actual bajo `name` o elegir una paleta propia o predefinida por nombre. |

Ejemplo de propiedades para `set_workspace` una vez creada la etiqueta «Salto». La referencia naranja muestra los tres cuadros anteriores. La referencia azul muestra los dos siguientes. El render de `read_frame` incluye los efectos y devuelve la composición limpia para el juego. Con `layer` devuelve la celda RGBA original. Para revisar las referencias, usá `capture_editor`.

```json
{
  "tab": "onion", "active_tag": "Salto", "onion": true,
  "onion_previous": 3, "onion_next": true, "onion_next_count": 2,
  "onion_mode": "tinted", "tint_previous": "#FF822A", "tint_next": "#78A7FA",
  "onion_alpha": 45, "onion_front": true, "onion_layer_only": true, "onion_wrap": true
}
```

`onion_mode: "merged"` conserva los colores originales de las referencias. `active_tag: null` selecciona la animación completa. Los atajos del ratón se guardan por perfil. `bindings` es una matriz de ocho filas por tres botones, en el orden izquierdo, derecho y central. El índice de fila suma Ctrl = 1, Mayús = 2 y Alt = 4. Cada acción es `"active"`, `"disabled"` o, por ejemplo, `{"tool":"eraser"}`. Consultá la matriz actual antes de modificarla.

## Seleccionar y posar un grupo

`select_pixels` admite `shape` con `rectangle`, `ellipse` o `lasso`, puntos del lienzo, `painted_only`, hasta 32 muestras RGB en `colors`, `tolerance` de 0 a 100 y `combine` con `replace`, `add`, `subtract` o `intersect`. El área opcional limita la búsqueda. La máscara admite el rectángulo anterior o un objeto con `runs` ordenados, donde cada tramo es `[fila, izquierda, derecha]` con ambos extremos incluidos. Una lista vacía selecciona cero píxeles. Para quitar la máscara usá `set_workspace` con `{"region":null}`.

En el contexto seleccionado, `paint`, `gradient`, `transform` y `bind_bone` usan la máscara activa si se omite la región. Por ejemplo, para seleccionar los tonos de una pata dentro de un contorno:

```json
{"shape":"lasso","points":[[16,28],[24,29],[22,41],[17,40]],"colors":["#D37638","#FFC480"],"tolerance":18}
```

Estas operaciones de `apply_edits` vinculan los píxeles seleccionados y aplican una pose. El ejemplo requiere un clip activo y una selección con dibujo.

```json
{"steps":[
  {"operation":{"type":"bind_bone","name":"Rodilla","pivot":[20,30],"tip":[20,40]}},
  {"operation":{"type":"pose_bone","name":"Rodilla","placement":{"pivot":[20,30],"angle":-35},"new_frame":true}}
]}
```

En `read_frame`, `preview: {"name":"Rodilla","placement":{"pivot":[20,30],"angle":-35}}` permite inspeccionar el resultado antes de aplicarlo. El ángulo está en grados y el sentido positivo es horario. Cada paso de pintura admite `bone` al lado de `operation` para que los píxeles editados pertenezcan a ese hueso. `save_bone_shape` recibe `name` y `preset` para guardar una postura corregida. Reutilizala con `pose_bone` y `variant` desde otro cuadro o clip del sprite. Si se omite `variant`, se mantiene la corrección actual. Una cadena vacía recupera el grupo original. `project_info` enumera huesos, posturas, ángulos y pivotes por cuadro.

### Esqueletos y objetivos de IK

Para abrir el ejemplo articulado, usá `load_example` con `{"ik":true}`. `bind_bone` admite `parent` y `radius` en píxeles (0–32). `link_bone` cambia el padre y el radio de un hueso existente. Un padre nulo lo convierte en raíz. `project_info` enumera la jerarquía y los pivotes por cuadro.

Con el ejemplo abierto, estos argumentos para `read_frame` previsualizan un objetivo para el pie de Lumbre.

```json
{"preview":{"name":"Pie","ik":{"target":[34,35],"links":3,"bend":"right"}}}
```

Para guardar el resultado en una copia del cuadro, enviá esta operación con `apply_edits`.

```json
{"steps":[{"operation":{"type":"solve_ik","name":"Pie","goal":{"target":[34,35],"links":3,"bend":"right"},"new_frame":true}}]}
```

`links` elige cuántos tramos participarían desde el extremo hacia sus ancestros. `bend` admite `auto`, `left` y `right`. La copia del cuadro y las poses de toda la cadena forman una sola operación de deshacer. `set_workspace` acepta `ik_mode` e `ik_links` para mostrar los mismos controles en pantalla.

### Captura por alcance y subdivisión

`bind_bone` con `reach` entre 1 y 32 captura los píxeles pintados dentro de esa distancia de un segmento y sus puntas. Al omitir `reach` se usa `area` o la máscara activa. `capture_bone` amplía el grupo del cuadro con los píxeles libres del alcance o máscara indicados. `project_info` muestra `reach` para distinguir el modo de vinculación. El parámetro `radius` controla la flexión junto al pivote.

```json
{"steps":[
  {"operation":{"type":"bind_bone","name":"Cola","pivot":[8,16],"tip":[22,16],"reach":3}},
  {"operation":{"type":"split_bone","name":"Cola","child":"Punta","at":0.5}},
  {"operation":{"type":"capture_bone","name":"Punta","reach":2}}
]}
```

`at` es una fracción interior del segmento. La creación del hijo y el reparto de las posturas son un solo cambio reversible del sprite. `set_workspace` admite `tab: "rig"` para el inspector del esqueleto. Para mostrar los controles de selección mágica en la barra sobre el lienzo, usá `{"tool":"magic","selection_shape":"lasso","selection_combine":"add"}`. Las operaciones de máscara admiten `replace`, `add`, `subtract` e `intersect` desde la ventana y desde MCP.

### Cadenas, articulaciones y asignación exacta

Una cadena define un nombre por tramo y un punto adicional para su extremo. Para crear una rama, indicá el `parent` y empezá en su punta de reposo. Se admiten hasta 64 huesos por sprite. Con `area`, los píxeles pintados se reparten según la distancia al tramo. Con `reach`, el alcance limita la captura. Un esqueleto también puede crearse sobre una capa vacía.

```json
{"steps":[
  {"operation":{"type":"create_bone_chain","names":["Muslo","Pierna","Pie"],"points":[[4,2],[4,6],[5,10],[8,11]],"reach":2}},
  {"operation":{"type":"move_bone_joint","name":"Pierna","joint":"head","to":[5,6]}},
  {"operation":{"type":"rename_bone","name":"Pie","new":"Pata"}}
]}
```

`move_bone_joint` edita `head` o `tip` en reposo y conserva las imágenes existentes. Para mover los píxeles en una pose, usá `pose_bone` o `solve_ik`. `assign_bone` reemplaza el grupo del cuadro activo y actualiza el grupo de referencia para su reutilización. Acepta `area`, la máscara activa o `reach`. Un área sin píxeles pintados devuelve un error y conserva la asignación anterior.

```json
{"steps":[{"operation":{"type":"assign_bone","name":"Pata","area":{"runs":[[10,5,7],[11,6,8]]}}}]}
```

Para comprobar la asignación, elegí el hueso mediante `set_workspace` con `{"tool":"bone","tab":"rig","rig_mode":"edit","active_bone":"Pata"}` y consultá `project_info.active_binding`. Devuelve el nombre, `pixel_count` y la máscara exacta de ese cuadro. `rig_mode:"pose"` muestra los controles FK e IK. `edit_bone` elige el destino de un retoque de píxeles.

## Biblioteca, paletas y lienzo en 0.5

`project_info.context` incluye los nombres del proyecto y de la paleta activa, la ruta de carpetas, el sprite, la animación, la capa, el hueso y el extremo activos. `frame_number` es el número que se muestra en la interfaz y usa el origen elegido en la línea de tiempo, inicialmente 1. El objeto `selection` mantiene los índices desde cero. `characters` conserva el catálogo ordenado de sprites.

- `new_project` recibe `sprite`, `width`, `height` y una `palette` opcional. También acepta el campo histórico `character`. `canvas_default` y `canvas_presets` exponen las medidas. `set_canvas_default` actualiza el tamaño propuesto para nuevos sprites. `import_png.folder` identifica el destino, con raíz por defecto.
- `set_folder` crea una carpeta con `name` y `parent` opcional. Con `id` la renombra o cambia de padre. `remove_folder` promueve su contenido un nivel. `create_sprite` y `move_sprite` aceptan `folder`; `move_clip` recibe el índice de sprite de destino. En los movimientos, `before` indica el índice previo a la inserción y omitirlo envía el elemento al final.
- `set_palette_group`, `remove_palette_group` y `move_palette_group` organizan categorías. `move_swatch` recibe `color`, `group` opcional y `before` opcional. `save_palette` conserva el orden y las categorías.
- `set_workspace.active_joint` acepta `head`, `tip` o `null` para el tramo. `set_bone_envelope` configura el perfil. `create_bone_chain` y `assign_bone` admiten `envelope: {"head":6,"tip":2,"cap":"round"}`. Los perfiles válidos son `round`, `flat`, `square` y `ellipse`. `assign_bone` aplica el área sobre la capa y el cuadro activos.
- `set_workspace.pattern` configura la vista y los gestos. `tile` y `mirror` admiten `off`, `x`, `y` y `both`. `radial` admite 1, 2, 4 u 8 sectores. `center` usa coordenadas en medios píxeles o `null` para autocentrar. Los campos de patrón omitidos al actualizar la vista conservan su valor.
- `pattern_stroke` y `gradient` reciben el patrón explícito en cada operación. Un trazo puede comenzar en el tile central y terminar en una copia vecina. En `select_pixels` la geometría emplea el mosaico activo de la ventana. Las máscaras resultantes y los datos de `read_frame` siempre están en las coordenadas del sprite.

Un trazo horizontal que cruza el borde de un tile de 16 × 16 y se refleja de arriba abajo se expresa así en `apply_edits`.

```json
{"steps":[{"operation":{"type":"pattern_stroke","pattern":{"tile":"x","mirror":"y"},"tool":"pencil","size":1,"color":"#F78727","points":[[14,2],[17,2]]}}]}
```

## Paletas con nombre y numeración de cuadros en 0.6

En `project_info`, `palettes` contiene las paletas del proyecto en el orden de la biblioteca. `active_palette` y `context.palette` devuelven el nombre de la paleta activa. `palette` y `palette_groups` exponen sus muestras y categorías.

| Operación de `apply_edits` | Propiedades y efecto |
| --- | --- |
| `create_palette` | `name` crea y activa una paleta vacía. El campo opcional `preset` copia una plantilla de `palette_presets`. |
| `duplicate_palette` y `rename_palette` | `source` es el nombre actual y `name` el nuevo. Duplicar copia las categorías y sus muestras. |
| `move_palette` y `remove_palette` | `name` identifica la paleta. En un movimiento, `before` es el nombre de la que quedará después. Omitirlo mueve la paleta al final. El proyecto conserva al menos una paleta. |
| `transfer_swatch` | Mueve `color` desde `source` a `palette`. El campo opcional `group` indica la categoría de destino. |
| `transfer_palette_group` | Mueve la categoría `name` desde `source` a `palette`, junto con todas sus muestras. Un conflicto de nombres o de pertenencia cancela el lote. |

`use_palette` activa la paleta nombrada. Las ediciones posteriores se guardan en ella. Para apuntar a una paleta desde otro contexto, enviá `use_palette` y la edición en un mismo lote. Por ejemplo, este lote crea una paleta con una categoría y su primer color.

```json
{"steps":[
  {"operation":{"type":"create_palette","name":"Huerto"}},
  {"operation":{"type":"set_palette_group","name":"Frutos"}},
  {"operation":{"type":"add_swatch","color":"#F27D35"}},
  {"operation":{"type":"move_swatch","color":"#F27D35","group":"Frutos"}}
]}
```

`set_workspace.pattern_guides` controla la visibilidad de las guías. `frame_number_origin` acepta 0 o 1. El número mostrado en `context.frame_number` sigue esta preferencia. En `move_frame`, `to` es siempre el índice final desde cero.
