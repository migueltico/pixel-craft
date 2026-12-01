use super::*;
use crate::edit::{Edit, FrameMode};
use crate::pixels::{Ink, composite};
use crate::project::{Guide, rgb};
use std::fs;

fn blank() -> (Project, Selection) {
    (
        Project::new("Prueba", Character::new("Luna", 8, 8).unwrap()).unwrap(),
        Selection::default(),
    )
}
fn stroke(x: i32, y: i32, color: &str) -> Edit {
    Edit::Paint {
        region: None,
        pixel_perfect: false,
        tool: Ink::Pencil,
        color: color.into(),
        size: 1,
        points: vec![[x, y]],
    }
}
fn walk(p: &mut Project, s: Selection) -> Selection {
    edit::apply(
        p,
        s,
        Edit::AddClip {
            name: "Caminar".into(),
            guide: Guide::Walk,
        },
    )
    .unwrap()
}
#[test]
fn example_has_distinct_hand_drawn_poses_and_valid_assets() {
    let p = example::project();
    p.validate().unwrap();
    assert_eq!(p.characters.len(), 3);
    let fox = &p.characters[0];
    let a = &fox.clips[0];
    assert_eq!(a.frames.len(), 4);
    for (i, f) in a.frames.iter().enumerate() {
        assert_eq!(f.phase, Some(i as u8));
        assert_ne!(f.cels, a.frames[(i + 1) % 4].cels);
    }
    assert_ne!(fox.base.cels, a.frames[0].cels);
}
#[test]
fn beginner_can_build_four_phases_without_mutating_the_base_or_sibling() {
    let (mut p, base) = blank();
    edit::apply(&mut p, base, stroke(2, 3, "#112233")).unwrap();
    let first = walk(&mut p, base);
    let other = edit::apply(
        &mut p,
        base,
        Edit::AddClip {
            name: "Saltar".into(),
            guide: Guide::Free,
        },
    )
    .unwrap();
    let mut s = first;
    for phase in 1..4 {
        s = edit::apply(
            &mut p,
            s,
            Edit::AddFrame {
                mode: FrameMode::Next,
            },
        )
        .unwrap();
        edit::apply(&mut p, s, stroke(phase, 5, "#FFEEDD")).unwrap();
        assert_eq!(p.characters[0].frame(s).unwrap().phase, Some(phase as u8));
    }
    let c = &p.characters[0];
    assert_eq!(c.base.cels, c.frame(first).unwrap().cels);
    assert_eq!(c.base.cels, c.frame(other).unwrap().cels);
    assert_ne!(c.frame(s).unwrap().cels, c.base.cels);
    let second = edit::apply(
        &mut p,
        s,
        Edit::AddCharacter {
            name: "Sol".into(),
            width: 16,
            height: 12,
        },
    )
    .unwrap();
    assert_eq!(second.character, 1);
    assert_eq!(p.characters[0].clips.len(), 2);
    assert!(p.characters[1].base.cels[0].0.iter().all(|&b| b == 0));
}
#[test]
fn one_stroke_and_an_entire_clip_are_reversible_and_branching_discards_redo() {
    let dir = tempfile::tempdir().unwrap();
    let mut sess = Session::start(dir.path());
    let (p, s) = blank();
    sess.replace(p.clone(), s, None, true).unwrap();
    sess.edit(
        s,
        Edit::Paint {
            region: None,
            pixel_perfect: false,
            tool: Ink::Pencil,
            color: "#FA1110".into(),
            size: 1,
            points: vec![[0, 0], [7, 7]],
        },
    )
    .unwrap();
    sess.edit(
        s,
        Edit::AddClip {
            name: "A".into(),
            guide: Guide::Free,
        },
    )
    .unwrap();
    sess.travel(false).unwrap();
    assert!(sess.project().characters[0].clips.is_empty());
    sess.travel(false).unwrap();
    assert_eq!(sess.project(), &p);
    sess.travel(true).unwrap();
    let line = &sess.project().characters[0].base.cels[0].0;
    for i in 0..8 {
        assert_eq!(line[(i * 8 + i) * 4 + 3], 255);
    }
    sess.edit(s, stroke(1, 0, "#000000")).unwrap();
    assert!(sess.travel(true).is_err());
}
#[test]
fn layer_operations_follow_all_poses_while_pixels_remain_local() {
    let (mut p, s) = blank();
    edit::apply(&mut p, s, stroke(0, 0, "#FF0000")).unwrap();
    let clip = walk(&mut p, s);
    let t = edit::apply(&mut p, clip, Edit::AddLayer { name: "Luz".into() }).unwrap();
    edit::apply(&mut p, t, stroke(0, 0, "#0000FF")).unwrap();
    edit::apply(
        &mut p,
        t,
        Edit::SetLayer {
            name: None,
            visible: None,
            opacity: Some(128),
        },
    )
    .unwrap();
    let cap = |p: &Project, s: Selection| {
        let c = &p.characters[0];
        composite(c, c.frame(s).unwrap())[..4].to_vec()
    };
    assert_eq!(cap(&p, t), [127, 0, 128, 255]);
    assert_eq!(cap(&p, s), [255, 0, 0, 255]);
    edit::apply(
        &mut p,
        t,
        Edit::SetLayer {
            name: None,
            visible: Some(false),
            opacity: None,
        },
    )
    .unwrap();
    assert_eq!(cap(&p, t), [255, 0, 0, 255]);
    assert!(edit::apply(&mut p, t, stroke(1, 1, "#FFFFFF")).is_err());
    let t = edit::apply(&mut p, t, Edit::MoveLayer { to: 0 }).unwrap();
    edit::apply(&mut p, t, Edit::RemoveLayer).unwrap();
    p.validate().unwrap();
    assert_eq!(p.characters[0].base.cels.len(), 1);
}
#[test]
fn fill_stops_at_boundaries_and_transforms_clip_at_canvas_edges() {
    let mut bytes = vec![0; 4 * 4 * 4];
    let red = rgb("#AF0000").unwrap();
    let blue = rgb("#0000BB").unwrap();
    pixels::paint(&mut bytes, 4, 4, Ink::Pencil, 1, &[[2, 0], [2, 3]], red).unwrap();
    pixels::paint(&mut bytes, 4, 4, Ink::Fill, 1, &[[0, 0]], blue).unwrap();
    assert_eq!(&bytes[0..4], &blue);
    assert_eq!(&bytes[12..16], &[0; 4]);
    pixels::transform(&mut bytes, 4, 4, true, 0, 0, None).unwrap();
    assert_eq!(&bytes[0..4], &[0; 4]);
    pixels::transform(&mut bytes, 4, 4, false, -1, 0, None).unwrap();
    assert_eq!(&bytes[0..4], &red);
    pixels::paint(&mut bytes, 4, 4, Ink::Eraser, 3, &[[0, 0]], red).unwrap();
    assert_eq!(&bytes[0..4], &[0; 4]);
}
#[test]
fn moving_a_selected_foot_keeps_the_body_and_neighboring_pixels() {
    let mut bytes = vec![0; 6 * 4 * 4];
    let foot = rgb("#996633").unwrap();
    let body = rgb("#34AA88").unwrap();
    pixels::paint(&mut bytes, 6, 4, Ink::Pencil, 1, &[[2, 0], [2, 1]], body).unwrap();
    pixels::paint(&mut bytes, 6, 4, Ink::Pencil, 1, &[[1, 3], [2, 3]], foot).unwrap();
    pixels::paint(&mut bytes, 6, 4, Ink::Pencil, 1, &[[3, 2]], body).unwrap();
    pixels::transform(&mut bytes, 6, 4, false, 1, 0, Some(&[1, 2, 2, 2].into())).unwrap();
    let at = |x: usize, y: usize| &bytes[(y * 6 + x) * 4..(y * 6 + x) * 4 + 4];
    assert_eq!(at(2, 0), body);
    assert_eq!(at(3, 2), body);
    assert_eq!(at(1, 3), [0; 4]);
    assert_eq!(at(3, 3), foot);
}
#[test]
fn failed_commands_keep_the_current_project_and_history() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::start(dir.path());
    let (p, s) = blank();
    session.replace(p.clone(), s, None, true).unwrap();
    for command in [
        Edit::RemoveCharacter,
        Edit::RemoveLayer,
        stroke(700, -5, "#000000"),
        Edit::AddCharacter {
            name: " luna ".into(),
            width: 8,
            height: 8,
        },
    ] {
        assert!(session.edit(s, command).is_err());
        assert_eq!(session.project(), &p);
    }
    assert!(session.travel(false).is_err());
}
#[test]
fn export_matches_visible_pixels_names_regions_and_distinct_durations() {
    let dir = tempfile::tempdir().unwrap();
    let (mut p, s) = blank();
    let a = walk(&mut p, s);
    edit::apply(&mut p, a, stroke(0, 0, "#FA0D01")).unwrap();
    let t = edit::apply(
        &mut p,
        a,
        Edit::AddFrame {
            mode: FrameMode::Blank,
        },
    )
    .unwrap();
    edit::apply(&mut p, t, stroke(1, 1, "#1133FF")).unwrap();
    edit::apply(
        &mut p,
        t,
        Edit::Duration {
            ms: 180,
            all: false,
        },
    )
    .unwrap();
    let t = edit::apply(&mut p, t, Edit::MoveFrame { to: 0 }).unwrap();
    let t = edit::apply(
        &mut p,
        t,
        Edit::CopyClip {
            name: "Caminar lento".into(),
        },
    )
    .unwrap();
    edit::apply(&mut p, t, Edit::Duration { ms: 400, all: true }).unwrap();
    let opts = export::Options {
        scope: export::Scope::Character,
        columns: 3,
        godot: true,
    };
    let out = export::write_atlas(dir.path(), &p, t, &opts).unwrap();
    let png = image::open(out.join("sprites.png")).unwrap().into_rgba8();
    let m: export::Manifest =
        serde_json::from_slice(&fs::read(out.join("animaciones.json")).unwrap()).unwrap();
    assert_eq!(png.dimensions(), (24, 16));
    assert_eq!(m.animations[0].frames[0].duration_ms, 180);
    assert_eq!(m.animations[1].frames[1].duration_ms, 400);
    assert_eq!(m.animations[1].frames[1].y, 8);
    assert_eq!(png.get_pixel(1, 1).0, [17, 51, 255, 255]);
    assert_eq!(png.get_pixel(8, 0).0, [250, 13, 1, 255]);
    assert_eq!(png.get_pixel(23, 15).0, [0; 4]);
    assert!(out.join("animaciones.tres").is_file());
    assert_ne!(export::write_atlas(dir.path(), &p, t, &opts).unwrap(), out);
    let frame = export::write_atlas(
        dir.path(),
        &p,
        t,
        &export::Options {
            scope: export::Scope::Frame,
            columns: 64,
            godot: false,
        },
    )
    .unwrap();
    assert!(!frame.join("animaciones.tres").exists());
    assert_eq!(
        image::image_dimensions(frame.join("sprites.png")).unwrap(),
        (8, 8)
    );
}
#[test]
fn transparent_import_and_project_file_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Luz.png");
    let mut img = image::RgbaImage::new(7, 3);
    img.put_pixel(4, 2, image::Rgba([100, 150, 200, 120]));
    img.save(&path).unwrap();
    let c = storage::import_png(&path).unwrap();
    assert_eq!((c.width, c.height), (7, 3));
    assert_eq!(c.base.cels[0].0.as_slice(), img.as_raw());
    let p = Project::new("Muestra", c).unwrap();
    let file = dir.path().join("muestra.pixelcraft");
    storage::write_json(&file, &p).unwrap();
    assert_eq!(p, storage::open_project(&file).unwrap());
    image::RgbaImage::new(129, 1).save(&path).unwrap();
    assert!(storage::import_png(&path).is_err());
    let mut invalid = p.clone();
    invalid.version = 99;
    storage::write_json(&file, &invalid).unwrap();
    assert!(storage::open_project(&file).is_err());
}
#[test]
fn recovery_survives_restart_and_open_sessions_keep_separate_drafts() {
    let dir = tempfile::tempdir().unwrap();
    let (p, s) = blank();
    let mut a = Session::start(dir.path());
    a.replace(p.clone(), s, None, true).unwrap();
    a.edit(s, stroke(2, 4, "#88AA22")).unwrap();
    let expected = a.project().clone();
    let b = Session::start(dir.path());
    assert_ne!(b.project(), &expected);
    drop(a);
    let mut restored = Session::start(dir.path());
    assert_eq!(restored.project(), &expected);
    let file = dir.path().join("recuperado.pixelcraft");
    restored.save(&file).unwrap();
    drop(restored);
    let clean = Session::start(dir.path());
    assert_eq!(clean.file.as_ref(), Some(&file));
    assert_eq!(clean.project(), &expected);
}
#[test]
fn precise_clip_timing_bounds_and_reversible_growth() {
    use crate::timing::{NewFrames, Spacing};
    let mut p = example::project();
    let c = &mut p.characters[0].clips[0];
    for (f, ms) in c.frames.iter_mut().zip([20, 80, 160, 10000]) {
        f.duration_ms = ms;
    }
    for total in [80, 81, 259, 1001, 39999, 40000] {
        let mut clip = c.clone();
        clip.configure(4, total, Spacing::Proportional, NewFrames::Repeat, [48, 48])
            .unwrap();
        assert_eq!(clip.total_ms(), total);
        assert!(
            clip.frames
                .iter()
                .all(|f| (20..=10000).contains(&f.duration_ms))
        );
    }
    c.configure(6, 1000, Spacing::Uniform, NewFrames::Blank, [48, 48])
        .unwrap();
    assert_eq!(
        c.frames.iter().map(|f| f.duration_ms).collect::<Vec<_>>(),
        [167, 167, 167, 167, 166, 166]
    );
    assert!(c.frames[5].cels[0].0.iter().all(|b| *b == 0));
    let before = c.clone();
    assert!(
        c.configure(5, 99, Spacing::Uniform, NewFrames::Repeat, [48, 48])
            .is_err()
    );
    assert_eq!(&before, c);
}
#[test]
fn onion_ranges_tags_and_frame_merge_keep_art_and_time() {
    use crate::project::Tag;
    let (mut p, base) = blank();
    let mut s = walk(&mut p, base);
    edit::apply(&mut p, s, stroke(2, 2, "#FF0000")).unwrap();
    s = edit::apply(
        &mut p,
        s,
        Edit::AddFrame {
            mode: FrameMode::Blank,
        },
    )
    .unwrap();
    edit::apply(&mut p, s, stroke(4, 2, "#00FF00")).unwrap();
    s = edit::apply(
        &mut p,
        s,
        Edit::AddFrame {
            mode: FrameMode::Blank,
        },
    )
    .unwrap();
    let tag = Tag {
        name: "Salto".into(),
        from: 1,
        to: 2,
        color: "#FE8233".into(),
    };
    edit::apply(
        &mut p,
        s,
        Edit::SetTag {
            original: None,
            tag,
        },
    )
    .unwrap();
    let w = workspace::Workspace {
        onion: true,
        onion_previous: 3,
        onion_next: true,
        onion_next_count: 2,
        onion_wrap: true,
        active_tag: Some("Salto".into()),
        ..Default::default()
    };
    let a = &p.characters[0].clips[0];
    let ghosts = w.ghosts(a, 1);
    assert_eq!(ghosts.iter().map(|g| g.frame).collect::<Vec<_>>(), vec![2]);
    assert!(ghosts[0].alpha > 0);
    let duration = a.total_ms();
    s.frame = 0;
    edit::apply(&mut p, s, Edit::MergeNextFrame).unwrap();
    let c = &p.characters[0];
    let clip = &c.clips[0];
    assert_eq!(clip.frames.len(), 2);
    assert_eq!(clip.total_ms(), duration);
    assert_eq!((clip.tags[0].from, clip.tags[0].to), (0, 1));
    let pixels = composite(c, &clip.frames[0]);
    for x in [2, 4] {
        assert_eq!(pixels[(2 * 8 + x) * 4 + 3], 255);
    }
    p.validate().unwrap();
}
#[test]
fn shapes_perfect_corners_and_selected_dithered_gradient() {
    let mut buf = vec![0; 8 * 8 * 4];
    for ink in [Ink::Line, Ink::Rectangle, Ink::Ellipse] {
        buf.fill(0);
        pixels::paint(
            &mut buf,
            8,
            8,
            ink,
            1,
            &[[1, 1], [6, 6]],
            [240, 100, 50, 255],
        )
        .unwrap();
        assert!(buf.chunks_exact(4).filter(|p| p[3] != 0).count() >= 6);
        assert_eq!(buf[3], 0);
    }
    let points = [[1, 1], [2, 1], [2, 2], [2, 4]];
    buf.fill(0);
    pixels::paint_perfect(&mut buf, 8, 8, Ink::Pencil, &points, [230, 100, 20, 255]).unwrap();
    assert_eq!(buf[(8 + 2) * 4 + 3], 0);
    assert_eq!(buf[(8 + 1) * 4 + 3], 255);
    assert_eq!(buf[(4 * 8 + 2) * 4 + 3], 255);
    let mut g = pixels::Gradient {
        pattern: Default::default(),
        from: [1, 1],
        to: [6, 1],
        start_color: "#000000".into(),
        end_color: "#FFFFFF".into(),
        steps: 3,
        dither: false,
        region: Some([1, 1, 6, 4].into()),
    };
    buf.fill(0);
    g.draw(&mut buf, 8, 8).unwrap();
    let plain = buf.clone();
    g.dither = true;
    g.draw(&mut buf, 8, 8).unwrap();
    assert_ne!(plain, buf);
    assert_eq!(&buf[36..40], &[0, 0, 0, 255]);
    assert_eq!(&buf[56..60], &[255; 4]);
    assert_eq!(buf[3], 0);
}
#[test]
fn effects_palettes_and_bindings_round_trip_without_repainting() {
    use crate::controls::Binding;
    use crate::effects::{Blend, Effects};
    use crate::workspace::Tool;
    let (mut p, s) = blank();
    edit::apply(&mut p, s, stroke(1, 1, "#FF0000")).unwrap();
    let raw = p.characters[0].base.cels[0].clone();
    edit::apply(
        &mut p,
        s,
        Edit::SetEffects {
            effects: Effects {
                hue: 120,
                ..Default::default()
            },
        },
    )
    .unwrap();
    assert_eq!(
        &composite(&p.characters[0], &p.characters[0].base)[36..40],
        &[0, 255, 0, 255]
    );
    assert_eq!(raw, p.characters[0].base.cels[0]);
    let above = edit::apply(
        &mut p,
        s,
        Edit::DuplicateLayer {
            name: "Sombra".into(),
        },
    )
    .unwrap();
    edit::apply(
        &mut p,
        above,
        Edit::SetEffects {
            effects: Effects {
                blend: Blend::Multiply,
                ..Default::default()
            },
        },
    )
    .unwrap();
    assert_eq!(
        &composite(&p.characters[0], &p.characters[0].base)[36..40],
        &[0, 0, 0, 255]
    );
    let original = p.colors.current().colors.clone();
    edit::apply(
        &mut p,
        s,
        Edit::SavePalette {
            name: "Mía".into()
        },
    )
    .unwrap();
    edit::apply(
        &mut p,
        s,
        Edit::UsePalette {
            name: "Brasa".into(),
        },
    )
    .unwrap();
    assert_ne!(p.colors.current().colors, original);
    edit::apply(
        &mut p,
        s,
        Edit::UsePalette {
            name: "Mía".into()
        },
    )
    .unwrap();
    assert_eq!(p.colors.current().colors, original);
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::start(dir.path());
    let mut bindings = session.workspace.bindings.clone();
    assert_eq!(bindings.0[0][1], Binding::Tool(Tool::Eraser));
    assert_eq!(bindings.0[1][1], Binding::Tool(Tool::Picker));
    bindings.0[2][1] = Binding::Tool(Tool::Gradient);
    session.set_bindings(bindings.clone()).unwrap();
    drop(session);
    assert_eq!(Session::start(dir.path()).workspace.bindings, bindings);
    let mut old = serde_json::to_value(&p).unwrap();
    old["version"] = serde_json::json!(1);
    old.as_object_mut().unwrap().remove("active_palette");
    old["palette"] = serde_json::json!(original);
    old.as_object_mut().unwrap().remove("palettes");
    for layer in old["characters"][0]["layers"].as_array_mut().unwrap() {
        layer.as_object_mut().unwrap().remove("effects");
    }
    let decoded: Project = serde_json::from_value(old).unwrap();
    decoded.validate().unwrap();
    assert_eq!(decoded.version, 5);
    assert_eq!(decoded.characters[0].layers[0].effects, Effects::default());
}
#[test]
fn selection_masks_clip_gradients_holes_strokes_and_flood_connectivity() {
    use crate::selection::{Area, Combine, Query, Shape};
    let (w, h) = (7, 7);
    let mut buf = vec![0; 7 * 7 * 4];
    let put = |b: &mut [u8], x: u32, y: u32, color: [u8; 4]| {
        let i = ((y * w + x) * 4) as usize;
        b[i..i + 4].copy_from_slice(&color);
    };
    for y in 1..=5 {
        for x in 1..=5 {
            if x == 1 || x == 5 || y == 1 || y == 5 {
                put(&mut buf, x, y, [175, 76, 20, 255]);
            }
        }
    }
    put(&mut buf, 0, 0, [26, 40, 200, 255]);
    let old = buf.clone();
    let poly = Query {
        shape: Shape::Lasso,
        points: vec![[0, 1], [5, 0], [6, 5], [1, 6]],
        painted_only: true,
        ..Default::default()
    }
    .select(w, h, &buf, None)
    .unwrap();
    assert!(poly.has(1, 2) && !poly.has(3, 3) && !poly.has(0, 0));
    let g = pixels::Gradient {
        pattern: Default::default(),
        from: [1, 1],
        to: [5, 5],
        start_color: "#010203".into(),
        end_color: "#FF7711".into(),
        steps: 6,
        dither: true,
        region: Some(poly.clone()),
    };
    g.draw(&mut buf, w, h).unwrap();
    for i in 0..49 {
        if !poly.has(i % 7, i / 7) {
            let k = (i * 4) as usize;
            assert_eq!(buf[k..k + 4], old[k..k + 4]);
        }
    }
    let samples = Query {
        colors: vec!["#FF701C".into(), "#1A28C8".into()],
        tolerance: 18,
        ..Default::default()
    }
    .select(w, h, &old, None)
    .unwrap();
    assert!(samples.has(0, 0) && samples.has(1, 2) && !samples.has(3, 3));
    let exact = Query {
        colors: vec!["#FF701C".into()],
        tolerance: 0,
        ..Default::default()
    }
    .select(w, h, &old, None)
    .unwrap();
    assert_eq!(exact.count(), 0);
    let ellipse = Query {
        shape: Shape::Ellipse,
        points: vec![[1, 1], [5, 5]],
        ..Default::default()
    }
    .select(w, h, &buf, None)
    .unwrap();
    assert!(ellipse.has(3, 1) && !ellipse.has(1, 1));
    let cut = Query {
        area: Some(Area::Rect([1, 1, 1, 5])),
        combine: Combine::Subtract,
        ..Default::default()
    }
    .select(w, h, &old, Some(&samples))
    .unwrap();
    assert!(!cut.has(1, 2) && cut.has(5, 2));
    let islands = Area::Pixels {
        runs: vec![[3, 1, 2], [3, 4, 5]],
    };
    let mut clear = vec![0; 7 * 7 * 4];
    pixels::brush(
        &mut clear,
        w,
        h,
        pixels::Ink::Fill,
        1,
        &[[1, 3]],
        [9, 8, 7, 255],
        false,
        Some(&islands),
    )
    .unwrap();
    assert_eq!(clear.chunks_exact(4).filter(|p| p[3] > 0).count(), 2);
    let before = clear.clone();
    pixels::Gradient {
        pattern: Default::default(),
        region: Some(exact),
        ..g
    }
    .draw(&mut clear, w, h)
    .unwrap();
    assert_eq!(clear, before);
}

#[test]
fn opening_a_version_two_project_preserves_all_original_poses() {
    let project = crate::example::project();
    let mut encoded = serde_json::to_value(&project).unwrap();
    encoded["version"] = serde_json::json!(2);
    let loaded: Project = serde_json::from_value(encoded).unwrap();
    loaded.validate().unwrap();
    assert_eq!(loaded, project);
}
#[test]
fn ik_example_has_a_working_editable_three_link_leg() {
    let (p, s) = crate::example::articulated().unwrap();
    let c = &p.characters[0];
    assert_eq!(crate::skeleton::chain(c, "Pie").unwrap().len(), 3);
    let clip = &c.clips[s.clip.unwrap()];
    assert_eq!(clip.frames.len(), 3);
    assert_ne!(clip.frames[0].cels, clip.frames[1].cels);
    assert_ne!(clip.frames[1].cels, clip.frames[2].cels);
}
#[test]
fn weighted_envelopes_and_cap_styles_follow_the_selected_endpoint() {
    use crate::rig::{Cap, Influence};
    let (a, b) = ([5, 6], [13, 6]);
    let taper = Influence {
        head: 4,
        tip: 1,
        cap: Cap::Flat,
    };
    assert!(taper.contains([5, 10], a, b));
    assert!(!taper.contains([13, 9], a, b));
    assert!(!taper.contains([4, 6], a, b));
    let round = Influence {
        cap: Cap::Round,
        ..taper
    };
    assert!(round.contains([2, 6], a, b));
    assert!(!round.contains([1, 2], a, b));
    assert!(
        Influence {
            cap: Cap::Square,
            ..taper
        }
        .contains([1, 2], a, b)
    );
    let ellipse = Influence {
        cap: Cap::Ellipse,
        ..taper
    };
    assert!(ellipse.contains([8, 7], a, b));
    assert!(!ellipse.contains([1, 7], a, b));
    let (l, r) = taper.split(0.5);
    assert_eq!(l.tip, r.head);
    assert_eq!((l.head, r.tip), (4, 1));
}
#[test]
fn tiled_fill_gradients_and_radial_ink_share_one_masked_tile() {
    use crate::pattern::{Axes, Pattern};
    let (w, h) = (8, 8);
    let mut data = vec![0; 256];
    let seam = crate::selection::Area::from_fn(w, h, |x, y| (x == 0 || x == 7) && y == 3);
    let tiled = Pattern {
        tile: Axes::X,
        ..Default::default()
    };
    tiled
        .brush(
            &mut data,
            w,
            h,
            pixels::Ink::Fill,
            1,
            &[[7, 3]],
            [2, 3, 4, 255],
            false,
            Some(&seam),
        )
        .unwrap();
    let read = |b: &[u8], x: usize, y: usize| b[(y * 8 + x) * 4..(y * 8 + x) * 4 + 4].to_vec();
    assert_eq!(read(&data, 0, 3), [2, 3, 4, 255]);
    assert_eq!(read(&data, 0, 4), [0; 4]);
    pixels::Gradient {
        pattern: tiled,
        from: [7, 3],
        to: [8, 3],
        start_color: "#FFFFFF".into(),
        end_color: "#110000".into(),
        steps: 2,
        dither: false,
        region: Some(seam),
    }
    .draw(&mut data, w, h)
    .unwrap();
    assert_eq!(read(&data, 7, 3), [255; 4]);
    assert_eq!(read(&data, 0, 3), [17, 0, 0, 255]);
    let sym = Pattern {
        radial: 4,
        ..Default::default()
    };
    let mut data = vec![0; 256];
    sym.brush(
        &mut data,
        w,
        h,
        pixels::Ink::Pencil,
        1,
        &[[6, 2]],
        [80, 90, 100, 255],
        false,
        None,
    )
    .unwrap();
    for [x, y] in [[6, 2], [5, 6], [1, 5], [2, 1]] {
        assert_eq!(read(&data, x, y), [80, 90, 100, 255]);
    }
    assert_eq!(data.chunks_exact(4).filter(|p| p[3] > 0).count(), 4);
}
#[test]
fn version_four_preserves_saved_banks_and_the_unsaved_working_palette() {
    use serde_json::json;
    let (p, _) = blank();
    let mut old = serde_json::to_value(p).unwrap();
    old["version"] = json!(4);
    old.as_object_mut().unwrap().remove("active_palette");
    old["palette"] = json!(["#ABCDEF"]);
    old["palette_groups"] = json!([{"name":"Nubes","colors":["#ABCDEF"]}]);
    old["palettes"] = json!([{"name":"Paleta del proyecto","colors":["#112233"],"groups":[]}]);
    let migrated: Project = serde_json::from_value(old.clone()).unwrap();
    assert_eq!(migrated.colors.palettes.len(), 2);
    assert_eq!(migrated.colors.palettes[0].colors, ["#112233"]);
    let current = migrated.colors.current();
    assert_eq!(current.name, "Paleta del proyecto 2");
    assert_eq!(current.groups[0].name, "Nubes");
    assert_eq!(current.colors, ["#ABCDEF"]);
    assert_eq!(
        migrated,
        serde_json::from_value(serde_json::to_value(&migrated).unwrap()).unwrap()
    );
    old["palette"] = json!(["#112233"]);
    old["palette_groups"] = json!([]);
    let matched: Project = serde_json::from_value(old).unwrap();
    assert_eq!(matched.colors.palettes.len(), 1);
    assert_eq!(matched.colors.current().name, "Paleta del proyecto");
}
