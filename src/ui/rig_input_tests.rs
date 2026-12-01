use super::*;
use crate::selection::Area as PixelArea;
use eframe::App;

struct Window {
    app: Editor,
    ctx: Context,
    controls: HashMap<String, Rect>,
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
            for (_, node) in update.nodes {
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
    assert_eq!(w.character().bones.len(), 3);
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
