use research_engine::idea::Store;
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "idea-web-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
struct Proc(Child);
impl Drop for Proc {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn http(port: u16, request: &str, body: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(8))).unwrap();
    s.write_all(request.as_bytes()).unwrap();
    s.write_all(body.as_bytes()).unwrap();
    let mut reply = String::new();
    s.read_to_string(&mut reply).unwrap();
    reply
}
fn code(r: &str, n: u16) {
    assert!(r.starts_with(&format!("HTTP/1.1 {n}")), "{r}")
}
fn post(port: u16, origin: &str, token: &str, data: &str) -> String {
    http(
        port,
        &format!(
            "POST /api HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: {origin}\r\nX-IDEA-Token: {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            data.len()
        ),
        data,
    )
}
#[test]
fn single_writer_lock_released_on_close() {
    let t = Temp::new();
    let p = t.0.join("state.grafeo");
    let s = Store::open(&p).unwrap();
    assert!(Store::open(&p).is_err());
    s.close().unwrap();
    Store::open(&p).unwrap().close().unwrap();
}
#[test]
fn local_http_validates_origin_host_token_and_operation_then_persists() {
    let t = Temp::new();
    let p = t.0.join("state.grafeo");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let _proc = Proc(
        Command::new(env!("CARGO_BIN_EXE_idea"))
            .arg(&p)
            .arg("web")
            .arg(port.to_string())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    for _ in 0..100 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(20))
    }
    let root = http(
        port,
        &format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
        "",
    );
    code(&root, 200);
    assert!(root.contains("Content-Security-Policy:"));
    let token = root
        .split("name=\"idea-session\" content=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert_eq!(token.len(), 64);
    let origin = format!("http://127.0.0.1:{port}");
    code(
        &http(
            port,
            "GET / HTTP/1.1\r\nHost: malicious.example\r\nConnection: close\r\n\r\n",
            "",
        ),
        403,
    );
    code(&post(port, &origin, "wrong", r#"{"op":"inspect"}"#), 403);
    code(
        &post(
            port,
            "http://malicious.example",
            token,
            r#"{"op":"inspect"}"#,
        ),
        403,
    );
    code(
        &post(
            port,
            &origin,
            token,
            r#"{"op":"wordnet-register","dir":"/private"}"#,
        ),
        400,
    );
    code(&post(port, &origin, token, "{wrong json"), 400);
    let observe =
        json!({"op":"observe","id":"browser-world","world":{"objects":{"object":{"color":"red"}}}})
            .to_string();
    code(&post(port, &origin, token, &observe), 200);
    let response = post(port, &origin, token, r#"{"op":"overview"}"#);
    code(&response, 200);
    let body: Value = serde_json::from_str(response.split("\r\n\r\n").nth(1).unwrap()).unwrap();
    assert_eq!(body["result"]["worlds"][0]["id"], "browser-world");
    let s = Store::open(&p).unwrap();
    assert_eq!(
        s.observation_view("browser-world").unwrap()["objects"]["object"]["color"],
        "red"
    );
    s.close().unwrap();
}
