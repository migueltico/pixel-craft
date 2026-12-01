# Autoría por IA

El cliente inicia el ejecutable con `--mcp`. El servidor descubre una ventana local del mismo perfil o la abre al solicitar la primera operación de autoría. La ventana recibe los cambios en el mismo hilo que procesa el lápiz y la línea de tiempo. El puente de escritorio escucha en loopback y usa una credencial aleatoria de sesión. El cliente recibe el contrato público mediante `initialize` y `tools/list`. [Transporte stdio de MCP](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports)

El modo `--mcp --headless` permite generar, inspeccionar, guardar y exportar arte en segundo plano. La reproducción en tiempo real y la captura de la interfaz corresponden al modo de escritorio.

El zoom `0` ajusta el sprite a la ventana. Para recorrer una imagen ampliada, elegí un zoom entero y usá `pan`. El lienzo limita el desplazamiento según la parte que sobresale de la vista.

| Herramienta | Función |
| --- | --- |
| `project_info` | Devuelve personajes, capas, clips, fases y duraciones, paletas, etiquetas, duración total, FPS medios, inicio de cada cuadro, selección, revisión del documento, estado del historial y controles del editor. |
| `new_project`, `load_example`, `open_project`, `save_project` | Crear, cargar el ejemplo, abrir y guardar archivos. Para reemplazar trabajo pendiente se puede guardar primero o indicar `discard_unsaved: true`. |
| `select_context` | Selecciona personaje, clip, cuadro y capa. Los índices empiezan en cero. Un clip nulo elige la base y su cuadro es cero. |
| `apply_edits` | Aplica de 1 a 256 operaciones de pintura, píxeles RGBA, transformaciones, paleta, capas, personajes, clips y cuadros. `tools/list` publica las variantes y propiedades de cada operación. |
| `history` | Deshace o rehace la misma entrada que los botones del editor. Un lote completo cuenta como una entrada. |
| `read_frame` | Devuelve un PNG del cuadro compuesto o de una capa y, opcionalmente, los bytes RGBA originales en base64. La escala de la imagen es entera y puede ir de 1 a 16. |
| `set_workspace` | Cambia las propiedades indicadas de herramienta, combinaciones de ratón, colores, píxel perfecto, degradado, zoom, selección, cebolla, etiqueta de reproducción y pestaña. |
| `capture_editor` | Devuelve una captura PNG de la ventana nativa, con la interfaz y el lienzo tal como se dibujan. |
| `import_png`, `export_atlas` | Importa una imagen editable o exporta un cuadro, clip o personaje a una carpeta local. Se usan rutas absolutas. |

## Crear las primeras dos poses

Consultá `project_info` y elegí el personaje. Este ejemplo de argumentos para `apply_edits` parte de la base del primer personaje. El primer paso crea el clip y cada paso posterior recibe la selección que devolvió el anterior.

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
