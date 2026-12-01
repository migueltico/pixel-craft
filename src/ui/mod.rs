mod bone_binding;
mod bones;
mod canvas;
mod forms;
mod icons;
mod outline;
#[cfg(test)]
mod rig_input_tests;
use icons::Icon;
mod drag;
mod inspector;
mod layers;
mod library;
mod panels;
mod selection_tools;
mod style;
mod swatches;
mod timeline;
mod tool_bar;
mod view_controls;
use super::{agent, edit::Edit, mcp, pixels, project::*, session::Session, workspace::*};
use base64::{Engine, engine::general_purpose::STANDARD};
use eframe::egui::*;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::Cursor,
    path::PathBuf,
    sync::mpsc::Sender,
    time::{Duration, Instant},
};
use style::*;

type TextureKey = (usize, Option<usize>, usize, Option<usize>, Option<[u8; 3]>);
#[derive(Default)]
struct SpriteTextures {
    textures: HashMap<TextureKey, TextureHandle>,
    cached_project: Option<std::sync::Arc<Project>>,
}
impl SpriteTextures {
    fn texture(
        &mut self,
        ctx: &Context,
        p: &std::sync::Arc<Project>,
        s: Selection,
        tint: u8,
        w: &Workspace,
    ) -> TextureId {
        if self
            .cached_project
            .as_ref()
            .is_none_or(|old| !std::sync::Arc::ptr_eq(old, p))
        {
            self.textures.clear();
            self.cached_project = Some(p.clone());
        }
        let layer = (tint != 0 && w.onion_layer_only).then_some(s.layer);
        let color = if tint != 0 && w.onion_mode == crate::onion::OnionMode::Tinted {
            let [r, g, b, _] = rgb(if tint == 1 {
                &w.tint_previous
            } else {
                &w.tint_next
            })
            .unwrap();
            Some([r, g, b])
        } else {
            None
        };
        // Color pickers can emit a new tint every mouse move. Limit abandoned GPU textures.
        if self.textures.len() > 640 {
            self.textures.clear();
        }
        let key = (s.character, s.clip, s.frame, layer, color);
        self.textures
            .entry(key)
            .or_insert_with(|| {
                let c = &p.characters[s.character];
                let mut rgba = pixels::compose(c, c.frame(s).unwrap(), layer);
                if let Some(color) = color {
                    for px in rgba.chunks_exact_mut(4) {
                        px[..3].copy_from_slice(&color);
                    }
                }
                ctx.load_texture(
                    format!("pix-{}-{:?}-{}-{tint}", s.character, s.clip, s.frame),
                    ColorImage::from_rgba_unmultiplied(
                        [c.width as usize, c.height as usize],
                        &rgba,
                    ),
                    TextureOptions::NEAREST,
                )
            })
            .id()
    }
}
pub struct Editor {
    session: Session,
    bridge: Option<mcp::Bridge>,
    form: Option<forms::Form>,
    logo: TextureHandle,
    images: SpriteTextures,
    selection_tools: selection_tools::SelectionTools,
    bones: bones::BoneEditor,
    library_state: library::LibraryState,
    swatches: swatches::Swatches,
    board: canvas::Board,
    notice: Option<(String, Instant)>,
    preview_frame: usize,
    elapsed: f64,
    preview_elapsed: f64,
    last_time: f64,
    timeline_zoom: f32,
    dragged_frame: Option<timeline::FrameDrag>,
    captures: Vec<(Instant, Sender<Result<Value>>)>,
}
impl Editor {
    pub fn new(cc: &eframe::CreationContext<'_>, file: Option<PathBuf>) -> Self {
        let ctx = &cc.egui_ctx;
        configure(ctx);
        let dir = mcp::data_dir();
        let mut session = Session::start(&dir);
        let mut note = session.take_notice();
        let bridge = session
            .slot()
            .and_then(|slot| match mcp::listen(&dir, slot, ctx.clone()) {
                Ok(b) => Some(b),
                Err(e) => {
                    note = Some(format!("No se pudo iniciar la conexión con IA. {e}"));
                    None
                }
            });
        let mut app = Self::with_session(ctx, session, bridge, note);
        if let Some(path) = file {
            app.request_replace(forms::Intent::File(path));
        }
        app
    }
    fn with_session(
        ctx: &Context,
        session: Session,
        bridge: Option<mcp::Bridge>,
        note: Option<String>,
    ) -> Self {
        let img = image::load_from_memory(include_bytes!("../../icons/icon.png"))
            .expect("Icono de Pixel Craft")
            .into_rgba8();
        let logo = ctx.load_texture(
            "Marca Pixel Craft",
            ColorImage::from_rgba_unmultiplied([128, 128], &img),
            TextureOptions::NEAREST,
        );
        Self {
            session,
            bridge,
            form: None,
            logo,
            images: Default::default(),
            selection_tools: Default::default(),
            bones: Default::default(),
            library_state: Default::default(),
            swatches: Default::default(),
            board: Default::default(),
            notice: note.map(|s| (s, Instant::now())),
            preview_frame: 0,
            elapsed: 0.,
            preview_elapsed: 0.,
            last_time: 0.,
            timeline_zoom: 1.0,
            dragged_frame: None,
            captures: vec![],
        }
    }
    fn note(&mut self, s: impl Into<String>) {
        self.notice = Some((s.into(), Instant::now()));
    }
    fn edit(&mut self, op: Edit) {
        let s = self.session.selection();
        self.edit_at(s, op);
    }
    fn edit_at(&mut self, s: Selection, op: Edit) {
        self.session.workspace.playing = false;
        match self.session.edit(s, op) {
            Ok(()) => self.after_edit(),
            Err(e) => self.note(e),
        }
    }
    fn after_edit(&mut self) {
        self.elapsed = 0.;
        self.preview_elapsed = 0.;
        self.preview_frame = self.session.selection().frame;
        if let Some(n) = self.session.take_notice() {
            self.note(n);
        }
    }
    fn select(&mut self, s: Selection) {
        self.library_state.focus = None;
        if let Err(e) = self.session.select(s) {
            self.note(e);
            return;
        }
        self.session.workspace.playing = false;
        self.board.reset_gesture();
        self.after_edit();
    }
    fn travel(&mut self, redo: bool) {
        if let Err(e) = self.session.travel(redo) {
            self.note(e);
        } else {
            self.session.workspace.region = None;
            self.after_edit();
        }
    }
    fn step(&mut self, d: i32) {
        let mut s = self.session.selection();
        let Some(i) = s.clip else {
            return;
        };
        let n = self.session.project().characters[s.character].clips[i]
            .frames
            .len() as i32;
        s.frame = (s.frame as i32 + d).rem_euclid(n) as usize;
        self.select(s);
    }
    fn toggle_play(&mut self) {
        self.dragged_frame = None;
        let s = self.session.selection();
        if s.clip.is_some_and(|i| {
            self.session.project().characters[s.character].clips[i]
                .frames
                .len()
                > 1
        }) {
            self.session.workspace.playing = !self.session.workspace.playing;
            self.session.workspace.region = None;
        }
    }
    fn add_frame(&mut self, mode: crate::edit::FrameMode) {
        self.edit(Edit::AddFrame { mode });
        self.session.workspace.region = None;
    }
    fn texture(
        &mut self,
        ctx: &Context,
        p: &std::sync::Arc<Project>,
        s: Selection,
        tint: u8,
    ) -> TextureId {
        self.images
            .texture(ctx, p, s, tint, &self.session.workspace)
    }
    fn process_agents(&mut self, ctx: &Context) {
        while let Some(req) = self
            .bridge
            .as_ref()
            .and_then(|b| b.requests.try_recv().ok())
        {
            if req.name == "capture_editor" {
                if req.args.as_object().is_none_or(|a| !a.is_empty()) {
                    let _ = req
                        .reply
                        .send(Err("La captura usa un objeto vacío.".into()));
                    continue;
                }
                self.captures.push((Instant::now(), req.reply));
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
                ctx.request_repaint_after(Duration::from_millis(80));
                continue;
            }
            let read = matches!(
                req.name.as_str(),
                "project_info" | "read_frame" | "export_atlas"
            );
            let prior = self.session.selection();
            let revision = self.session.revision();
            let result = agent::call(&mut self.session, &req.name, req.args);
            if result.is_ok() && !read {
                if revision != self.session.revision() || prior != self.session.selection() {
                    self.board.reset_gesture();
                    self.form = None;
                }
                self.after_edit();
            }
            let _ = req.reply.send(result);
        }
        if !self.captures.is_empty() {
            let screenshot = ctx.input(|i| {
                i.events.iter().find_map(|e| {
                    if let Event::Screenshot { image, .. } = e {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });
            if let Some(img) = screenshot {
                let bytes: Vec<_> = img.pixels.iter().flat_map(|p| p.to_array()).collect();
                let result = (|| -> Result<Value> {
                    let image =
                        image::RgbaImage::from_raw(img.size[0] as u32, img.size[1] as u32, bytes)
                            .ok_or("Captura inválida.")?;
                    let mut png = Cursor::new(vec![]);
                    image
                        .write_to(&mut png, image::ImageFormat::Png)
                        .map_err(|e| e.to_string())?;
                    Ok(
                        json!({"isError":false,"content":[{"type":"image","mimeType":"image/png","data":STANDARD.encode(png.into_inner())}]}),
                    )
                })();
                for (_, reply) in self.captures.drain(..) {
                    let _ = reply.send(result.clone());
                }
            } else {
                self.captures.retain(|(at, reply)| {
                    if at.elapsed() > Duration::from_secs(5) {
                        let _ = reply.send(Err("La ventana no produjo una captura.".into()));
                        false
                    } else {
                        true
                    }
                });
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }
    }
    fn advance(&mut self, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        let dt = ((now - self.last_time) * 1000.).clamp(0., 250.);
        self.last_time = now;
        let s = self.session.selection();
        let p = self.session.snapshot();
        let Some(clip) = s.clip.map(|i| &p.characters[s.character].clips[i]) else {
            self.preview_frame = 0;
            return;
        };
        if clip.frames.len() < 2 || self.form.is_some() {
            return;
        }
        let (first, last) = self.session.workspace.playback_bounds(clip);
        let advance = |index: &mut usize, elapsed: &mut f64| {
            if !(first..=last).contains(index) {
                *index = first;
                *elapsed = 0.;
            }
            *elapsed += dt;
            while *elapsed >= clip.frames[*index].duration_ms as f64 {
                *elapsed -= clip.frames[*index].duration_ms as f64;
                *index = if *index >= last { first } else { *index + 1 };
            }
            ctx.request_repaint_after(Duration::from_secs_f64(
                (clip.frames[*index].duration_ms as f64 - *elapsed).max(1.) / 1000.,
            ));
        };
        if self.session.workspace.playing {
            let mut next = s;
            advance(&mut next.frame, &mut self.elapsed);
            let _ = self.session.select(next);
        }
        if self.session.workspace.preview_running {
            advance(&mut self.preview_frame, &mut self.preview_elapsed);
        }
    }
    fn keys(&mut self, ctx: &Context) {
        if self.dragged_frame.is_some()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.dragged_frame = None;
            return;
        }
        if self.form.is_some() || self.bones.split.is_some() || ctx.wants_keyboard_input() {
            return;
        }
        let (pressed, mods) = ctx.input(|i| {
            (
                i.events
                    .iter()
                    .filter_map(|e| {
                        if let Event::Key {
                            key,
                            pressed: true,
                            repeat: false,
                            ..
                        } = e
                        {
                            Some(*key)
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>(),
                i.modifiers,
            )
        });
        for key in pressed {
            if mods.command || mods.ctrl {
                match key {
                    Key::Z => self.travel(mods.shift),
                    Key::Y => self.travel(true),
                    Key::S => {
                        self.save(mods.shift);
                    }
                    Key::O => self.request_replace(forms::Intent::Open),
                    Key::N => self.begin(forms::Kind::New),
                    _ => {}
                }
                continue;
            }
            if self.rig_key(key) {
                ctx.input_mut(|i| i.consume_key(mods, key));
                continue;
            }
            let tool = match key {
                Key::D => Some(Tool::Gradient),
                Key::V => Some(Tool::Move),
                Key::B => Some(Tool::Pencil),
                Key::L => Some(Tool::Line),
                Key::R => Some(Tool::Rectangle),
                Key::U => Some(Tool::Ellipse),
                Key::E => Some(Tool::Eraser),
                Key::F => Some(Tool::Fill),
                Key::I => Some(Tool::Picker),
                Key::H => Some(Tool::Hand),
                Key::M => Some(Tool::Select),
                Key::Q => Some(Tool::Lasso),
                Key::W => Some(Tool::Magic),
                Key::C => Some(Tool::ColorSelect),
                Key::K => Some(Tool::Bone),
                _ => None,
            };
            if let Some(t) = tool {
                self.set_tool(t);
                continue;
            }
            match key {
                Key::F1 => self.begin(forms::Kind::Keys),
                Key::X => std::mem::swap(
                    &mut self.session.workspace.color,
                    &mut self.session.workspace.secondary,
                ),
                Key::Space => self.toggle_play(),
                Key::Home if self.session.selection().clip.is_some() => self.select(Selection {
                    frame: 0,
                    ..self.session.selection()
                }),
                Key::End if self.session.selection().clip.is_some() => {
                    let s = self.session.selection();
                    let last = self.session.project().characters[s.character].clips
                        [s.clip.unwrap()]
                    .frames
                    .len()
                        - 1;
                    self.select(Selection { frame: last, ..s });
                }
                Key::G => self.session.workspace.grid ^= true,
                Key::O => self.session.workspace.onion ^= true,
                Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown
                    if self.session.workspace.region.is_some() =>
                {
                    let (dx, dy) = match key {
                        Key::ArrowLeft => (-1, 0),
                        Key::ArrowRight => (1, 0),
                        Key::ArrowUp => (0, -1),
                        _ => (0, 1),
                    };
                    self.transform(false, dx, dy);
                }
                Key::ArrowLeft => self.step(-1),
                Key::ArrowRight => self.step(1),
                Key::Escape => {
                    self.board.reset_gesture();
                    self.bones.cancel_drag();
                    self.selection_tools = Default::default();
                    self.session.workspace.region = None;
                }
                Key::Plus | Key::Equals => self.zoom(1),
                Key::Minus => self.zoom(-1),
                _ => {}
            }
        }
    }
    fn set_tool(&mut self, t: Tool) {
        if self.session.workspace.tool != t {
            self.board.reset_gesture();
            self.bones.cancel_drag();
            self.leaving_bone_tool(t);
            if t == Tool::ColorSelect {
                self.start_color_selection();
            }
            if t == Tool::Bone {
                self.session.workspace.edit_bone = None;
                if self.session.workspace.region.is_some() {
                    self.session.workspace.rig_mode = RigMode::Edit;
                    self.bones.capture_area = false;
                }
            }
        }
        self.session.workspace.tool = t;
        if t == Tool::Bone {
            self.session.workspace.tab = Tab::Rig;
        } else if self.session.workspace.tab == Tab::Rig && !self.choosing_bone_pixels() {
            self.session.workspace.tab = Tab::Drawing;
        }
        if matches!(
            t,
            Tool::Gradient
                | Tool::Select
                | Tool::Lasso
                | Tool::Magic
                | Tool::ColorSelect
                | Tool::Bone
        ) {
            self.session.workspace.playing = false;
        }
        if t == Tool::Select {
            self.note(
                "Arrastrá para seleccionar una parte. Arrastrá dentro del marco para moverla.",
            );
        }
    }
    fn zoom(&mut self, d: i32) {
        self.session.workspace.zoom = ((self.board.zoom as i32 + d).clamp(1, 48)) as u8;
    }
}
impl eframe::App for Editor {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.process_agents(ctx);
        self.keys(ctx);
        self.advance(ctx);
        self.header(ctx);
        self.footer(ctx);
        self.library(ctx);
        self.inspector(ctx);
        self.timeline(ctx);
        self.document_bar(ctx);
        CentralPanel::default()
            .frame(frame(BG, 0, 0))
            .show(ctx, |ui| self.canvas(ui));
        self.dialog(ctx);
        self.bone_dialog(ctx);
        drag::feedback(ctx, self.session.project(), self.session.revision());
        if let Some((msg, created)) = &self.notice {
            if created.elapsed() < Duration::from_secs(6) {
                Area::new(Id::new("estado transitorio"))
                    .anchor(Align2::CENTER_BOTTOM, vec2(0., -35.))
                    .order(Order::Tooltip)
                    .interactable(false)
                    .show(ctx, |ui| {
                        frame(SELECTED, 13, 8)
                            .corner_radius(6)
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(126, 74, 41)))
                            .show(ui, |ui| {
                                ui.set_max_width(560.);
                                txt(ui, msg, body(13.), TEXT);
                            });
                    });
                ctx.request_repaint_after(Duration::from_secs(1));
            } else {
                self.notice = None;
            }
        }
    }
}
#[cfg(test)]
mod visibility_tests {
    use super::*;
    #[test]
    fn an_inspector_snapshot_cannot_poison_the_four_timeline_thumbnails() {
        let ctx = Context::default();
        let w = Workspace::default();
        let mut cache = SpriteTextures::default();
        let mut project = std::sync::Arc::new(crate::example::project());
        let at = crate::example::selection();
        for visible in [false, true, false, true] {
            let inspector = project.clone();
            let snapshot = std::sync::Arc::make_mut(&mut project);
            snapshot.characters[at.character].layers[at.layer].visible = visible;
            let mut ids = Vec::new();
            let output = ctx.run(Default::default(), |ctx| {
                cache.texture(ctx, &inspector, at, 0, &w);
                for frame in 0..4 {
                    ids.push(cache.texture(ctx, &project, Selection { frame, ..at }, 0, &w));
                }
            });
            for id in ids {
                let (_, update) = output
                    .textures_delta
                    .set
                    .iter()
                    .find(|(candidate, _)| *candidate == id)
                    .expect("each thumbnail uses the new snapshot");
                let ImageData::Color(image) = &update.image else {
                    panic!("expected RGBA sprite")
                };
                assert_eq!(image.pixels.iter().any(|pixel| pixel.a() > 0), visible);
            }
        }
    }
}
