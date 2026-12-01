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
    assert_eq!(agent.data("project_info", json!({}))["version"], 2);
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
