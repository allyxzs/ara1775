use std::io::{Read, Write};
use std::net::TcpListener;
use crate::nucleo::{demo_json, report_json};
pub const PORT: u16 = 17750;
pub const PAGE: &str = include_str!("pagina.html");
fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let msg = format!("HTTP/1.1 {}\r\ncontent-type: {}; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", status, ctype, body.len(), body);
    let _ = stream.write_all(msg.as_bytes());
}
pub fn handle(req: &str) -> (String, String, String) {
    let mut parts = req.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let line = head.lines().next().unwrap_or("");
    let mut it = line.split_whitespace();
    let method = it.next().unwrap_or(""); let path = it.next().unwrap_or("/");
    match (method, path) {
        ("GET", "/") => ("200 OK".into(), "text/html".into(), PAGE.to_string()),
        ("GET", "/api/health") => ("200 OK".into(), "application/json".into(), format!("{{\"ok\":true,\"agente\":\"ara1775\",\"porta\":17750}}")),
        ("GET", "/api/demo") => ("200 OK".into(), "application/json".into(), report_json(&demo_json())),
        ("POST", "/api/plan") => ("200 OK".into(), "application/json".into(), report_json(body)),
        _ => ("404 Not Found".into(), "application/json".into(), "{\"ok\":false,\"error\":\"not found\"}".into()),
    }
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1775 Sailing Race Planner at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 65536];
            let read = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..read]).to_string();
            let (status, ctype, body) = handle(&req);
            respond(&mut s, &status, &ctype, &body);
        }
    }
    Ok(())
}
