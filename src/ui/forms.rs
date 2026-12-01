use super::*;
use crate::controls::{BUTTONS, Binding, Bindings, MODIFIERS};
use crate::timing::{MAX_MS, MIN_MS, NewFrames, Spacing};
use crate::{
    example,
    export::{self, Options, Scope},
    storage,
};
use std::path::Path;

#[derive(Clone)]
pub(super) enum Intent {
    Open,
    File(PathBuf),
    Example,
    IkExample,
    New(String, String, u32, u32, String),
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    CanvasDefault,
    Folder,
    RenameFolder,
    RemoveFolder,
    Group,
    RenameGroup,
    New,
    Character,
    Clip,
    Layer,
    RenameProject,
    RenameCharacter,
    CopyCharacter,
    RenameClip,
    CopyClip,
    RenameLayer,
    RemoveCharacter,
    RemoveClip,
    RemoveLayer,
    RemoveFrame,
    Effects,
    Tag,
    Palette,
    DuplicatePalette,
    RenamePalette,
    RemovePalette,
    Color,
    Export,
    Rate,
    Connect,
    Keys,
    Replace,
}
impl Kind {
    fn title(self) -> &'static str {
        match self {
            Self::CanvasDefault => "Tamaño para sprites nuevos",
            Self::Folder => "Nueva carpeta",
            Self::RenameFolder => "Renombrar carpeta",
            Self::RemoveFolder => "Quitar carpeta",
            Self::Group => "Nueva categoría",
            Self::RenameGroup => "Renombrar categoría",
            Self::Effects => "Efectos de capa",
            Self::Tag => "Etiqueta de animación",
            Self::Palette => "Nueva paleta",
            Self::DuplicatePalette => "Duplicar paleta",
            Self::RenamePalette => "Renombrar paleta",
            Self::RemovePalette => "Eliminar paleta",
            Self::New => "Nuevo proyecto",
            Self::Character => "Crear sprite",
            Self::Clip => "Crear animación",
            Self::Layer => "Añadir capa",
            Self::RenameProject => "Renombrar proyecto",
            Self::RenameCharacter => "Renombrar sprite",
            Self::CopyCharacter => "Duplicar sprite",
            Self::RenameClip => "Renombrar animación",
            Self::CopyClip => "Duplicar animación",
            Self::RenameLayer => "Renombrar capa",
            Self::Color => "Color de dibujo",
            Self::Export => "Exportar sprites",
            Self::Rate => "Configurar animación",
            Self::Connect => "Conectar una IA",
            Self::Keys => "Atajos del editor",
            Self::Replace => "¿Guardar los cambios?",
            Self::RemoveCharacter | Self::RemoveClip | Self::RemoveLayer | Self::RemoveFrame => {
                "Confirmar eliminación"
            }
        }
    }
}
impl Form {
    fn destination(&self, p: &Project) -> Option<String> {
        use Kind::*;
        let c = &p.characters[self.target.character];
        let mut parts = vec![p.name.clone()];
        match self.kind {
            New | Keys | Connect => return None,
            RenameProject | Replace | CanvasDefault => {}
            Palette | Color | Group | RenameGroup | DuplicatePalette | RenamePalette
            | RemovePalette => {
                parts.push("Paletas".into());
                if self.kind != Palette {
                    parts.push(self.owner.clone());
                }
                if matches!(self.kind, Color | RenameGroup)
                    && let Some(g) = &self.group
                {
                    parts.push(g.clone());
                }
            }
            _ => {
                if let Ok(path) = crate::catalog::path(p, self.folder) {
                    parts.extend(path.iter().map(|v| v.name.clone()));
                }
                if !matches!(self.kind, Character | Folder | RenameFolder | RemoveFolder) {
                    parts.push(c.name.clone());
                    if matches!(
                        self.kind,
                        Tag | Rate | RemoveFrame | RemoveClip | RenameClip | CopyClip
                    ) || self.kind == Export && !matches!(self.scope, Scope::Character)
                    {
                        parts.push(
                            self.target
                                .clip
                                .map_or("Pose base", |i| &c.clips[i].name)
                                .into(),
                        );
                    }
                    if self.kind == RemoveFrame
                        || self.kind == Export && matches!(self.scope, Scope::Frame)
                    {
                        parts.push(format!("Cuadro {}", self.target.frame + self.origin));
                    }
                    if matches!(self.kind, Effects | RemoveLayer | RenameLayer) {
                        parts.push(c.layers[self.target.layer].name.clone());
                    }
                }
            }
        }
        Some(parts.join("  /  "))
    }
    fn clip_edit(&self) -> Edit {
        Edit::ConfigureClip {
            frames: self.frames,
            total_ms: self.total_ms,
            spacing: self.spacing,
            new_frames: self.extension,
        }
    }
    fn timing_controls(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let field = ui.label("Cuadros");
            ui.add(DragValue::new(&mut self.frames).range(1..=MAX_FRAMES))
                .labelled_by(field.id)
                .on_hover_text("Cantidad de cuadros en el clip. Los nuevos se agregan al final.");
        });
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.by_rate, false, "Por duración")
                .on_hover_text("Fijá el tiempo exacto del clip en milisegundos.");
            ui.selectable_value(&mut self.by_rate, true, "Por FPS")
                .on_hover_text("Calculá la duración usando cuadros por segundo.");
        });
        if self.by_rate {
            ui.horizontal(|ui| {
                let field = ui.label("Velocidad");
                ui.add(
                    DragValue::new(&mut self.fps)
                        .speed(0.1)
                        .range(0.1..=50.0)
                        .max_decimals(3)
                        .suffix(" fps"),
                )
                .labelled_by(field.id)
                .on_hover_text("Por ejemplo, 12 cuadros a 12 fps duran un segundo.");
            });
            self.total_ms = (1000. * self.frames as f64 / self.fps).round() as u32;
            txt(
                ui,
                &format!("Duración total   {} ms", self.total_ms),
                mono(12.),
                ACCENT,
            );
        } else {
            let allowed = MIN_MS * self.frames as u32..=MAX_MS * self.frames as u32;
            self.total_ms = self.total_ms.clamp(*allowed.start(), *allowed.end());
            ui.horizontal(|ui| {
                let field = ui.label("Duración total");
                ui.add(
                    DragValue::new(&mut self.total_ms)
                        .range(allowed)
                        .suffix(" ms"),
                )
                .labelled_by(field.id)
                .on_hover_text("1000 ms equivalen a un segundo.");
            });
            self.fps = self.frames as f64 * 1000. / f64::from(self.total_ms);
            txt(
                ui,
                &format!("Velocidad media   {:.2} fps", self.fps),
                mono(12.),
                ACCENT,
            );
        }
        if self.kind == Kind::Rate {
            ui.add_space(4.);
            ui.label("Duraciones de los cuadros");
            ui.radio_value(
                &mut self.spacing,
                Spacing::Proportional,
                "Conservar proporciones",
            )
            .on_hover_text("Un cuadro largo mantiene su peso respecto a los cortos.");
            ui.radio_value(&mut self.spacing, Spacing::Uniform, "Repartir por igual")
                .on_hover_text("Los cuadros duran lo mismo, con precisión de un milisegundo.");
        }
        if self.frames > self.original_frames {
            ui.add_space(4.);
            ui.label("Cuadros nuevos");
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.extension, NewFrames::Repeat, "Copiar último")
                    .on_hover_text("Cada copia se puede dibujar de forma independiente.");
                ui.selectable_value(&mut self.extension, NewFrames::Blank, "Vacíos")
                    .on_hover_text("Crea las mismas capas con píxeles transparentes.");
            });
        } else if self.frames < self.original_frames {
            txt(
                ui,
                &format!(
                    "Se quitarán {} cuadros del final. Podés recuperarlos con Deshacer.",
                    self.original_frames - self.frames
                ),
                body(13.),
                AMBER,
            );
        }
    }
    fn shortcuts(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.keyboard, false, "Ratón");
            ui.selectable_value(&mut self.keyboard, true, "Teclado");
        });
        ui.separator();
        if self.keyboard {
            ScrollArea::vertical().max_height(330.).show(ui, |ui| {
                for tool in Tool::ALL {
                    ui.horizontal(|ui| {
                        txt(ui, tool.shortcut(), mono(13.), ACCENT);
                        ui.label(tool.label()).on_hover_text(tool.description());
                    });
                }
                for (keys, action) in [
                    ("← →", "Cuadro anterior / siguiente o mover selección"),
                    ("Inicio / Fin", "Primer / último cuadro"),
                    ("Espacio", "Reproducir / pausar"),
                    ("O / G", "Piel de cebolla / cuadrícula"),
                    ("X", "Intercambiar color principal y secundario"),
                    ("Ctrl+Z / Ctrl+Y", "Deshacer / rehacer"),
                    ("Ctrl+S", "Guardar"),
                    ("F1", "Atajos del editor"),
                ] {
                    ui.horizontal(|ui| {
                        txt(ui, keys, mono(12.), ACCENT);
                        ui.label(action);
                    });
                }
            });
            return;
        }
        ui.horizontal(|ui| {
            ui.label("Modificador");
            ComboBox::from_id_salt("modificadores")
                .selected_text(MODIFIERS[self.chord])
                .show_ui(ui, |ui| {
                    for (i, name) in MODIFIERS.iter().enumerate() {
                        ui.selectable_value(&mut self.chord, i, *name);
                    }
                });
        });
        ui.add_space(4.);
        Grid::new("acciones del ratón")
            .num_columns(2)
            .spacing(vec2(16., 8.))
            .show(ui, |ui| {
                for (i, name) in BUTTONS.iter().enumerate() {
                    let label = ui.label(*name);
                    let binding = &mut self.bindings.0[self.chord][i];
                    ComboBox::from_id_salt(("boton", i))
                        .width(180.)
                        .selected_text(binding.label())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(binding, Binding::Active, Binding::Active.label())
                                .on_hover_text(
                                    "Usa la herramienta seleccionada en la barra del lienzo.",
                                );
                            for t in Tool::ALL {
                                ui.selectable_value(binding, Binding::Tool(t), t.label())
                                    .on_hover_text(t.description());
                            }
                            ui.selectable_value(
                                binding,
                                Binding::Disabled,
                                Binding::Disabled.label(),
                            );
                        })
                        .response
                        .labelled_by(label.id);
                    ui.end_row();
                }
            });
        ui.add_space(8.);
        if ui
            .button("Restablecer valores iniciales")
            .on_hover_text("Recupera las combinaciones iniciales. Guardá para aplicarlas.")
            .clicked()
        {
            self.bindings = Bindings::default();
        }
    }
}
pub(super) struct Form {
    kind: Kind,
    target: Selection,
    revision: u64,
    folder: Option<u32>,
    group: Option<String>,
    owner: String,
    scoped_color: bool,
    origin: usize,
    palette: String,
    name: String,
    character: String,
    w: u32,
    h: u32,
    frames: usize,
    original_frames: usize,
    tag_original: Option<String>,
    tag_from: usize,
    tag_to: usize,
    tag_color: String,
    effects: crate::effects::Effects,
    effects_preview: Option<(u64, crate::effects::Effects, TextureHandle)>,
    total_ms: u32,
    by_rate: bool,
    spacing: Spacing,
    extension: NewFrames,
    bindings: Bindings,
    chord: usize,
    keyboard: bool,
    scope: Scope,
    columns: u32,
    godot: bool,
    add_color: bool,
    fps: f64,
    intent: Option<Intent>,
    focus: bool,
    error: Option<String>,
}
impl Editor {
    pub(super) fn begin_folder(&mut self, kind: Kind, folder: Option<u32>) {
        self.begin(kind);
        if let Some(f) = self.form.as_mut() {
            f.folder = folder;
            if matches!(kind, Kind::RenameFolder | Kind::RemoveFolder)
                && let Some(node) = self
                    .session
                    .project()
                    .folders
                    .iter()
                    .find(|f| Some(f.id) == folder)
            {
                f.name = node.name.clone();
            }
        }
    }
    pub(super) fn begin_palette(&mut self, kind: Kind, owner: &str, group: Option<&str>) {
        self.begin(kind);
        if let Some(f) = &mut self.form {
            f.owner = owner.into();
            f.group = group.map(str::to_owned);
            f.scoped_color = kind == Kind::Color;
            match kind {
                Kind::RenameGroup => f.name = group.unwrap_or_default().into(),
                Kind::RenamePalette | Kind::RemovePalette => f.name = owner.into(),
                Kind::DuplicatePalette => {
                    f.name = crate::palettes::available_name(
                        &format!("Copia de {owner}"),
                        &self.session.project().colors.palettes,
                    )
                }
                _ => {}
            }
        }
    }
    pub(super) fn begin(&mut self, kind: Kind) {
        let p = self.session.project();
        let s = self.session.selection();
        let c = &p.characters[s.character];
        let clip = s.clip.map(|i| &c.clips[i]);
        let origin = usize::from(self.session.workspace.frame_number_origin);
        let name = match kind {
            Kind::Folder => "Nueva carpeta".into(),
            Kind::Group => "Nueva categoría".into(),
            Kind::Tag => format!("Etiqueta {}", clip.map_or(0, |c| c.tags.len()) + 1),
            Kind::Palette => crate::palettes::available_name("Mi paleta", &p.colors.palettes),
            Kind::New => "Mi proyecto".into(),
            Kind::Character => format!("Sprite {}", p.characters.len() + 1),
            Kind::Clip => {
                let mut n = 1;
                let mut v = "Animación".to_string();
                while c.clips.iter().any(|a| a.name == v) {
                    n += 1;
                    v = format!("Animación {n}");
                }
                v
            }
            Kind::Layer => format!("Capa {}", c.layers.len() + 1),
            Kind::RenameProject => p.name.clone(),
            Kind::RenameCharacter | Kind::RemoveCharacter => c.name.clone(),
            Kind::CopyCharacter => format!("{} copia", c.name),
            Kind::RenameClip | Kind::RemoveClip => clip.map(|a| a.name.clone()).unwrap_or_default(),
            Kind::CopyClip => format!("{} copia", clip.map(|a| a.name.as_str()).unwrap_or("")),
            Kind::RenameLayer | Kind::RemoveLayer => c.layers[s.layer].name.clone(),
            Kind::RemoveFrame => format!("cuadro {}", s.frame + origin),
            Kind::Color => self.session.workspace.color.clone(),
            _ => String::new(),
        };
        let current = clip.filter(|_| kind == Kind::Rate);
        let frames = current.map_or(4, |a| a.frames.len());
        let [w, h] = p.sprite_size();
        self.form = Some(Form {
            kind,
            target: s,
            revision: self.session.revision(),
            folder: c.folder,
            group: self
                .swatches
                .active
                .clone()
                .filter(|n| p.colors.current().groups.iter().any(|g| &g.name == n)),
            owner: p.colors.current().name.clone(),
            scoped_color: false,
            origin,
            palette: if kind == Kind::Palette {
                String::new()
            } else {
                crate::palettes::PRESETS[0].0.into()
            },
            name,
            character: "Sprite 1".into(),
            w: if kind == Kind::New { 32 } else { w },
            h: if kind == Kind::New { 32 } else { h },
            tag_original: None,
            tag_from: s.frame + origin,
            tag_to: clip.map_or(origin, |a| a.frames.len() - 1 + origin),
            tag_color: "#FF822A".into(),
            effects: c.layers[s.layer].effects,
            effects_preview: None,
            frames,
            original_frames: current.map_or(1, |a| a.frames.len()),
            total_ms: current.map_or(500, Clip::total_ms),
            spacing: if current.is_some() {
                Spacing::Proportional
            } else {
                Spacing::Uniform
            },
            extension: NewFrames::Repeat,
            by_rate: current.is_none(),
            bindings: self.session.workspace.bindings.clone(),
            chord: 0,
            keyboard: false,
            scope: if clip.is_some() {
                Scope::Clip
            } else {
                Scope::Frame
            },
            columns: clip.map_or(4, |a| a.frames.len().min(8) as u32),
            godot: true,
            add_color: true,
            fps: current.map_or(8.0, Clip::average_fps),
            intent: None,
            focus: true,
            error: None,
        });
        self.session.workspace.playing = false;
    }
    pub(super) fn edit_tag(&mut self, tag: &Tag) {
        self.begin(Kind::Tag);
        if let Some(f) = &mut self.form {
            f.tag_original = Some(tag.name.clone());
            f.name = tag.name.clone();
            f.tag_from = tag.from + f.origin;
            f.tag_to = tag.to + f.origin;
            f.tag_color = tag.color.clone();
        }
    }
    pub(super) fn request_replace(&mut self, intent: Intent) {
        if self.session.dirty() {
            self.begin(Kind::Replace);
            self.form.as_mut().unwrap().intent = Some(intent);
        } else if let Err(e) = self.replace(intent) {
            self.note(e);
        }
    }
    fn replace(&mut self, intent: Intent) -> Result<()> {
        let ik_example = matches!(&intent, Intent::IkExample);
        match intent {
            Intent::Open => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Abrir proyecto Pixel Craft")
                    .add_filter("Pixel Craft", &["pixelcraft"])
                    .pick_file()
                {
                    self.session.open(&path)?;
                } else {
                    return Ok(());
                }
            }
            Intent::File(path) => self.session.open(&path)?,
            Intent::IkExample => self.session.load_ik_example()?,
            Intent::Example => {
                self.session
                    .replace(example::project(), example::selection(), None, false)?
            }
            Intent::New(name, character, w, h, palette) => {
                let mut p = Project::new(&name, Character::new(&character, w, h)?)?;
                p.colors.palettes[0] = crate::palettes::preset(&palette)?;
                self.session.replace(p, Selection::default(), None, true)?;
            }
        }
        self.board = Default::default();
        if !ik_example {
            let bindings = self.session.workspace.bindings.clone();
            self.session.workspace = Workspace {
                bindings,
                ..Default::default()
            };
        }
        self.library_state = Default::default();
        self.swatches = Default::default();
        self.after_edit();
        Ok(())
    }
    pub(super) fn save(&mut self, copy: bool) -> bool {
        let safe_name: String = self
            .session
            .project()
            .name
            .chars()
            .map(|c| if "<>:\"/\\|?*".contains(c) { '_' } else { c })
            .collect();
        let path = if let Some(path) = self.session.file.as_ref().filter(|_| !copy) {
            path.clone()
        } else {
            let mut d = rfd::FileDialog::new()
                .set_title("Guardar proyecto Pixel Craft")
                .add_filter("Pixel Craft", &["pixelcraft"])
                .set_file_name(format!("{safe_name}.pixelcraft"));
            if let Some(parent) = self.session.file.as_deref().and_then(Path::parent) {
                d = d.set_directory(parent);
            }
            let Some(path) = d.save_file() else {
                return false;
            };
            path
        };
        match self.session.save(&path) {
            Ok(()) => {
                self.note(format!("Guardado en {}", path.display()));
                true
            }
            Err(e) => {
                self.note(e);
                false
            }
        }
    }
    pub(super) fn import_into(&mut self, folder: Option<u32>) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Importar sprite PNG")
            .add_filter("PNG", &["png"])
            .pick_file()
        else {
            return;
        };
        match storage::import_png(&path).and_then(|mut c| {
            c.folder = folder;
            self.session.import(self.session.selection(), c)
        }) {
            Ok(()) => {
                self.board = Default::default();
                self.after_edit();
            }
            Err(e) => self.note(e),
        }
    }
    fn submit_form(&mut self, f: &Form, ctx: &Context) -> Result<()> {
        let s = f.target;
        let op = match f.kind {
            Kind::CanvasDefault => Edit::SetCanvasDefault {
                width: f.w,
                height: f.h,
            },
            Kind::New => {
                name(&f.name)?;
                Character::new(&f.character, f.w, f.h)?;
                self.request_replace(Intent::New(
                    f.name.clone(),
                    f.character.clone(),
                    f.w,
                    f.h,
                    f.palette.clone(),
                ));
                return Ok(());
            }
            Kind::Folder => Edit::SetFolder {
                id: None,
                parent: f.folder,
                name: f.name.clone(),
            },
            Kind::RenameFolder => Edit::SetFolder {
                id: f.folder,
                parent: self
                    .session
                    .project()
                    .folders
                    .iter()
                    .find(|v| Some(v.id) == f.folder)
                    .and_then(|v| v.parent),
                name: f.name.clone(),
            },
            Kind::RemoveFolder => Edit::RemoveFolder {
                id: f.folder.ok_or("Elegí una carpeta.")?,
            },
            Kind::Group | Kind::RenameGroup => Edit::SetPaletteGroup {
                original: if f.kind == Kind::RenameGroup {
                    f.group.clone()
                } else {
                    None
                },
                name: f.name.clone(),
            },
            Kind::Character => Edit::CreateSprite {
                folder: f.folder,
                name: f.name.clone(),
                width: f.w,
                height: f.h,
            },
            Kind::Palette => Edit::CreatePalette {
                name: f.name.clone(),
                preset: (!f.palette.is_empty()).then(|| f.palette.clone()),
            },
            Kind::DuplicatePalette => Edit::DuplicatePalette {
                source: f.owner.clone(),
                name: f.name.clone(),
            },
            Kind::RenamePalette => Edit::RenamePalette {
                source: f.owner.clone(),
                name: f.name.clone(),
            },
            Kind::RemovePalette => Edit::RemovePalette {
                name: f.owner.clone(),
            },
            Kind::Effects => Edit::SetEffects { effects: f.effects },
            Kind::Tag => Edit::SetTag {
                original: f.tag_original.clone(),
                tag: Tag {
                    name: f.name.clone(),
                    from: f.tag_from - f.origin,
                    to: f.tag_to - f.origin,
                    color: f.tag_color.clone(),
                },
            },
            Kind::Layer => Edit::AddLayer {
                name: f.name.clone(),
            },
            Kind::Clip => {
                use crate::edit::Step;
                self.session.batch(vec![
                    Step {
                        bone: None,
                        selection: Some(s),
                        operation: Edit::AddClip {
                            name: f.name.clone(),
                            guide: Guide::Free,
                        },
                    },
                    Step {
                        bone: None,
                        selection: None,
                        operation: f.clip_edit(),
                    },
                ])?;
                self.session.workspace.region = None;
                self.session.workspace.tab = Tab::Animation;
                self.after_edit();
                return Ok(());
            }
            Kind::RenameProject => Edit::RenameProject {
                name: f.name.clone(),
            },
            Kind::RenameCharacter => Edit::RenameCharacter {
                name: f.name.clone(),
            },
            Kind::CopyCharacter => Edit::CopyCharacter {
                name: f.name.clone(),
            },
            Kind::RenameLayer => Edit::SetLayer {
                name: Some(f.name.clone()),
                visible: None,
                opacity: None,
            },
            Kind::RenameClip => Edit::RenameClip {
                name: f.name.clone(),
            },
            Kind::CopyClip => Edit::CopyClip {
                name: f.name.clone(),
            },
            Kind::RemoveCharacter => Edit::RemoveCharacter,
            Kind::RemoveClip => Edit::RemoveClip,
            Kind::RemoveLayer => Edit::RemoveLayer,
            Kind::RemoveFrame => Edit::RemoveFrame,
            Kind::Rate => f.clip_edit(),
            Kind::Keys => {
                self.session.set_bindings(f.bindings.clone())?;
                self.note("Atajos guardados.");
                return Ok(());
            }
            Kind::Color => {
                rgb(&f.name)?;
                if f.add_color {
                    let mut ops = vec![Edit::AddSwatch {
                        color: f.name.clone(),
                    }];
                    if f.group.is_some() {
                        ops.push(Edit::MoveSwatch {
                            color: f.name.clone(),
                            group: f.group.clone(),
                            before: None,
                        });
                    }
                    self.palette_batch(&f.owner, ops)?;
                }
                if f.add_color {
                    self.swatches.reveal(f.owner.clone());
                    self.swatches.active = f.group.clone();
                }
                self.session.workspace.color = f.name.to_ascii_uppercase();
                self.after_edit();
                return Ok(());
            }
            Kind::Export => {
                let Some(dir) = rfd::FileDialog::new()
                    .set_title("Carpeta de exportación")
                    .pick_folder()
                else {
                    return Ok(());
                };
                let out = export::write_atlas(
                    &dir,
                    self.session.project(),
                    s,
                    &Options {
                        scope: f.scope,
                        columns: f.columns,
                        godot: f.godot,
                    },
                )?;
                self.note(format!("Exportado en {}", out.display()));
                return Ok(());
            }
            Kind::Connect => {
                ctx.copy_text(self.config()?);
                self.note("Configuración MCP copiada.");
                return Ok(());
            }
            Kind::Replace => return Ok(()),
        };
        if matches!(f.kind, Kind::Group | Kind::RenameGroup) {
            self.palette_batch(&f.owner, vec![op])?;
        } else {
            self.session.edit(s, op)?;
        }
        if matches!(
            f.kind,
            Kind::Palette
                | Kind::RenamePalette
                | Kind::DuplicatePalette
                | Kind::RemovePalette
                | Kind::Group
                | Kind::RenameGroup
        ) {
            self.swatches
                .reveal(self.session.project().colors.current().name.clone());
            self.after_edit();
            if matches!(f.kind, Kind::Group | Kind::RenameGroup) {
                self.swatches.active = Some(f.name.trim().into());
            }
            return Ok(());
        }
        if f.kind == Kind::Folder
            && let Some(id) = self
                .session
                .project()
                .folders
                .iter()
                .find(|v| v.parent == f.folder && v.name == f.name.trim())
                .map(|v| v.id)
        {
            self.reveal_folder(Some(id));
            self.library_state.focus = Some(Some(id));
        }
        if f.kind == Kind::Character {
            self.library_state.focus = None;
            self.reveal_folder(f.folder);
        }
        if f.kind == Kind::Tag {
            self.session.workspace.active_tag = Some(f.name.trim().to_string());
        }
        self.session.workspace.region = None;
        self.after_edit();
        if f.kind == Kind::Character {
            self.session.workspace.tab = Tab::Drawing;
        }
        Ok(())
    }
    fn config(&self) -> Result<String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let slot = self
            .session
            .slot()
            .ok_or("La sesión local está deshabilitada.")?;
        serde_json::to_string_pretty(&json!({"mcpServers":{"pixel-craft":{"command":exe,"args":["--mcp","--session",slot.to_string()]}}})).map_err(|e|e.to_string())
    }
    pub(super) fn dialog(&mut self, ctx: &Context) {
        let Some(mut f) = self.form.take() else {
            return;
        };
        if f.revision != self.session.revision() {
            self.note("El proyecto cambió. Volvé a abrir la acción sobre su destino.");
            return;
        }
        let mut submit = false;
        let mut close = false;
        let mut discard = false;
        let panel = frame(PANEL, 20, 17)
            .corner_radius(9)
            .stroke(Stroke::new(1.0_f32, EDGE));
        let modal = Modal::new(Id::new("dialogo-pixel")).frame(panel).show(ctx, |ui| {
            ui.set_width(if f.kind == Kind::Keys { 440. } else { 348. });
            txt(ui, if f.scoped_color {"Añadir color"} else {f.kind.title()}, bold(21.), TEXT);
            if let Some(dest)=f.destination(self.session.project()){ui.add(Label::new(RichText::new(dest).font(body(13.)).color(AMBER)).wrap());}
            ui.add_space(8.);
            if matches!(f.kind, Kind::New | Kind::Character | Kind::Clip | Kind::Layer
                    | Kind::Folder | Kind::RenameFolder | Kind::Group | Kind::RenameGroup | Kind::RenameProject | Kind::RenameCharacter | Kind::CopyCharacter
                    | Kind::RenameClip | Kind::CopyClip | Kind::RenameLayer | Kind::Tag | Kind::Palette | Kind::DuplicatePalette | Kind::RenamePalette) {
                let label = if f.kind == Kind::New { "Proyecto" } else { "Nombre" };
                txt(ui, label, body(12.), MUTED);
                let name = ui.add(TextEdit::singleline(&mut f.name).desired_width(f32::INFINITY).char_limit(64));
                if f.focus {
                    name.request_focus();
                }
            }
            if f.kind == Kind::New {
                txt(ui, "Primer sprite", body(12.), MUTED);
                ui.add(TextEdit::singleline(&mut f.character).desired_width(f32::INFINITY).char_limit(64));
            }
            if matches!(f.kind, Kind::New | Kind::Character | Kind::CanvasDefault) {
                ComboBox::from_label("Tamaño del lienzo").selected_text(if f.w==f.h && CANVAS_PRESETS.contains(&f.w){format!("{} × {} px",f.w,f.h)}else{"Personalizado".into()}).show_ui(ui,|ui|{
                    for n in CANVAS_PRESETS{if ui.selectable_label(f.w==n&&f.h==n,format!("{n} × {n} px")).clicked(){f.w=n;f.h=n;}}
                });
                ui.horizontal(|ui| {
                    ui.label("Ancho");
                    ui.add(DragValue::new(&mut f.w).range(1..=128).suffix(" px"));
                    ui.add_space(8.);
                    ui.label("Alto");
                    ui.add(DragValue::new(&mut f.h).range(1..=128).suffix(" px"));
                });
            }
            match f.kind {
                Kind::Palette=>{ComboBox::from_label("Colores iniciales").selected_text(if f.palette.is_empty(){"Vacía"}else{&f.palette}).show_ui(ui,|ui|{
                    ui.selectable_value(&mut f.palette,String::new(),"Vacía");
                    for &(n,colors) in crate::palettes::PRESETS{ui.selectable_value(&mut f.palette,n.into(),format!("{n} · {}",colors.len()));}
                });}
                Kind::New=>{ComboBox::from_label("Paleta inicial").selected_text(&f.palette).show_ui(ui,|ui|{for &(n,_) in crate::palettes::PRESETS{ui.selectable_value(&mut f.palette,n.to_owned(),n);}});}
                Kind::RemoveFolder=>{ui.label(format!("Los sprites y subcarpetas de «{}» pasarán a la carpeta superior.",f.name));}
                Kind::Clip | Kind::Rate => f.timing_controls(ui),
                Kind::Tag=>{
                    let s=f.target;
                    let length=s.clip.map_or(1,|i|self.session.project().characters[s.character].clips[i].frames.len());
                    ui.horizontal(|ui|{
                        ui.label("Desde");ui.add(DragValue::new(&mut f.tag_from).range(f.origin..=length-1+f.origin));
                        ui.label("Hasta");ui.add(DragValue::new(&mut f.tag_to).range(f.origin..=length-1+f.origin));
                        edit_color(ui,&mut f.tag_color,"Color de la etiqueta en la línea de tiempo.");
                    });
                }
                Kind::Effects=>{
                    let s=f.target;
                    let mut c=self.session.project().characters[s.character].clone();
                    let e=&mut f.effects;
                    ComboBox::from_id_salt("mezcla").selected_text(e.blend.label()).show_ui(ui,|ui|{
                        for blend in crate::effects::Blend::ALL {ui.selectable_value(&mut e.blend,blend,blend.label());}
                    }).response.on_hover_text("Combina la capa con las que se encuentran debajo.");
                    ui.add(Slider::new(&mut e.hue,-180..=180).text("Tono").suffix("°"));
                    ui.add(Slider::new(&mut e.saturation,0..=200).text("Saturación").suffix(" %"));
                    ui.add(Slider::new(&mut e.brightness,-100..=100).text("Brillo"));
                    ui.add(Slider::new(&mut e.contrast,-100..=100).text("Contraste"));
                    if ui.small_button("Restablecer efectos").clicked(){*e=Default::default();}
                    let revision=self.session.revision();
                    if f.effects_preview.as_ref().is_none_or(|(v,old,_)|*v!=revision || old!=e){
                        c.layers[s.layer].effects = *e;
                        let rgba=pixels::composite(&c,c.frame(s).unwrap());
                        let tex=ctx.load_texture("Muestra de efectos",ColorImage::from_rgba_unmultiplied([c.width as usize,c.height as usize],&rgba),TextureOptions::NEAREST);
                        f.effects_preview=Some((revision,*e,tex));
                    }
                    let (rect,_)=ui.allocate_exact_size(vec2(ui.available_width(),115.),Sense::hover());checker(ui.painter(),rect,8.);
                    if let Some((_,_,tex))=&f.effects_preview {sprite(ui.painter(),tex.id(),[c.width,c.height],rect.shrink(4.));}
                }
                Kind::Color => {
                    let mut rgb = color(&f.name).to_array()[..3].try_into().unwrap_or([0; 3]);
                    ui.horizontal(|ui| {
                        if ui.color_edit_button_srgb(&mut rgb).changed() {
                            f.name = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
                        }
                        ui.add(TextEdit::singleline(&mut f.name).char_limit(7).desired_width(104.));
                    });
                    if !f.scoped_color {ui.checkbox(&mut f.add_color, format!("Añadir a «{}»",f.owner));}
                    if let Some(bank)=self.session.project().colors.palettes.iter().find(|p|p.name==f.owner) && f.add_color && !bank.groups.is_empty(){ComboBox::from_label("Categoría").selected_text(f.group.as_deref().unwrap_or("Sin categoría")).show_ui(ui,|ui|{
                        ui.selectable_value(&mut f.group,None,"Sin categoría");for g in &bank.groups{ui.selectable_value(&mut f.group,Some(g.name.clone()),&g.name);}
                    });}
                }
                Kind::Export => {
                    if self.session.selection().clip.is_some() {
                        ui.radio_value(&mut f.scope, Scope::Clip, "Animación actual");
                    }
                    ui.radio_value(&mut f.scope, Scope::Character, "Todas las animaciones del sprite");
                    ui.radio_value(&mut f.scope, Scope::Frame, "Solo el cuadro actual");
                    ui.horizontal(|ui| {
                        ui.label("Columnas del atlas");
                        ui.add(DragValue::new(&mut f.columns).range(1..=64));
                    });
                    ui.checkbox(&mut f.godot, "Incluir recurso para Godot 4");
                    txt(ui, "La carpeta incluye la hoja PNG y las regiones y tiempos en JSON.", body(13.), MUTED);
                }
                Kind::Connect => {
                    txt(ui, "Añadí este servidor a tu cliente MCP para trabajar sobre esta ventana.", body(14.), MUTED);
                    let mut config = self.config().unwrap_or_default();
                    ui.add(TextEdit::multiline(&mut config).font(TextStyle::Monospace).desired_width(f32::INFINITY).desired_rows(7));
                }
                Kind::Keys => f.shortcuts(ui),
                Kind::Replace => {
                    ui.label(format!("{} tiene cambios pendientes.", self.session.project().name));
                }
                Kind::RemovePalette | Kind::RemoveCharacter | Kind::RemoveClip | Kind::RemoveLayer | Kind::RemoveFrame => {
                    ui.label(format!("Se eliminará «{}». Podés recuperar el cambio con Deshacer.", f.name));
                }
                _ => {}
            }
            if let Some(error) = &f.error {
                txt(ui, error, body(13.), AMBER);
            }
            ui.add_space(10.);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = match f.kind {
                    Kind::Export => "Elegir carpeta",
                    Kind::Connect => "Copiar configuración",
                    Kind::Replace => "Guardar",
                    Kind::Palette => "Crear paleta",
                    Kind::Color if f.scoped_color => "Añadir color",
                    Kind::Group => "Crear categoría",
                    Kind::DuplicatePalette => "Duplicar",
                    Kind::RemovePalette => "Eliminar paleta",
                    Kind::New => "Crear proyecto",
                    Kind::Character => "Crear sprite",
                    Kind::Clip => "Crear animación",
                    Kind::Keys => "Guardar atajos",
                    Kind::Rate => "Aplicar",
                    _ => "Aceptar",
                };
                submit = button(ui, None, label, label, Tone::Primary).clicked();
                if f.kind == Kind::Replace {
                    discard = button(ui, None, "Descartar", "Descartar cambios y continuar", Tone::Quiet).clicked();
                }
                close = button(ui, None, "Cancelar", "Cerrar", Tone::Quiet).clicked();
            });
        });
        f.focus = false;
        if close || modal.should_close() {
            return;
        }
        if discard || submit && f.kind == Kind::Replace {
            if (discard || self.save(false))
                && let Some(intent) = f.intent.take()
                && let Err(e) = self.replace(intent)
            {
                self.note(e);
            }
            return;
        }
        if submit {
            if let Err(e) = self.submit_form(&f, ctx) {
                f.error = Some(e);
                self.form = Some(f);
            }
        } else {
            self.form = Some(f);
        }
    }
}
