use super::*;
use crate::selection::Area as PixelArea;
use eframe::App;

struct Window {
    app: Editor,
    ctx: Context,
    controls: HashMap<String, Rect>,
    labels: Vec<String>,
    _dir: tempfile::TempDir,
}
impl Window {
    fn open() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let ctx = Context::default();
        configure(&ctx);
        ctx.enable_accesskit();
        let mut session = Session::start(dir.path());
        agent::call(&mut session,"new_project",json!({"name":"Prueba de entrada","character":"Pata","width":16,"height":16,"discard_unsaved":true})).unwrap();
        let mut steps = Vec::new();
        for (p, color) in [
            ([2, 4], "#FF9511"),
            ([4, 4], "#996600"),
            ([8, 5], "#F05E20"),
            ([12, 12], "#EECC44"),
            ([14, 12], "#405090"),
        ] {
            steps.push(json!({"operation":{"type":"paint","tool":"pencil","size":1,"color":color,"points":[p]}}));
        }
        steps.push(json!({"operation":{"type":"add_clip","name":"Paso"}}));
        agent::call(&mut session, "apply_edits", json!({"steps":steps})).unwrap();
        session.workspace.region = Some(PixelArea::Pixels {
            runs: vec![[4, 2, 4], [5, 8, 8], [12, 12, 12]],
        });
        session.workspace.preview_running = false;
        let mut w = Self {
            app: Editor::with_session(&ctx, session, None, None),
            ctx,
            controls: Default::default(),
            labels: vec![],
            _dir: dir,
        };
        w.frame(vec![]);
        w.frame(vec![]);
        w.key(Key::K);
        w
    }
    fn frame(&mut self, events: Vec<Event>) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1550., 960.))),
            events,
            ..Default::default()
        };
        let output = self.ctx.run(input, |ctx| {
            self.app.update(ctx, &mut eframe::Frame::_new_kittest())
        });
        if let Some(update) = output.platform_output.accesskit_update {
            self.controls.clear();
            self.labels.clear();
            for (_, node) in update.nodes {
                self.labels
                    .extend(node.value().or_else(|| node.label()).map(str::to_owned));
                if let (Some(label), Some(r)) = (node.label(), node.bounds()) {
                    self.controls.insert(
                        label.to_owned(),
                        Rect::from_min_max(
                            pos2(r.x0 as f32, r.y0 as f32),
                            pos2(r.x1 as f32, r.y1 as f32),
                        ),
                    );
                }
            }
        }
    }
    fn key(&mut self, key: Key) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
    }
    fn control(&self, label: &str) -> Rect {
        *self.controls.get(label).unwrap_or_else(|| {
            panic!(
                "Control ausente: {label}. Visibles: {:?}",
                self.controls.keys()
            )
        })
    }
    fn gesture(&mut self, points: &[Pos2]) {
        let p = points[0];
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![button(p, true)]);
        for &p in &points[1..] {
            self.frame(vec![Event::PointerMoved(p)]);
        }
        self.frame(vec![button(*points.last().unwrap(), false)]);
        self.frame(vec![]);
    }
    fn draw(&mut self, points: &[[i32; 2]]) {
        let r = self.control("Lienzo de dibujo");
        let points = points
            .iter()
            .map(|&[x, y]| {
                r.min
                    + vec2(
                        (x as f32 + 0.5) * r.width() / 16.,
                        (y as f32 + 0.5) * r.height() / 16.,
                    )
            })
            .collect::<Vec<_>>();
        self.gesture(&points);
    }
    fn click(&mut self, label: &str) {
        let center = self.control(label).center();
        self.gesture(&[center]);
    }
    fn character(&self) -> &Character {
        &self.app.session.project().characters[0]
    }
    fn pixels(&self) -> Cel {
        let s = self.app.session.selection();
        self.character().frame(s).unwrap().cels[s.layer].clone()
    }
}

#[test]
fn canvas_chain_shared_joint_lasso_binding_and_pose_use_the_visible_controls() {
    let mut w = Window::open();
    let before = w.pixels();
    w.draw(&[[2, 3], [6, 3]]);
    w.draw(&[[10, 5]]);
    w.draw(&[[12, 8]]);
    assert!(w.character().bones.is_empty());
    w.key(Key::Enter);
    let bones = &w.character().bones;
    assert_eq!(
        bones.iter().map(|b| b.tip).collect::<Vec<_>>(),
        vec![[6, 3], [10, 5], [12, 8]]
    );
    assert_eq!(bones[2].parent.as_deref(), Some("Hueso 2"));
    assert_eq!(
        w.app.session.workspace.active_bone.as_deref(),
        Some("Hueso 3")
    );
    assert_eq!(w.pixels(), before);
    w.draw(&[[6, 3], [6, 4]]);
    assert_eq!(w.character().bones[0].tip, [6, 4]);
    assert_eq!(w.character().bones[1].rest.reference.pivot, [6, 4]);
    assert_eq!(w.pixels(), before);
    w.click("+ Cadena");
    w.draw(&[[2, 9], [6, 10]]);
    w.draw(&[[8, 13]]);
    w.key(Key::Escape);
    assert_eq!(w.character().bones.len(), 5);
    w.draw(&[[4, 4]]);
    assert_eq!(
        w.app.session.workspace.active_bone.as_deref(),
        Some("Hueso 1")
    );
    w.click("Selección exacta");
    w.click("Elegir con lazo");
    assert_eq!(w.app.session.workspace.tool, Tool::Magic);
    w.draw(&[[3, 1], [6, 1], [6, 6], [3, 6], [3, 1]]);
    assert_eq!(w.app.session.workspace.region.as_ref().unwrap().count(), 1);
    w.click("Vincular selección");
    assert_eq!(w.app.session.workspace.tool, Tool::Bone);
    let mask = crate::rig::owned(w.character(), w.app.session.selection(), "Hueso 1").unwrap();
    assert_eq!(
        mask,
        PixelArea::Pixels {
            runs: vec![[4, 4, 4]]
        }
    );
    assert_eq!(w.pixels(), before);
    w.click("Posar");
    assert_eq!(w.app.session.workspace.rig_mode, RigMode::Pose);
    w.draw(&[[2, 3], [2, 6]]);
    assert!(w.app.bones.pending_pose());
    assert_eq!(w.pixels(), before);
    w.click("+ Cuadro con pose");
    assert_eq!(w.app.session.selection().frame, 1);
    let after = w.pixels();
    let px = |cel: &Cel, x: usize, y: usize| cel.0[(y * 16 + x) * 4..(y * 16 + x + 1) * 4].to_vec();
    assert_eq!(px(&after, 4, 7), px(&before, 4, 4));
    assert_eq!(px(&after, 2, 4), px(&before, 2, 4));
    assert_eq!(px(&after, 14, 12), px(&before, 14, 12));
    assert_eq!(w.character().clips[0].frames[0].cels[0], before);
}
#[test]
fn branching_backspace_and_the_file_menu_keep_their_targets() {
    let mut w = Window::open();
    w.draw(&[[1, 2]]);
    w.draw(&[[4, 3]]);
    w.draw(&[[5, 5]]);
    w.key(Key::Backspace);
    w.draw(&[[8, 3]]);
    w.key(Key::Enter);
    assert_eq!(w.character().bones.len(), 2);
    assert_eq!(w.character().bones[1].tip, [8, 3]);
    w.draw(&[[2, 2]]);
    w.click("Continuar");
    w.draw(&[[6, 8]]);
    w.key(Key::Enter);
    let b = &w.character().bones;
    assert_eq!(b[2].parent.as_deref(), Some(b[0].name.as_str()));
    assert_eq!(b[2].rest.reference.pivot, b[0].tip);
    w.draw(&[[4, 3], [5, 3]]);
    let b = &w.character().bones;
    for i in [1, 2] {
        assert_eq!(b[i].rest.reference.pivot, [5, 3]);
    }
    assert_eq!(b[1].tip, [8, 3]);
    assert_eq!(b[2].tip, [6, 8]);
    w.click("Archivo");
    assert!(w.controls.contains_key("Abrir proyecto…"));
    w.key(Key::Escape);
    agent::call(
        &mut w.app.session,
        "apply_edits",
        json!({"steps":[{"operation":{"type":"rename_project","name":"Ojo"}}]}),
    )
    .unwrap();
    w.frame(vec![]);
    w.click("Archivo");
    assert!(w.controls.contains_key("Renombrar proyecto…"));
}
#[test]
fn library_actions_show_the_destination_and_timeline_drags_move_the_whole_layer() {
    let mut win = Window::open();
    agent::call(&mut win.app.session,"apply_edits",json!({"steps":[
        {"operation":{"type":"add_layer","name":"Sombras"}},
        {"operation":{"type":"paint","tool":"pencil","size":1,"color":"#BD5326","points":[[0,0]]}},
        {"operation":{"type":"set_folder","name":"Huerto"}},
        {"operation":{"type":"set_folder","parent":1,"name":"Frutas"}},
        {"operation":{"type":"create_sprite","folder":2,"name":"Tomate","width":16,"height":16}}
    ]})).unwrap();
    win.frame(vec![]);
    win.frame(vec![]);
    for name in [
        "Añadir al proyecto · Prueba de entrada",
        "Añadir a esta carpeta · Huerto",
        "Añadir a esta carpeta · Frutas",
        "Crear animación en Pata",
        "Crear animación en Tomate",
    ] {
        let plus = win.control(name);
        assert!(
            plus.right() < win.control("Lienzo de dibujo").left(),
            "Botón de biblioteca fuera de su panel: {name}"
        );
    }
    win.click("Crear animación en Pata");
    win.frame(vec![]);
    assert!(
        win.labels
            .iter()
            .any(|l| l.contains("Prueba de entrada") && l.ends_with("Pata")),
        "Modal {}. Controles {:?}",
        win.app.form.is_some(),
        win.controls.keys()
    );
    win.click("Crear animación");
    assert_eq!(win.character().clips.len(), 2, "{:?}", win.labels);
    assert!(win.app.session.project().characters[1].clips.is_empty());
    win.click("Crear animación en Tomate");
    win.frame(vec![]);
    assert!(
        win.labels
            .iter()
            .any(|l| l.contains("Huerto") && l.contains("Frutas") && l.ends_with("Tomate")),
        "Controles {:?}",
        win.controls.keys()
    );
    win.click("Crear animación");
    assert_eq!(win.app.session.selection().character, 1);
    assert_eq!(win.app.session.project().characters[1].clips.len(), 1);
    win.click("Paso");
    win.frame(vec![]);
    let before = win.character().clips[0].frames[0].cels.clone();
    let a = win.control("Pista Sombras");
    let b = win.control("Pista Dibujo");
    win.gesture(&[
        a.center(),
        a.center() - vec2(8., 0.),
        pos2(b.center().x, b.bottom() - 2.),
    ]);
    assert_eq!(win.character().layers[0].name, "Sombras");
    assert_eq!(
        win.character().clips[0].frames[0].cels,
        vec![before[1].clone(), before[0].clone()]
    );
    win.app.travel(false);
    assert_eq!(win.character().layers[1].name, "Sombras");
}
#[test]
fn middle_drag_pans_fitted_canvas_and_neighbor_strokes_wrap_without_a_chord_across_the_sprite() {
    let mut win = Window::open();
    win.key(Key::B);
    win.app.session.workspace.region = None;
    win.frame(vec![]);
    let orig = win.control("Lienzo de dibujo");
    let p = orig.center();
    let dest = p + vec2(31., -16.);
    let button = |pos, pressed| Event::PointerButton {
        pos,
        pressed,
        button: PointerButton::Middle,
        modifiers: Modifiers::NONE,
    };
    win.frame(vec![Event::PointerMoved(p), button(p, true)]);
    win.frame(vec![Event::PointerMoved(dest)]);
    win.frame(vec![button(dest, false)]);
    win.frame(vec![]);
    assert_eq!(win.app.session.workspace.pan, [31., -16.]);
    let moved = win.control("Lienzo de dibujo");
    assert!(moved.center().distance(orig.center() + vec2(31., -16.)) < 1.);
    win.app
        .session
        .patch_workspace(
            json!({"pattern":{"tile":"both","mirror":"y"},"zoom":5,"pan":[0,0],"color":"#EE9632"}),
        )
        .unwrap();
    win.frame(vec![]);
    win.frame(vec![]);
    let mosaic = win.control("Lienzo de dibujo");
    let sz = mosaic.width() / 48.;
    let origin = mosaic.min + vec2(16., 16.) * sz;
    let pixel = |x: f32, y: f32| origin + vec2(x + 0.5, y + 0.5) * sz;
    win.gesture(&[pixel(14., 2.), pixel(17., 2.)]);
    let img = win.pixels();
    for y in [2, 13] {
        for x in 0..16 {
            assert_eq!(
                img.0[(y * 16 + x) * 4 + 3] != 0,
                [0, 1, 14, 15].contains(&x)
            );
        }
    }
    win.key(Key::W);
    win.gesture(&[pixel(14., 2.), pixel(17., 2.)]);
    assert_eq!(
        win.app.session.workspace.region.as_ref().unwrap().count(),
        4
    );
}
