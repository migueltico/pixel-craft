use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

struct Client {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    id: u32,
}
impl Client {
    fn start(dir: &Path, desktop: bool) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pixel-craft"));
        command
            .arg("--mcp")
            .env("PIXEL_CRAFT_DATA_DIR", dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        if !desktop {
            command.arg("--headless");
        }
        let mut child = command.spawn().unwrap();
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().unwrap());
        let mut client = Self {
            child,
            input,
            output,
            id: 0,
        };
        let hello=client.request("initialize",json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"verificador","version":"1"}}));
        assert_eq!(hello["protocolVersion"], "2025-11-25");
        client.write(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        client
    }
    fn write(&mut self, v: &Value) {
        let stdin = self.input.as_mut().unwrap();
        writeln!(stdin, "{v}").unwrap();
        stdin.flush().unwrap();
    }
    fn request(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        self.write(&json!({"jsonrpc":"2.0","id":self.id,"method":method,"params":params}));
        let mut buf = String::new();
        assert_ne!(
            self.output.read_line(&mut buf).unwrap(),
            0,
            "El servidor terminó antes de responder"
        );
        let value: Value = serde_json::from_str(&buf).unwrap();
        assert_eq!(value["id"], self.id);
        assert!(value.get("error").is_none(), "{value}");
        value["result"].clone()
    }
    fn raw(&mut self, name: &str, arguments: Value) -> Value {
        self.request("tools/call", json!({"name":name,"arguments":arguments}))
    }
    fn call(&mut self, name: &str, arguments: Value) -> Value {
        let value = self.raw(name, arguments);
        assert_eq!(value["isError"], false, "{value}");
        value
    }
    fn data(&mut self, name: &str, arguments: Value) -> Value {
        let v = self.call(name, arguments);
        serde_json::from_str(v["content"][0]["text"].as_str().unwrap()).unwrap()
    }
}
impl Drop for Client {
    fn drop(&mut self) {
        self.input.take();
        let _ = self.child.wait();
    }
}

#[test]
fn stdio_client_can_author_inspect_undo_and_export_an_animation() {
    let tmp = tempfile::tempdir().unwrap();
    let mut client = Client::start(tmp.path(), false);
    let catalog = client.request("tools/list", json!({}));
    let tools = catalog["tools"].as_array().unwrap();
    let input = |name: &str| {
        &tools.iter().find(|tool| tool["name"] == name).unwrap()["inputSchema"]["properties"]
    };
    assert_eq!(
        input("new_project")["width"]["maximum"].as_f64(),
        Some(128.0)
    );
    assert_eq!(input("apply_edits")["steps"]["maxItems"], 256);
    assert_eq!(
        input("set_workspace")["onion_alpha"]["minimum"].as_f64(),
        Some(0.0)
    );
    for name in [
        "project_info",
        "select_context",
        "apply_edits",
        "read_frame",
        "export_atlas",
        "set_workspace",
        "capture_editor",
    ] {
        assert!(
            tools
                .iter()
                .any(|t| t["name"] == name && t["inputSchema"]["type"] == "object")
        );
    }
    client.call(
        "new_project",
        json!({"name":"Bosque","character":"Viajera","width":12,"height":10}),
    );
    let steps = json!([
        {"operation":{"type":"set_pixels","x":3,"y":4,"width":1,"height":1,"rgba":STANDARD.encode([245,164,69,255])}},
        {"operation":{"type":"add_clip","name":"Andar","guide":"walk"}},
        {"operation":{"type":"add_frame","mode":"next"}},
        {"operation":{"type":"transform","flip":false,"dx":1,"dy":0,"region":[3,4,1,1]}},
        {"operation":{"type":"duration","ms":180,"all":false}},
        {"operation":{"type":"add_frame","mode":"next"}},
        {"operation":{"type":"add_frame","mode":"next"}}
    ]);
    let initial = client.data("project_info", json!({}));
    let rev = initial["revision"].clone();
    client.call(
        "apply_edits",
        json!({"expected_revision":rev,"steps":steps}),
    );
    assert_eq!(
        client.raw(
            "apply_edits",
            json!({"expected_revision":rev,"steps":[{"operation":{"type":"remove_frame"}}]})
        )["isError"],
        true
    );
    let info = client.data("project_info", json!({}));
    assert_eq!(info["selection"]["frame"], 3);
    assert_eq!(info["characters"][0]["clips"][0]["frames"][3]["phase"], 3);
    let bad=client.raw("apply_edits",json!({"steps":[{"operation":{"type":"add_layer","name":"Detalles"}},{"operation":{"type":"set_pixels","x":100,"y":2,"width":1,"height":1,"rgba":"AAAAAA=="}}]}));
    assert_eq!(bad["isError"], true);
    assert_eq!(
        client.data("project_info", json!({}))["characters"][0]["layers"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let frame = client.call("read_frame", json!({"include_rgba":true,"scale":3}));
    let img = image::load_from_memory(
        &STANDARD
            .decode(frame["content"][1]["data"].as_str().unwrap())
            .unwrap(),
    )
    .unwrap()
    .into_rgba8();
    assert_eq!(img.dimensions(), (36, 30));
    assert_eq!(img.get_pixel(12, 12).0, [245, 164, 69, 255]);
    let raw: Value = serde_json::from_str(frame["content"][0]["text"].as_str().unwrap()).unwrap();
    let bytes = STANDARD.decode(raw["rgba"].as_str().unwrap()).unwrap();
    assert_eq!(bytes[(4 * 12 + 3) * 4 + 3], 0);
    client.call("history", json!({"redo":false}));
    assert_eq!(
        client.data("project_info", json!({}))["characters"][0]["clips"],
        json!([])
    );
    client.call("history", json!({"redo":true}));
    client.call(
        "set_workspace",
        json!({"tab":"drawing","onion":true,"size":3,"grid":true}),
    );
    assert_eq!(
        client.data("project_info", json!({}))["workspace"]["size"],
        3
    );
    let file = tmp.path().join("viajera.pixelcraft");
    client.call("save_project", json!({"path":file}));
    let out = client.data(
        "export_atlas",
        json!({"directory":tmp.path(),"options":{"scope":"character","columns":2,"godot":true}}),
    );
    let folder = Path::new(out["directory"].as_str().unwrap());
    assert!(folder.join("animaciones.tres").exists());
    assert_eq!(
        image::image_dimensions(folder.join("sprites.png")).unwrap(),
        (24, 20)
    );
    client.call("import_png", json!({"path":folder.join("sprites.png")}));
    assert_eq!(
        client.data("project_info", json!({}))["characters"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    client.call("open_project", json!({"path":file,"discard_unsaved":true}));
    assert_eq!(
        client.data("project_info", json!({}))["characters"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
#[test]
fn agent_controls_layer_effects_palettes_tags_and_precise_exposures() {
    let dir = tempfile::tempdir().unwrap();
    let mut agent = Client::start(dir.path(), false);
    agent.call(
        "new_project",
        json!({"name":"Taller","character":"Luz","width":8,"height":8}),
    );
    let steps = json!([
        {"operation":{"type":"gradient","from":[0,0],"to":[7,0],"start_color":"#FF0000","end_color":"#0000FF","steps":3,"dither":true}},
        {"operation":{"type":"save_palette","name":"Original"}},
        {"operation":{"type":"use_palette","name":"Brasa"}},
        {"operation":{"type":"set_effects","effects":{"hue":120}}},
        {"operation":{"type":"add_clip","name":"Pulso"}},
        {"operation":{"type":"configure_clip","frames":6,"total_ms":1000,"spacing":"uniform","new_frames":"repeat"}},
        {"operation":{"type":"set_tag","tag":{"name":"Centro","from":1,"to":3,"color":"#FF822A"}}}
    ]);
    agent.call("apply_edits", json!({"steps":steps}));
    let workspace = json!({"tab":"onion","active_tag":"Centro","onion":true,"onion_previous":3,"onion_next":true,
        "onion_next_count":2,"onion_layer_only":true,"onion_wrap":true,"onion_front":true,"onion_mode":"tinted",
        "tint_previous":"#C05088","tint_next":"#81AEFF","pixel_perfect":true});
    agent.call("set_workspace", workspace);
    let info = agent.data("project_info", json!({}));
    assert_eq!(info["workspace"]["active_tag"], "Centro");
    assert_eq!(info["palettes"][0]["name"], "Original");
    assert_eq!(info["characters"][0]["clips"][0]["total_ms"], 1000);
    assert_eq!(
        info["characters"][0]["clips"][0]["frames"][3]["start_ms"],
        501
    );
    let read = |a: &mut Client, args: Value| {
        let r = a.call("read_frame", args);
        let meta: Value = serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap();
        STANDARD.decode(meta["rgba"].as_str().unwrap()).unwrap()
    };
    assert_eq!(
        &read(&mut agent, json!({"include_rgba":true}))[..4],
        &[0, 255, 0, 255]
    );
    assert_eq!(
        &read(&mut agent, json!({"layer":0,"include_rgba":true}))[..4],
        &[255, 0, 0, 255]
    );
    let output = agent.data(
        "export_atlas",
        json!({"directory":dir.path(),"options":{"scope":"clip","columns":3,"godot":true}}),
    );
    let path = Path::new(output["directory"].as_str().unwrap());
    let manifest: Value =
        serde_json::from_slice(&fs::read(path.join("animaciones.json")).unwrap()).unwrap();
    assert_eq!(manifest["animations"][0]["tags"][0]["to"], 3);
    assert_eq!(
        image::open(path.join("sprites.png"))
            .unwrap()
            .to_rgba8()
            .get_pixel(0, 0)
            .0,
        [0, 255, 0, 255]
    );
    let file = dir.path().join("taller.pixelcraft");
    agent.call("save_project", json!({"path":file}));
    agent.call("open_project", json!({"path":file}));
    assert_eq!(agent.data("project_info", json!({}))["version"], 5);
}

#[test]
#[ignore = "Usa una ventana de prueba abierta con PIXEL_CRAFT_DATA_DIR."]
fn visible_editor_reflects_agent_edits_and_renders_its_native_surface() {
    let dir = std::env::var_os("PIXEL_CRAFT_DATA_DIR").expect("Carpeta dedicada de prueba");
    let dir = Path::new(&dir);
    let root = dir.parent().unwrap();
    let mut client = Client::start(dir, true);
    client.call("load_example", json!({"discard_unsaved":true}));
    client.call("set_workspace",json!({"tab":"animation","playing":false,"preview_running":false,"grid":false,"onion":false,"zoom":0}));
    fn screenshot(client: &mut Client, path: &Path) {
        let v = client.call("capture_editor", json!({}));
        let png = STANDARD
            .decode(v["content"][0]["data"].as_str().unwrap())
            .unwrap();
        assert!(image::load_from_memory(&png).unwrap().width() > 800);
        fs::write(path, png).unwrap();
    }
    screenshot(&mut client, &root.join("editor-nativo.png"));
    client.call("apply_edits",json!({"steps":[{"operation":{"type":"copy_clip","name":"Caminata lenta"}},{"operation":{"type":"duration","ms":240,"all":true}},{"operation":{"type":"add_layer","name":"Bufanda"}}]}));
    client.call(
        "set_workspace",
        json!({"tab":"precision","size":3,"grid":true}),
    );
    screenshot(&mut client, &root.join("precision-nativa.png"));
    let info = client.data("project_info", json!({}));
    assert_eq!(
        info["characters"][0]["clips"][2]["frames"][0]["duration_ms"],
        240
    );
    let file = root.join("lumbre.pixelcraft");
    client.call("save_project", json!({"path":file}));
    let target = client.data(
        "export_atlas",
        json!({"directory":root,"options":{"scope":"character","columns":4,"godot":true}}),
    );
    fs::write(
        root.join("atlas-verificado.txt"),
        target["directory"].as_str().unwrap(),
    )
    .unwrap();
    client.call("load_example", json!({"discard_unsaved":true}));
    client.call(
        "set_workspace",
        json!({"tab":"guide","grid":false,"size":1,"preview_running":true}),
    );
}
#[test]
fn a_corrected_knee_is_reusable_after_saving_and_other_frames_keep_their_pixels() {
    let dir = tempfile::tempdir().unwrap();
    let mut agent = Client::start(dir.path(), false);
    agent.call(
        "new_project",
        json!({"name":"Banco","character":"Zorro","width":10,"height":10,"discard_unsaved":true}),
    );
    fn draw(a: &mut Client, steps: Value) {
        a.call("apply_edits", json!({"steps":steps}));
    }
    fn bitmap(a: &mut Client) -> Vec<u8> {
        let v = a.data("read_frame", json!({"include_rgba":true}));
        STANDARD.decode(v["rgba"].as_str().unwrap()).unwrap()
    }
    fn px(image: &[u8], x: usize, y: usize) -> &[u8] {
        &image[(y * 10 + x) * 4..(y * 10 + x + 1) * 4]
    }
    draw(
        &mut agent,
        json!([
            {"operation":{"type":"paint","tool":"line","size":1,"color":"#DD6622","points":[[3,3],[3,6]]}},
            {"operation":{"type":"paint","tool":"pencil","size":1,"color":"#123456","points":[[5,3]]}}
        ]),
    );
    let original = bitmap(&mut agent);
    agent.call(
        "select_pixels",
        json!({"shape":"rectangle","points":[[2,3],[4,6]],"painted_only":true}),
    );
    draw(
        &mut agent,
        json!([{"operation":{"type":"bind_bone","name":"Rodilla","pivot":[3,3],"tip":[3,6]}}]),
    );
    assert_eq!(bitmap(&mut agent), original);
    draw(
        &mut agent,
        json!([
            {"operation":{"type":"add_clip","name":"Paso"}},
            {"operation":{"type":"pose_bone","name":"Rodilla","new_frame":true,"placement":{"pivot":[3,3],"angle":-90}}}
        ]),
    );
    let rotating=agent.data("read_frame",json!({"preview":{"name":"Rodilla","placement":{"pivot":[3,3],"angle":0}},"include_rgba":true}));
    assert_eq!(
        STANDARD.decode(rotating["rgba"].as_str().unwrap()).unwrap(),
        original
    );
    let bent = bitmap(&mut agent);
    assert_eq!(px(&bent, 6, 3), [221, 102, 34, 255]);
    assert_eq!(px(&bent, 3, 6)[3], 0);
    draw(
        &mut agent,
        json!([
            {"bone":"Rodilla","operation":{"type":"paint","tool":"pencil","size":1,"color":"#AADDFF","points":[[6,2]]}},
            {"bone":"Rodilla","operation":{"type":"paint","tool":"eraser","size":1,"color":"#000000","points":[[6,3]]}},
            {"operation":{"type":"save_bone_shape","name":"Rodilla","preset":"Pata corregida"}}
        ]),
    );
    let corrected = bitmap(&mut agent);
    draw(
        &mut agent,
        json!([{"operation":{"type":"pose_bone","new_frame":true,"name":"Rodilla","placement":{"pivot":[4,4],"angle":0}}}]),
    );
    let straight = bitmap(&mut agent);
    assert_eq!(px(&straight, 5, 7), [170, 221, 255, 255]);
    assert_eq!(px(&straight, 4, 7)[3], 0);
    assert_eq!(px(&straight, 5, 3), [18, 52, 86, 255]);
    agent.call("history", json!({"redo":false}));
    assert_eq!(bitmap(&mut agent), corrected);
    agent.call("history", json!({"redo":true}));
    assert_eq!(bitmap(&mut agent), straight);
    let file = dir.path().join("poses.pixelcraft");
    agent.call("save_project", json!({"path":file}));
    agent.call("open_project", json!({"path":file}));
    agent.call(
        "select_context",
        json!({"selection":{"character":0,"clip":0,"frame":0,"layer":0}}),
    );
    assert_eq!(bitmap(&mut agent), original);
    draw(
        &mut agent,
        json!([
            {"operation":{"type":"add_clip","name":"Salto"}},
            {"operation":{"type":"pose_bone","name":"Rodilla","variant":"Pata corregida","placement":{"pivot":[3,3],"angle":-90}}}
        ]),
    );
    assert_eq!(bitmap(&mut agent), corrected);
    let exported = agent.data(
        "export_atlas",
        json!({"directory":dir.path(),"options":{"scope":"clip","columns":1,"godot":true}}),
    );
    let atlas = image::open(Path::new(exported["directory"].as_str().unwrap()).join("sprites.png"))
        .unwrap()
        .to_rgba8();
    assert_eq!(atlas.as_raw(), &corrected);
    draw(
        &mut agent,
        json!([{"operation":{"type":"duplicate_layer","name":"Otra pata"}},{"operation":{"type":"move_layer","to":0}}]),
    );
    let info = agent.data("project_info", json!({}));
    let bones = info["characters"][0]["bones"].as_array().unwrap();
    assert_eq!(bones.len(), 2);
    assert_eq!(bones[0]["layer"], 1);
    assert_eq!(bones[1]["layer"], 0);
    draw(
        &mut agent,
        json!([{"operation":{"type":"remove_layer"}},{"operation":{"type":"add_frame","mode":"blank"}}]),
    );
    assert!(bitmap(&mut agent).chunks_exact(4).all(|p| p[3] == 0));
}
#[test]
fn linked_bones_share_pivots_and_an_ik_pose_can_be_previewed_keyed_and_reopened() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = Client::start(dir.path(), false);
    a.call(
        "new_project",
        json!({"name":"IK","character":"Pierna","width":24,"height":24,"discard_unsaved":true}),
    );
    a.call("apply_edits",json!({"steps":[
        {"operation":{"type":"paint","tool":"line","size":2,"color":"#F58631","points":[[12,6],[12,17]]}},
        {"operation":{"type":"bind_bone","name":"Muslo","area":[10,6,5,13],"pivot":[12,6],"tip":[12,10]}},
        {"operation":{"type":"bind_bone","name":"Pierna","parent":"Muslo","radius":3,"area":[10,10,5,9],"pivot":[1,1],"tip":[12,14]}},
        {"operation":{"type":"bind_bone","name":"Pie","parent":"Pierna","radius":2,"area":[10,14,5,5],"pivot":[2,2],"tip":[12,17]}},
        {"operation":{"type":"add_clip","name":"Paso"}}
    ]}));
    let base = a.data("read_frame", json!({"include_rgba":true}))["rgba"].clone();
    let cyc=a.raw("apply_edits",json!({"steps":[{"operation":{"type":"link_bone","name":"Muslo","parent":"Pie","radius":2}}]}));
    assert_eq!(cyc["isError"], true);
    let goal = json!({"target":[17,12],"links":3,"bend":"left"});
    let preview = a.data(
        "read_frame",
        json!({"include_rgba":true,"preview":{"name":"Pie","ik":goal}}),
    )["rgba"]
        .clone();
    assert_ne!(preview, base);
    assert_eq!(
        a.data("read_frame", json!({"include_rgba":true}))["rgba"],
        base
    );
    a.call("apply_edits",json!({"steps":[{"operation":{"type":"solve_ik","name":"Pie","goal":goal,"new_frame":true}}]}));
    assert_eq!(
        a.data("read_frame", json!({"include_rgba":true}))["rgba"],
        preview
    );
    fn endpoint(p: &Value, length: f64) -> [f64; 2] {
        let t = p["angle"].as_f64().unwrap().to_radians();
        [
            p["pivot"][0].as_f64().unwrap() - length * t.sin(),
            p["pivot"][1].as_f64().unwrap() + length * t.cos(),
        ]
    }
    let info = a.data("project_info", json!({}));
    let character = &info["characters"][0];
    let frames = &character["clips"][0]["frames"];
    assert_eq!(character["bones"][2]["parent"], "Pierna");
    assert_eq!(frames.as_array().unwrap().len(), 2);
    let poses = frames[1]["poses"].as_array().unwrap();
    let get = |n: &str| &poses.iter().find(|p| p["name"] == n).unwrap()["placement"];
    assert_eq!(get("Muslo")["pivot"], json!([12, 6]));
    for (parent, child) in [("Muslo", "Pierna"), ("Pierna", "Pie")] {
        let e = endpoint(get(parent), 4.);
        assert_eq!(get(child)["pivot"], json!(e.map(|v| v.round() as i32)));
    }
    let end = endpoint(get("Pie"), 3.);
    assert!((end[0] - 17.).hypot(end[1] - 12.) < 1.6);
    let path = dir.path().join("esqueleto.pixelcraft");
    a.call("save_project", json!({"path":path}));
    a.call("open_project", json!({"path":path}));
    a.call(
        "select_context",
        json!({"selection":{"character":0,"clip":0,"frame":1,"layer":0}}),
    );
    assert_eq!(
        a.data("read_frame", json!({"include_rgba":true}))["rgba"],
        preview
    );
    a.call(
        "select_context",
        json!({"selection":{"character":0,"clip":0,"frame":0,"layer":0}}),
    );
    assert_eq!(
        a.data("read_frame", json!({"include_rgba":true}))["rgba"],
        base
    );
    a.call("apply_edits",json!({"steps":[{"operation":{"type":"pose_bone","name":"Muslo","placement":{"pivot":[12,6],"angle":90}}}]}));
    let d = a.data("project_info", json!({}));
    let keys = d["characters"][0]["clips"][0]["frames"][0]["poses"]
        .as_array()
        .unwrap();
    assert_eq!(
        keys.iter().find(|p| p["name"] == "Pie").unwrap()["placement"],
        json!({"pivot":[4,6],"angle":90})
    );
}

#[test]
fn exact_and_capsule_binding_capture_only_their_pixels_and_subdivision_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let mut client = Client::start(dir.path(), false);
    client.call(
        "new_project",
        json!({"name":"Grupos","character":"Brazo","width":20,"height":20,"discard_unsaved":true}),
    );
    let draw = |c: &mut Client, steps: Value| {
        c.call("apply_edits", json!({"steps":steps}));
    };
    let bitmap = |c: &mut Client| {
        let frame = c.data("read_frame", json!({"include_rgba":true}));
        STANDARD.decode(frame["rgba"].as_str().unwrap()).unwrap()
    };
    fn pixel(im: &[u8], x: usize, y: usize) -> [u8; 4] {
        im[(y * 20 + x) * 4..(y * 20 + x + 1) * 4]
            .try_into()
            .unwrap()
    }
    draw(
        &mut client,
        json!([
            {"operation":{"type":"paint","tool":"line","size":1,"color":"#DD6611","points":[[3,8],[15,8]]}},
            {"operation":{"type":"paint","tool":"pencil","size":1,"color":"#BB2211","points":[[7,10]]}},
            {"operation":{"type":"paint","tool":"pencil","size":1,"color":"#22AACC","points":[[7,12]]}},
            {"operation":{"type":"paint","tool":"pencil","size":1,"color":"#22AACC","points":[[8,12]]}},
            {"operation":{"type":"bind_bone","name":"Brazo","pivot":[3,8],"tip":[15,8],"reach":2}},
            {"operation":{"type":"bind_bone","name":"Marca","pivot":[6,12],"tip":[8,12],"area":[7,12,1,1]}},
            {"operation":{"type":"paint","tool":"pencil","size":1,"color":"#FFABAA","points":[[12,7]]}},
            {"operation":{"type":"capture_bone","name":"Brazo","reach":2}},
            {"operation":{"type":"add_clip","name":"Prueba"}}
        ]),
    );
    let base = bitmap(&mut client);
    draw(
        &mut client,
        json!([
            {"operation":{"type":"pose_bone","name":"Brazo","placement":{"pivot":[3,5],"angle":0},"new_frame":true}},
            {"operation":{"type":"pose_bone","name":"Marca","placement":{"pivot":[5,12],"angle":0}}}
        ]),
    );
    let moved = bitmap(&mut client);
    assert_eq!(pixel(&moved, 7, 7), [187, 34, 17, 255]);
    assert_eq!(pixel(&moved, 12, 4), [255, 171, 170, 255]);
    assert_eq!(pixel(&moved, 12, 7)[3], 0);
    assert_eq!(pixel(&moved, 6, 12), [34, 170, 204, 255]);
    assert_eq!(pixel(&moved, 8, 12), [34, 170, 204, 255]);
    assert_eq!(pixel(&moved, 7, 12)[3], 0);
    draw(
        &mut client,
        json!([{"operation":{"type":"split_bone","name":"Brazo","child":"Antebrazo","at":0.5}}]),
    );
    assert_eq!(bitmap(&mut client), moved);
    let info = client.data("project_info", json!({}));
    assert_eq!(info["characters"][0]["bones"][0]["reach"], 2);
    assert_eq!(info["characters"][0]["bones"][1]["parent"], "Brazo");
    client.call("history", json!({"redo":false}));
    assert_eq!(
        client.data("project_info", json!({}))["characters"][0]["bones"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    client.call("history", json!({"redo":true}));
    let file = dir.path().join("cadena.pixelcraft");
    client.call("save_project", json!({"path":file}));
    client.call("open_project", json!({"path":file}));
    for (i, expected) in [base, moved].iter().enumerate() {
        client.call(
            "select_context",
            json!({"selection":{"character":0,"clip":0,"frame":i,"layer":0}}),
        );
        assert_eq!(&bitmap(&mut client), expected);
    }
}
#[test]
fn chain_editing_and_exact_rebinding_preserve_art_and_move_only_owned_pixels() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Client::start(dir.path(), false);
    app.call(
        "new_project",
        json!({"name":"Vínculos","character":"Marioneta","width":16,"height":16}),
    );
    let edit =
        |app: &mut Client, op: Value| app.data("apply_edits", json!({"steps":[{"operation":op}]}));
    let image = |app: &mut Client| {
        STANDARD
            .decode(
                app.data("read_frame", json!({"include_rgba":true}))["rgba"]
                    .as_str()
                    .unwrap(),
            )
            .unwrap()
    };
    let owned = |app: &mut Client, name: &str| {
        app.data(
            "set_workspace",
            json!({"tool":"bone","tab":"rig","active_bone":name}),
        );
        app.data("project_info", json!({}))["active_binding"].clone()
    };
    let paint = |app: &mut Client, p: [i32; 2], color: &str| {
        edit(
            app,
            json!({"type":"paint","tool":"pencil","size":1,"color":color,"points":[p]}),
        );
    };
    for (p, color) in [
        ([2, 4], "#FF9511"),
        ([4, 4], "#996600"),
        ([8, 5], "#F05E20"),
        ([12, 12], "#EECC44"),
        ([14, 12], "#405090"),
    ] {
        paint(&mut app, p, color);
    }
    let original = image(&mut app);
    edit(
        &mut app,
        json!({"type":"create_bone_chain","names":["Muslo","Pierna","Pie"],"points":[[2,3],[6,3],[10,5],[12,8]],"area":{"runs":[[4,2,4],[5,8,8],[12,12,12]]},"radius":0}),
    );
    assert_eq!(image(&mut app), original);
    assert_eq!(owned(&mut app, "Muslo")["pixel_count"], 2);
    assert_eq!(owned(&mut app, "Pierna")["pixel_count"], 1);
    assert_eq!(owned(&mut app, "Pie")["area"], json!({"runs":[[12,12,12]]}));
    edit(&mut app, json!({"type":"add_clip","name":"Paso"}));
    edit(
        &mut app,
        json!({"type":"pose_bone","name":"Pierna","placement":{"pivot":[6,3],"angle":45},"new_frame":true}),
    );
    let posed = image(&mut app);
    assert_ne!(posed, original);
    let rest = |app: &mut Client, i: i32| {
        app.call(
            "select_context",
            json!({"selection":{"character":0,"clip":0,"frame":i,"layer":0}}),
        );
    };
    for (name, end, to) in [
        ("Muslo", "head", [1, 3]),
        ("Pierna", "head", [6, 4]),
        ("Pie", "tip", [13, 8]),
    ] {
        edit(
            &mut app,
            json!({"type":"move_bone_joint","name":name,"joint":end,"to":to}),
        );
        assert_eq!(image(&mut app), posed);
    }
    let info = app.data("project_info", json!({}));
    let bones = &info["characters"][0]["bones"];
    assert_eq!(bones[0]["pivot"], json!([1, 3]));
    assert_eq!(bones[0]["tip"], json!([6, 4]));
    assert_eq!(bones[1]["pivot"], bones[0]["tip"]);
    assert_eq!(bones[1]["tip"], json!([10, 5]));
    assert_eq!(bones[2]["pivot"], bones[1]["tip"]);
    assert_eq!(bones[2]["tip"], json!([13, 8]));
    rest(&mut app, 0);
    assert_eq!(image(&mut app), original);
    app.call(
        "select_pixels",
        json!({"area":[4,4,1,1],"painted_only":true}),
    );
    edit(&mut app, json!({"type":"assign_bone","name":"Muslo"}));
    assert_eq!(owned(&mut app, "Muslo")["area"], json!({"runs":[[4,4,4]]}));
    assert_eq!(image(&mut app), original);
    app.call("history", json!({"redo":false}));
    assert_eq!(owned(&mut app, "Muslo")["pixel_count"], 2);
    app.call("history", json!({"redo":true}));
    let before = app.data("project_info", json!({}))["revision"].clone();
    let fail=app.raw("apply_edits",json!({"steps":[{"operation":{"type":"move_bone_joint","name":"Muslo","joint":"tip","to":[1,3]}}]}));
    assert_eq!(fail["isError"], true);
    assert_eq!(app.data("project_info", json!({}))["revision"], before);
    edit(
        &mut app,
        json!({"type":"rename_bone","name":"Muslo","new":"Cadera"}),
    );
    let file = dir.path().join("cadena.pixelcraft");
    app.call("save_project", json!({"path":file}));
    app.call("open_project", json!({"path":file}));
    rest(&mut app, 1);
    assert_eq!(image(&mut app), posed);
    rest(&mut app, 0);
    assert_eq!(image(&mut app), original);
    assert_eq!(owned(&mut app, "Cadera")["pixel_count"], 1);
    assert_eq!(
        app.data("project_info", json!({}))["characters"][0]["bones"][1]["parent"],
        "Cadera"
    );
    edit(
        &mut app,
        json!({"type":"pose_bone","name":"Cadera","placement":{"pivot":[1,5],"angle":0},"new_frame":true}),
    );
    let moved = image(&mut app);
    fn px(img: &[u8], x: usize, y: usize) -> &[u8] {
        &img[(y * 16 + x) * 4..(y * 16 + x + 1) * 4]
    }
    assert_eq!(px(&moved, 4, 6), px(&original, 4, 4));
    assert_eq!(px(&moved, 4, 4)[3], 0);
    assert_eq!(px(&moved, 2, 4), px(&original, 2, 4));
    assert_eq!(px(&moved, 14, 12), px(&original, 14, 12));
}
#[test]
fn reparenting_attaches_the_rest_joint_and_rebinding_preserves_translucent_overlaps() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = Client::start(dir.path(), false);
    app.call(
        "new_project",
        json!({"name":"Solapes","character":"Pieza","width":16,"height":16}),
    );
    let op = |app: &mut Client, v: Value| {
        app.call("apply_edits", json!({"steps":[{"operation":v}]}));
    };
    let rgba = |app: &mut Client| {
        app.data("read_frame", json!({"layer":0,"include_rgba":true}))["rgba"].clone()
    };
    for (i, (x, color)) in [
        (2, [50u8, 193, 179, 117]),
        (5, [188, 84, 32, 153]),
        (9, [113, 70, 204, 207]),
    ]
    .into_iter()
    .enumerate()
    {
        op(
            &mut app,
            json!({"type":"set_pixels","x":x,"y":3,"width":1,"height":1,"rgba":STANDARD.encode(color)}),
        );
        op(
            &mut app,
            json!({"type":"create_bone_chain","names":[format!("Grupo {i}")],"points":[[x,3],[x,7]],"area":[x,3,1,1]}),
        );
    }
    for i in [1, 2] {
        op(
            &mut app,
            json!({"type":"pose_bone","name":format!("Grupo {i}"),"placement":{"pivot":[2,3],"angle":0}}),
        );
    }
    let blended = rgba(&mut app);
    op(
        &mut app,
        json!({"type":"assign_bone","name":"Grupo 1","area":[2,3,1,1]}),
    );
    assert_eq!(rgba(&mut app), blended);
    app.call("set_workspace", json!({"active_bone":"Grupo 0"}));
    assert_eq!(
        app.data("project_info", json!({}))["active_binding"]["pixel_count"],
        1
    );
    op(
        &mut app,
        json!({"type":"link_bone","name":"Grupo 1","parent":"Grupo 0","radius":0}),
    );
    let info = app.data("project_info", json!({}));
    let b = &info["characters"][0]["bones"];
    assert_eq!(b[1]["pivot"], b[0]["tip"]);
    assert_eq!(b[1]["tip"], json!([5, 7]));
}
#[test]
fn folders_palette_groups_and_rigged_clips_survive_move_undo_and_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let mut api = Client::start(dir.path(), false);
    api.call("new_project",json!({"name":"Mi granja","sprite":"Tomate","width":16,"height":12,"palette":"Atelier · 64","discard_unsaved":true}));
    let init = api.data("project_info", json!({}));
    assert_eq!(init["canvas_default"], json!([16, 12]));
    assert_eq!(init["palette"].as_array().unwrap().len(), 64);
    let swatch = init["palette"][1].clone();
    api.call("apply_edits",json!({"steps":[
        {"operation":{"type":"set_folder","name":"Cultivos"}},{"operation":{"type":"set_folder","name":"Hortalizas","parent":1}},
        {"operation":{"type":"move_sprite","folder":2}},{"operation":{"type":"set_palette_group","name":"Cielo"}},
        {"operation":{"type":"move_swatch","color":swatch,"group":"Cielo"}},{"operation":{"type":"save_palette","name":"Granja"}},
        {"operation":{"type":"add_clip","name":"Crecer"}},{"operation":{"type":"add_layer","name":"Tallo"}},
        {"operation":{"type":"paint","tool":"line","size":1,"color":"#BB6820","points":[[2,4],[11,4]]}},
        {"operation":{"type":"create_bone_chain","points":[[2,4],[11,4]],"names":["Hoja"],"envelope":{"head":4,"tip":1,"cap":"flat"}}},
        {"operation":{"type":"pose_bone","name":"Hoja","placement":{"pivot":[2,4],"angle":25},"new_frame":true}},
        {"operation":{"type":"create_sprite","name":"Brote","width":16,"height":12,"folder":1}}
    ]}));
    let src = json!({"character":0,"clip":0,"frame":1,"layer":1});
    let raster =
        api.data("read_frame", json!({"selection":src,"include_rgba":true}))["rgba"].clone();
    let rejected = api.raw(
        "apply_edits",
        json!({"steps":[{"operation":{"type":"set_folder","id":1,"parent":2,"name":"Cultivos"}}]}),
    );
    assert_eq!(rejected["isError"], true);
    api.call(
        "apply_edits",
        json!({"steps":[{"selection":src,"operation":{"type":"move_clip","sprite":1}}]}),
    );
    let moved = api.data("project_info", json!({}));
    assert_eq!(moved["context"]["sprite"], "Brote");
    assert_eq!(moved["context"]["folders"], json!(["Cultivos"]));
    assert_eq!(moved["context"]["layer"], "Tallo");
    assert_eq!(moved["characters"][0]["clips"].as_array().unwrap().len(), 0);
    assert_eq!(moved["characters"][1]["bones"][0]["envelope"]["head"], 4);
    assert_eq!(
        api.data("read_frame", json!({"include_rgba":true}))["rgba"],
        raster
    );
    api.call("history", json!({"redo":false}));
    let undone = api.data("project_info", json!({}));
    assert_eq!(undone["characters"][0]["clips"][0]["name"], "Crecer");
    api.call("history", json!({"redo":true}));
    api.call("apply_edits",json!({"steps":[{"operation":{"type":"use_palette","name":"Brasa"}},{"operation":{"type":"use_palette","name":"Granja"}}]}));
    let file = dir.path().join("cultivo.pixelcraft");
    api.call("save_project", json!({"path":file}));
    api.call("open_project", json!({"path":file}));
    let project = api.data("project_info", json!({}));
    assert_eq!(project["palette_groups"][0]["colors"], json!([swatch]));
    assert_eq!(project["characters"][0]["folder"], 2);
    assert_eq!(project["characters"][1]["clips"][0]["frame_count"], 2);
}
#[test]
fn named_palettes_move_whole_groups_and_preserve_the_active_bank_across_save() {
    let tmp = tempfile::tempdir().unwrap();
    let mut api = Client::start(tmp.path(), false);
    api.call(
        "new_project",
        json!({"name":"Jardín","sprite":"Hoja","width":16,"height":16,"discard_unsaved":true}),
    );
    api.call("apply_edits",json!({"steps":[
        {"operation":{"type":"create_palette","name":"Exterior"}},
        {"operation":{"type":"add_swatch","color":"#456712"}},
        {"operation":{"type":"set_palette_group","name":"Césped"}},
        {"operation":{"type":"move_swatch","color":"#456712","group":"Césped"}},
        {"operation":{"type":"duplicate_palette","source":"Exterior","name":"Variación"}},
        {"operation":{"type":"create_palette","name":"Cielo","preset":"Brasa"}},
        {"operation":{"type":"transfer_palette_group","source":"Exterior","palette":"Cielo","name":"Césped"}}
    ]}));
    let project = api.data("project_info", json!({}));
    assert_eq!(project["active_palette"], "Cielo");
    assert!(project["palette_groups"][0]["colors"] == json!(["#456712"]));
    let rejected=api.raw("apply_edits",json!({"steps":[{"operation":{"type":"rename_palette","source":"Exterior","name":"Noche"}},{"operation":{"type":"transfer_palette_group","source":"Variación","palette":"Cielo","name":"Césped"}}]}));
    assert_eq!(rejected["isError"], true);
    assert_eq!(
        api.data("project_info", json!({}))["palettes"],
        project["palettes"]
    );
    api.call("apply_edits",json!({"steps":[
        {"operation":{"type":"transfer_swatch","source":"Cielo","palette":"Exterior","color":"#456712"}},
        {"operation":{"type":"rename_palette","source":"Exterior","name":"Noche"}},
        {"operation":{"type":"move_palette","name":"Noche","before":"Variación"}},
        {"operation":{"type":"remove_palette","name":"Variación"}}
    ]}));
    let file = tmp.path().join("colores.pixelcraft");
    api.call("save_project", json!({"path":file}));
    api.call("open_project", json!({"path":file}));
    let reopened = api.data("project_info", json!({}));
    assert_eq!(reopened["context"]["palette"], "Noche");
    assert_eq!(reopened["palette"], json!(["#456712"]));
    api.call("set_workspace", json!({"frame_number_origin":0}));
    assert_eq!(
        api.data("project_info", json!({}))["context"]["frame_number"],
        0
    );
    assert_eq!(
        api.raw("set_workspace", json!({"frame_number_origin":2}))["isError"],
        true
    );
}
