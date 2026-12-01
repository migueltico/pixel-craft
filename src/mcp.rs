use crate::{agent, project::Result, session::Session, storage};
use eframe::egui;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

pub fn data_dir() -> PathBuf {
    std::env::var_os("PIXEL_CRAFT_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::data_local_dir()
                .unwrap_or_else(std::env::temp_dir)
                .join("studio.pixelcraft.editor")
        })
}
#[derive(Serialize, Deserialize)]
struct Endpoint {
    port: u16,
    token: String,
}
pub struct Request {
    pub name: String,
    pub args: Value,
    pub reply: Sender<Result<Value>>,
}
pub struct Bridge {
    pub requests: Receiver<Request>,
    descriptor: PathBuf,
}
impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.descriptor);
    }
}
fn endpoint_file(dir: &Path, slot: u16) -> PathBuf {
    dir.join(format!("editor-{slot}.endpoint"))
}
const MAX_LINE: u64 = 12 * 1024 * 1024;
fn line(reader: &mut impl BufRead) -> Result<Option<String>> {
    let mut s = String::new();
    let n = reader
        .take(MAX_LINE + 1)
        .read_line(&mut s)
        .map_err(|e| e.to_string())?;
    if n as u64 > MAX_LINE {
        return Err("El mensaje supera 12 MiB.".into());
    }
    Ok((n > 0).then_some(s))
}
fn send(writer: &mut impl Write, data: &Value) -> Result<()> {
    serde_json::to_writer(&mut *writer, data).map_err(|e| e.to_string())?;
    writer
        .write_all(b"\n")
        .and_then(|_| writer.flush())
        .map_err(|e| e.to_string())
}
pub fn listen(dir: &Path, slot: u16, ctx: egui::Context) -> Result<Bridge> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| e.to_string())?;
    let mut secret = [0u8; 32];
    getrandom::fill(&mut secret).map_err(|e| e.to_string())?;
    let token: String = secret.iter().map(|b| format!("{b:02x}")).collect();
    let descriptor = endpoint_file(dir, slot);
    let endpoint = Endpoint {
        port: listener.local_addr().map_err(|e| e.to_string())?.port(),
        token: token.clone(),
    };
    storage::write_json(&descriptor, &endpoint)?;
    let (tx, requests) = mpsc::sync_channel::<Request>(16);
    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let token = token.clone();
            let tx = tx.clone();
            let ctx = ctx.clone();
            thread::spawn(move || {
                let work = || -> Result<Value> {
                    stream
                        .set_read_timeout(Some(Duration::from_secs(3)))
                        .map_err(|e| e.to_string())?;
                    let wire = line(&mut BufReader::new(&stream))?.ok_or("Mensaje vacío.")?;
                    let msg: Value = serde_json::from_str(&wire).map_err(|e| e.to_string())?;
                    if msg["token"].as_str() != Some(token.as_str()) {
                        return Err("Credencial de sesión inválida.".into());
                    }
                    let name = msg["name"]
                        .as_str()
                        .ok_or("Falta la herramienta.")?
                        .to_string();
                    let (reply, done) = mpsc::channel();
                    tx.send(Request {
                        name,
                        args: msg["arguments"].clone(),
                        reply,
                    })
                    .map_err(|_| "El editor está cerrado.")?;
                    ctx.request_repaint();
                    done.recv().map_err(|_| "El editor se cerró.")?
                };
                let result = match work() {
                    Ok(v) => json!({"ok":v}),
                    Err(e) => json!({"error":e}),
                };
                let _ = send(&mut stream, &result);
            });
        }
    });
    Ok(Bridge {
        requests,
        descriptor,
    })
}
fn connect(dir: &Path, slot: u16) -> Option<(TcpStream, Endpoint)> {
    let endpoint: Endpoint =
        serde_json::from_slice(&fs::read(endpoint_file(dir, slot)).ok()?).ok()?;
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), endpoint.port);
    let s = TcpStream::connect_timeout(&addr, Duration::from_millis(350)).ok()?;
    Some((s, endpoint))
}
#[cfg(windows)]
fn launch_editor() -> io::Result<()> {
    use std::{os::windows::ffi::OsStrExt, ptr};
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW},
    };
    let path: Vec<u16> = std::env::current_exe()?
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    let startup = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut process = PROCESS_INFORMATION::default();
    // The GUI has its own lifetime. Inheriting the MCP client's pipe handles would keep its transport open after disconnect.
    // The application path is absolute and NUL-terminated. Both structures remain valid for CreateProcessW.
    unsafe {
        if CreateProcessW(
            path.as_ptr(),
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            0,
            0,
            ptr::null(),
            ptr::null(),
            &startup,
            &mut process,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        CloseHandle(process.hThread);
        CloseHandle(process.hProcess);
    }
    Ok(())
}
#[cfg(not(windows))]
fn launch_editor() -> io::Result<()> {
    use std::process::{Command, Stdio};
    Command::new(std::env::current_exe()?)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}
struct Desktop {
    dir: PathBuf,
    slot: u16,
    launched: bool,
}
impl Desktop {
    fn call(&mut self, name: &str, args: Value) -> Result<Value> {
        let mut live = connect(&self.dir, self.slot);
        if live.is_none() {
            if self.slot != 1 {
                return Err(
                    "Abre primero la ventana de Pixel Craft indicada por --session.".into(),
                );
            }
            if !self.launched {
                launch_editor().map_err(|e| e.to_string())?;
                self.launched = true;
            }
            let end = Instant::now() + Duration::from_secs(12);
            while live.is_none() && Instant::now() < end {
                thread::sleep(Duration::from_millis(80));
                live = connect(&self.dir, self.slot);
            }
        }
        let (mut stream, ep) =
            live.ok_or("No se pudo conectar con la ventana nativa de Pixel Craft.")?;
        self.launched = false;
        send(
            &mut stream,
            &json!({"token":ep.token,"name":name,"arguments":args}),
        )?;
        let reply =
            line(&mut BufReader::new(stream))?.ok_or("El editor se cerró sin responder.")?;
        let mut value: Value = serde_json::from_str(&reply).map_err(|e| e.to_string())?;
        if let Some(e) = value["error"].as_str() {
            Err(e.into())
        } else {
            Ok(value["ok"].take())
        }
    }
}
fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
fn dispatch(msg: &Value, call: &mut impl FnMut(&str, Value) -> Result<Value>) -> Option<Value> {
    let id = msg.get("id");
    if msg["jsonrpc"] != "2.0" || !msg["method"].is_string() {
        return Some(error(id.unwrap_or(&Value::Null), -32600, "Invalid Request"));
    }
    let id = id?;
    let result = match msg["method"].as_str()? {
        "initialize" => {
            let requested = msg["params"]["protocolVersion"].as_str().unwrap_or("");
            let version = match requested {
                "2024-11-05" | "2025-03-26" | "2025-06-18" => requested,
                _ => "2025-11-25",
            };
            json!({"protocolVersion":version,"capabilities":{"tools":{}},"serverInfo":{"name":"pixel-craft","version":env!("CARGO_PKG_VERSION")},"instructions":"Call project_info first. Indices are zero-based. Null clip means base pose. Use apply_edits for atomic changes and read_frame to inspect the resulting artwork."})
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools":agent::tools()}),
        "tools/call" => {
            let Some(name) = msg["params"]["name"].as_str() else {
                return Some(error(id, -32602, "Missing tool name"));
            };
            match call(
                name,
                msg["params"]
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({})),
            ) {
                Ok(v) => v,
                Err(e) => json!({"isError":true,"content":[{"type":"text","text":e}]}),
            }
        }
        _ => return Some(error(id, -32601, "Method not found")),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
pub fn serve(headless: bool, slot: u16) -> Result<()> {
    let dir = data_dir();
    let mut isolated = headless.then(|| Session::start(&dir.join("headless")));
    let mut desktop = Desktop {
        dir,
        slot,
        launched: false,
    };
    let mut reader = io::stdin().lock();
    let mut writer = io::stdout().lock();
    while let Some(s) = line(&mut reader)? {
        let response = match serde_json::from_str::<Value>(&s) {
            Err(_) => Some(error(&Value::Null, -32700, "Parse error")),
            Ok(msg) => dispatch(&msg, &mut |name, args| match &mut isolated {
                Some(s) => agent::call(s, name, args),
                None => desktop.call(name, args),
            }),
        };
        if let Some(value) = response {
            send(&mut writer, &value)?;
        }
    }
    Ok(())
}
