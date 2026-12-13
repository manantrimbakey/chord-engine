//! HTTP API for the React UI, plus its built files.
use crate::player::Player;
use serde_json::{json, Value};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Request, Response, Server};

pub fn serve(server: Arc<Server>, player: Arc<Mutex<Player>>, dist: PathBuf) {
    for request in server.incoming_requests() {
        handle(request, &player, &dist);
    }
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("static header is valid")
}

fn reply(request: Request, status: u16, body: Value) {
    let response = Response::from_string(body.to_string())
        .with_status_code(status)
        .with_header(header("Content-Type", "application/json"));
    let _ = request.respond(response);
}

fn handle(mut request: Request, player: &Mutex<Player>, dist: &Path) {
    let url = request.url().split('?').next().unwrap_or("/").to_string();
    match request.method() {
        Method::Get if url == "/api/state" => {
            let state = player.lock().unwrap().state();
            reply(request, 200, state)
        }
        Method::Get => file(request, &url, dist),
        Method::Post => {
            // Requiring JSON stops other websites from posting here without a CORS preflight.
            let json_type = request
                .headers()
                .iter()
                .any(|h| h.field.equiv("Content-Type") && h.value.as_str() == "application/json");
            if !json_type {
                return reply(request, 415, json!({ "error": "send application/json" }));
            }
            let mut text = String::new();
            if request.body_length().unwrap_or(0) > 4096
                || request
                    .as_reader()
                    .take(4096)
                    .read_to_string(&mut text)
                    .is_err()
            {
                return reply(request, 400, json!({ "error": "bad request body" }));
            }
            match action(&url, &text, player) {
                Ok(state) => reply(request, 200, state),
                Err((status, error)) => reply(request, status, json!({ "error": error })),
            }
        }
        _ => reply(request, 405, json!({ "error": "method not allowed" })),
    }
}

fn action(url: &str, text: &str, player: &Mutex<Player>) -> Result<Value, (u16, String)> {
    let bad = |error: String| (400, error);
    let body: Value = serde_json::from_str(if text.is_empty() { "{}" } else { text })
        .map_err(|e| bad(e.to_string()))?;
    if !body.is_object() {
        return Err(bad("expected an object".into()));
    }
    let mut player = player.lock().unwrap();
    match url {
        "/api/settings" => player.update(&body).map_err(bad)?,
        "/api/play" => player.start().map_err(bad)?,
        "/api/stop" => player.stop(),
        "/api/chord" => {
            let index = body["index"]
                .as_u64()
                .ok_or_else(|| bad("invalid chord index".into()))?;
            player.trigger(index as usize).map_err(bad)?
        }
        _ => return Err((404, "not found".into())),
    }
    Ok(player.state())
}

fn file(request: Request, url: &str, dist: &Path) {
    let relative = match url.trim_start_matches('/') {
        "" => "index.html",
        other => other,
    };
    // Only plain path segments, so a request cannot leave the dist folder.
    let safe = Path::new(relative)
        .components()
        .all(|c| matches!(c, Component::Normal(_)));
    let path = dist.join(relative);
    let kind = match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    };
    match std::fs::File::open(&path) {
        Ok(found) if safe && path.is_file() => {
            let _ = request
                .respond(Response::from_file(found).with_header(header("Content-Type", kind)));
        }
        _ => reply(request, 404, json!({ "error": "not found" })),
    }
}
