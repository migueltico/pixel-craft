use crate::{
    edit::Step, example, export, pixels, project::*, session::Session, storage,
    workspace::Workspace,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use schemars::JsonSchema;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{io::Cursor, path::PathBuf};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Empty {}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct New {
    name: String,
    #[serde(rename = "sprite", alias = "character")]
    character: String,
    palette: Option<String>,
    #[schemars(range(min = 1, max = 128))]
    width: u32,
    #[schemars(range(min = 1, max = 128))]
    height: u32,
    #[serde(default)]
    discard_unsaved: bool,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Replace {
    #[serde(default)]
    ik: bool,
    #[serde(default)]
    discard_unsaved: bool,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Open {
    path: PathBuf,
    #[serde(default)]
    discard_unsaved: bool,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PathArg {
    path: PathBuf,
    folder: Option<u32>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Save {
    path: Option<PathBuf>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Target {
    selection: Selection,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Batch {
    expected_revision: Option<u64>,
    #[schemars(length(min = 1, max = 256))]
    steps: Vec<Step>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct History {
    redo: bool,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct BonePreview {
    name: String,
    placement: Option<crate::rig::Placement>,
    ik: Option<crate::skeleton::Goal>,
    variant: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadFrame {
    /// Temporarily pose a named group for this render only.
    preview: Option<BonePreview>,
    selection: Option<Selection>,
    /// Omit to composite visible layers. Specify a zero-based index to inspect a raw layer.
    layer: Option<usize>,
    #[schemars(range(min = 1, max = 16))]
    scale: Option<u32>,
    /// Include exact RGBA8 bytes as base64 along with the PNG preview.
    #[serde(default)]
    include_rgba: bool,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Export {
    directory: PathBuf,
    selection: Option<Selection>,
    options: export::Options,
}
fn schema<T: JsonSchema>() -> Value {
    let mut config = schemars::r#gen::SchemaSettings::draft07();
    config.inline_subschemas = true;
    config.meta_schema = None;
    serde_json::to_value(config.into_generator().into_root_schema_for::<T>()).unwrap()
}
fn tool<T: JsonSchema>(name: &str, description: &str) -> Value {
    json!({"name":name,"description":description,"inputSchema":schema::<T>()})
}
pub fn tools() -> Vec<Value> {
    let mut workspace = tool::<Workspace>(
        "set_workspace",
        "Change any supplied editor controls, including tool, drawing color, brush size, onion skin, zoom, canvas button/modifier bindings, inspector and playback. Other controls keep their current values.",
    );
    workspace["inputSchema"]
        .as_object_mut()
        .unwrap()
        .remove("required");
    vec![
        tool::<Empty>(
            "project_info",
            "Inspect the current project, characters, layers, ordered clips and frame durations, selection, revision, palette, file and editor controls. All indices start at zero. A null clip selects the base pose.",
        ),
        tool::<New>(
            "new_project",
            "Create a project with a first blank sprite, project canvas dimensions and an optional palette preset. Use discard_unsaved=true to replace a dirty project intentionally.",
        ),
        tool::<Replace>(
            "load_example",
            "Open the editable Bosque de Ámbar example. Use discard_unsaved=true when intentionally replacing an unsaved project.",
        ),
        tool::<Open>(
            "open_project",
            "Open a local .pixelcraft project. Use an absolute path.",
        ),
        tool::<Save>(
            "save_project",
            "Write the project atomically. Supply an absolute .pixelcraft path for Save As, or omit it to save to the current file.",
        ),
        tool::<Target>(
            "select_context",
            "Select a sprite, animation or base pose, frame and drawing layer in the visible editor.",
        ),
        tool::<crate::selection::Query>(
            "select_pixels",
            "Select exact pixels in the active drawing layer. Use a rectangle, ellipse or lasso, painted_only, one or more RGB colors and tolerance. Returns the active mask in workspace.region.",
        ),
        tool::<Batch>(
            "apply_edits",
            "Apply 1–256 operations atomically as one undo step. Each step can select its target. Later steps inherit the preceding selection. Use pattern_stroke for tiled or symmetric strokes, paint for plain strokes or set_pixels for exact RGBA8 rectangles. expected_revision guards against concurrent document edits.",
        ),
        tool::<History>(
            "history",
            "Undo one change with redo=false or redo one change with redo=true. Shares history with the desktop editor.",
        ),
        tool::<ReadFrame>(
            "read_frame",
            "Render a frame as a PNG image. Use include_rgba=true for lossless programmatic pixel inspection. scale is an integer from 1 to 16.",
        ),
        tool::<Empty>(
            "capture_editor",
            "Capture the current native editor window as a PNG image. Available when connected to the desktop.",
        ),
        tool::<PathArg>(
            "import_png",
            "Import a PNG up to 128 by 128 pixels as a sprite in the chosen folder and select its editable base.",
        ),
        tool::<Export>(
            "export_atlas",
            "Write sprites.png, animaciones.json and optionally Godot SpriteFrames in a fresh subfolder of the given absolute directory. Returns the final folder.",
        ),
        workspace,
    ]
}
fn args<T: DeserializeOwned>(v: Value) -> Result<T> {
    serde_json::from_value(v).map_err(|e| e.to_string())
}
fn permit_replace(s: &Session, discard: bool) -> Result<()> {
    if s.dirty() && !discard {
        Err("Hay cambios pendientes. Guarda el proyecto o indica discard_unsaved=true.".into())
    } else {
        Ok(())
    }
}
fn absolute(path: PathBuf) -> Result<PathBuf> {
    if path.is_absolute() {
        Ok(path)
    } else {
        Err("Indica una ruta absoluta.".into())
    }
}
fn detail(s: &Session) -> Value {
    let p = s.project();
    let pose_info = |frame: &crate::project::Frame| -> Vec<Value> {
        frame.rigs.iter().flat_map(|(layer,p)|p.keys.iter().map(move |(name,k)|json!({"layer":layer,"name":name,"placement":k.placement,"variant":k.variant,"corrected":k.correction.is_some()}))).collect()
    };
    let characters:Vec<_>=p.characters.iter().enumerate().map(|(i,c)|{
        let clips:Vec<_>=c.clips.iter().enumerate().map(|(j,a)|{
            let mut start_ms = 0;
            let frames: Vec<_> = a.frames.iter().map(|frame| {
                let start = start_ms;
                start_ms += frame.duration_ms;
                json!({"start_ms":start,"duration_ms":frame.duration_ms,"phase":frame.phase,"poses":pose_info(frame)})
            }).collect();
            json!({"index":j,"name":a.name,"guide":a.guide,"frames":frames,"tags":a.tags,"frame_count":a.frames.len(),"total_ms":a.total_ms(),"average_fps":a.average_fps()})
        }).collect();
        let bones=c.bones.iter().map(|b|json!({"name":b.name,"layer":b.layer,"pivot":b.rest.reference.pivot,"tip":b.tip,"parent":b.parent,"radius":b.radius,"reach":b.reach,"envelope":b.envelope.or_else(||b.reach.map(crate::rig::Influence::uniform)),"shapes":b.shapes.keys().collect::<Vec<_>>() })).collect::<Vec<_>>();
        json!({"index":i,"name":c.name,"folder":c.folder,"width":c.width,"height":c.height,"layers":c.layers,"clips":clips,"bones":bones,"base_poses":pose_info(&c.base)})
    }).collect();
    let target = s.selection();
    let active_binding = s.workspace.active_bone.as_ref().and_then(|name| {
        crate::rig::owned(&p.characters[target.character], target, name)
            .ok()
            .map(|area| json!({"name":name,"pixel_count":area.count(),"area":area}))
    });
    let c = &p.characters[target.character];
    let folder_path = crate::catalog::path(p, c.folder)
        .unwrap_or_default()
        .iter()
        .map(|f| f.name.clone())
        .collect::<Vec<_>>();
    let context = json!({"project":p.name,"palette":p.colors.current().name,"folders":folder_path,"sprite":c.name,"animation":target.clip.map(|i|&c.clips[i].name),"base_pose":target.clip.is_none(),"frame_number":target.frame+usize::from(s.workspace.frame_number_origin),"layer":c.layers[target.layer].name,"bone":s.workspace.active_bone,"joint":s.workspace.active_joint});
    json!({"context":context,"active_binding":active_binding,"name":p.name,"version":p.version,"folders":p.folders,"canvas_default":p.sprite_size(),"canvas_presets":CANVAS_PRESETS,"active_palette":p.colors.current().name,"palette":p.colors.current().colors,"palette_groups":p.colors.current().groups,"palettes":p.colors.palettes,"palette_presets":crate::palettes::PRESETS.iter().map(|v|v.0).collect::<Vec<_>>(),"characters":characters,"file":s.file,"dirty":s.dirty(),"selection":s.selection(),"revision":s.revision(),"can_undo":s.can_undo(),"can_redo":s.can_redo(),"workspace":s.workspace})
}
fn text_result(v: Value) -> Value {
    json!({"content":[{"type":"text","text":v.to_string()}],"isError":false})
}
pub fn call(s: &mut Session, method: &str, arguments: Value) -> Result<Value> {
    match method {
        "capture_editor" => {
            return Err("La captura de ventana requiere una sesión de escritorio.".into());
        }
        "project_info" => {
            args::<Empty>(arguments)?;
            return Ok(text_result(detail(s)));
        }
        "new_project" => {
            let a: New = args(arguments)?;
            permit_replace(s, a.discard_unsaved)?;
            let mut project =
                Project::new(&a.name, Character::new(&a.character, a.width, a.height)?)?;
            if let Some(name) = a.palette {
                project.colors.palettes[0] = crate::palettes::preset(&name)?;
            }
            s.replace(project, Selection::default(), None, true)?;
        }
        "load_example" => {
            let a: Replace = args(arguments)?;
            permit_replace(s, a.discard_unsaved)?;
            if a.ik {
                s.load_ik_example()?;
            } else {
                s.replace(example::project(), example::selection(), None, false)?;
            }
        }
        "open_project" => {
            let a: Open = args(arguments)?;
            permit_replace(s, a.discard_unsaved)?;
            s.open(&absolute(a.path)?)?;
        }
        "save_project" => {
            let a: Save = args(arguments)?;
            let path = absolute(
                a.path
                    .or_else(|| s.file.clone())
                    .ok_or("Indica la ruta del nuevo archivo .pixelcraft.")?,
            )?;
            if !path
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("pixelcraft"))
            {
                return Err("Usa la extensión .pixelcraft.".into());
            }
            s.save(&path)?;
        }
        "select_context" => {
            let a: Target = args(arguments)?;
            s.select(a.selection)?;
            s.workspace.playing = false;
        }
        "apply_edits" => {
            let a: Batch = args(arguments)?;
            if a.expected_revision.is_some_and(|r| r != s.revision()) {
                return Err(
                    "El documento cambió. Consulta project_info y actualiza expected_revision."
                        .into(),
                );
            }
            s.batch(a.steps)?;
            s.workspace.playing = false;
        }
        "history" => {
            let a: History = args(arguments)?;
            s.travel(a.redo)?;
        }
        "import_png" => {
            let a: PathArg = args(arguments)?;
            crate::catalog::path(s.project(), a.folder)?;
            let mut sprite = storage::import_png(&absolute(a.path)?)?;
            sprite.folder = a.folder;
            s.import(s.selection(), sprite)?;
        }
        "select_pixels" => {
            let mut query: crate::selection::Query = args(arguments)?;
            let target = s.selection();
            let c = &s.project().characters[target.character];
            if !query.points.is_empty() && s.workspace.pattern.tile != crate::pattern::Axes::Off {
                let folded = s.workspace.pattern.selection_shape(
                    query.shape,
                    &query.points,
                    c.width,
                    c.height,
                )?;
                if let Some(limit) = query.area.as_ref() {
                    if !limit.valid(c.width, c.height) {
                        return Err("La máscara sale del lienzo.".into());
                    }
                    query.area = Some(crate::selection::Area::from_fn(
                        c.width,
                        c.height,
                        |x, y| folded.has(x, y) && limit.has(x, y),
                    ));
                } else {
                    query.area = Some(folded);
                }
                query.points.clear();
            }
            let mask = query.select(
                c.width,
                c.height,
                &c.frame(target).unwrap().cels[target.layer].0,
                s.workspace.region.as_ref(),
            )?;
            let count = mask.count();
            s.workspace.region = Some(mask);
            s.workspace.playing = false;
            return Ok(text_result(
                json!({"count":count,"selection":target,"workspace":{"region":s.workspace.region},"revision":s.revision()}),
            ));
        }
        "set_workspace" => {
            let target = s.selection();
            if arguments.get("playing") == Some(&Value::Bool(true))
                && !target.clip.is_some_and(|i| {
                    s.project().characters[target.character].clips[i]
                        .frames
                        .len()
                        > 1
                })
            {
                return Err(
                    "Selecciona una animación con al menos dos cuadros para reproducirla.".into(),
                );
            }
            s.patch_workspace(arguments)?;
        }
        "export_atlas" => {
            let a: Export = args(arguments)?;
            let out = export::write_atlas(
                &absolute(a.directory)?,
                s.project(),
                a.selection.unwrap_or(s.selection()),
                &a.options,
            )?;
            return Ok(text_result(json!({"directory":out})));
        }
        "read_frame" => {
            let a: ReadFrame = args(arguments)?;
            let cursor = a.selection.unwrap_or(s.selection());
            s.project().check_selection(cursor)?;
            let current = &s.project().characters[cursor.character];
            let mut staged;
            let c = if let Some(preview) = a.preview {
                staged = current.clone();
                match (preview.placement, preview.ik) {
                    (Some(p), None) => crate::rig::pose(
                        &mut staged,
                        cursor,
                        &preview.name,
                        p,
                        preview.variant.as_deref(),
                    )?,
                    (None, Some(goal)) => crate::rig::inverse(
                        &mut staged,
                        cursor,
                        &preview.name,
                        goal,
                        preview.variant.as_deref(),
                    )?,
                    _ => {
                        return Err(
                            "Indicá una posición o un objetivo de IK en la previsualización."
                                .into(),
                        );
                    }
                }
                &staged
            } else {
                current
            };
            let f = c.frame(cursor).unwrap();
            let raw = match a.layer {
                None => pixels::composite(c, f),
                Some(i) => f
                    .cels
                    .get(i)
                    .ok_or("La capa no existe.")?
                    .0
                    .as_ref()
                    .clone(),
            };
            let scale = a.scale.unwrap_or(1);
            if !(1..=16).contains(&scale) {
                return Err("La escala admite valores de 1 a 16.".into());
            }
            let mut meta = json!({"width":c.width,"height":c.height,"duration_ms":f.duration_ms,"selection":cursor,"revision":s.revision()});
            if a.include_rgba {
                meta["rgba"] = json!(STANDARD.encode(&raw));
            }
            let rgba = image::RgbaImage::from_raw(c.width, c.height, raw)
                .ok_or("Dimensiones de fotograma inválidas.")?;
            let bitmap = if scale == 1 {
                rgba
            } else {
                image::imageops::resize(
                    &rgba,
                    c.width * scale,
                    c.height * scale,
                    image::imageops::FilterType::Nearest,
                )
            };
            let mut png = Cursor::new(vec![]);
            bitmap
                .write_to(&mut png, image::ImageFormat::Png)
                .map_err(|e| e.to_string())?;
            return Ok(
                json!({"content":[{"type":"text","text":meta.to_string()},{"type":"image","mimeType":"image/png","data":STANDARD.encode(png.into_inner())}],"isError":false}),
            );
        }
        _ => return Err(format!("Herramienta desconocida: {method}")),
    }
    Ok(text_result(
        json!({"revision":s.revision(),"selection":s.selection(),"dirty":s.dirty(),"file":s.file}),
    ))
}
