use chord_engine::{midi::Output, player::Player, server, settings::Settings};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Default)]
struct Fake {
    held: HashSet<u8>,
    count: usize,
}

impl Output for Fake {
    fn send(&mut self, message: &[u8]) {
        if message[0] == 0x90 {
            self.held.insert(message[1]);
            self.count += 1;
        } else {
            self.held.remove(&message[1]);
        }
    }
}

fn start() -> (SocketAddr, Arc<Mutex<Fake>>) {
    let fake = Arc::new(Mutex::new(Fake::default()));
    let player = Arc::new(Mutex::new(Player::new(
        Some(fake.clone()),
        Settings::default(),
    )));
    let http = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let address = http.server_addr().to_ip().unwrap();
    std::thread::spawn(move || server::serve(http, player, "../ui/dist".into()));
    (address, fake)
}

fn call(address: SocketAddr, method: &str, path: &str, kind: &str, body: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(address).unwrap();
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    (response[9..12].parse().unwrap(), response)
}

fn post(address: SocketAddr, path: &str, body: &str) -> (u16, String) {
    call(address, "POST", path, "application/json", body)
}

#[test]
fn settings_and_bad_input() {
    let (address, _) = start();
    let (status, text) = post(address, "/api/settings", r#"{"key":"A","scale":"minor"}"#);
    assert_eq!(status, 200);
    assert!(text.contains(r#""name":"Am""#));
    for body in [
        r#"{"bpm":0}"#,
        r#"{"key":"H"}"#,
        r#"{"nope":1}"#,
        r#"{"seventh":"yes"}"#,
        "[]",
    ] {
        assert_eq!(post(address, "/api/settings", body).0, 400, "{body}");
    }
    assert_eq!(post(address, "/api/chord", r#"{"index":99}"#).0, 400);
    assert_eq!(
        call(address, "POST", "/api/play", "text/plain", "{}").0,
        415
    );
    assert_eq!(
        call(address, "GET", "/../Cargo.toml", "text/plain", "").0,
        404
    );
}

#[test]
fn play_and_stop_leaves_no_notes() {
    let (address, fake) = start();
    assert!(post(address, "/api/play", "{}")
        .1
        .contains(r#""playing":true"#));
    std::thread::sleep(Duration::from_millis(100));
    assert!(post(address, "/api/stop", "{}")
        .1
        .contains(r#""playing":false"#));
    let fake = fake.lock().unwrap();
    assert!(fake.count > 0 && fake.held.is_empty());
}
