use crate::page;
use crate::snapshot::{normalize_query_url, percent_decode, percent_encode};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

pub const DEFAULT_PORT: u16 = 8795;

pub fn run(port: u16) {
    let addr = format!("127.0.0.1:{}", port);
    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(_) => return,
    };
    for stream in listener.incoming().flatten() {
        thread::spawn(move || handle(stream, port));
    }
}

fn handle(mut stream: TcpStream, port: u16) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    let mut buf = [0u8; 8192];
    let mut request = Vec::new();
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                request.extend_from_slice(&buf[..n]);
                if request.windows(4).any(|w| w == b"\r\n\r\n") || request.len() >= 8192 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    if request.is_empty() {
        return;
    }
    let text = String::from_utf8_lossy(&request);
    let first_line = text.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    if method != "GET" {
        respond(&mut stream, 405, "text/plain; charset=utf-8", "method not allowed");
        return;
    }
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (target, ""),
    };

    if path == "/api/ping" {
        respond(&mut stream, 200, "application/json", &format!("{{\"ok\":true,\"port\":{}}}", port));
        return;
    }
    if path == "/health" {
        respond(&mut stream, 200, "text/plain; charset=utf-8", "ok");
        return;
    }
    if path == "/api/status" {
        respond(&mut stream, 200, "application/json", &crate::shell::status_json());
        return;
    }

    let (mut url, mut fixture, mut base_port) = (String::new(), String::new(), 8793u16);
    for pair in query.split('&') {
        let (k, v) = match pair.split_once('=') {
            Some((k, v)) => (k, v),
            None => continue,
        };
        let value = percent_decode(v);
        match k {
            "url" => url = value,
            "fixture" => fixture = value,
            "port" => base_port = value.parse().unwrap_or(8793),
            _ => {}
        }
    }

    if path == "/api/snapshot" {
        let json = crate::shell::snapshot_json(&url, &fixture, base_port);
        respond(&mut stream, 200, "application/json", &json);
        return;
    }
    let initial = normalize_query_url(&url);
    let body = crate::shell::shell_page(&initial, port);
    respond(&mut stream, 200, "text/html; charset=utf-8", &body);
}

fn respond(stream: &mut TcpStream, status: u16, ctype: &str, body: &str) {
    let reason = match status {
        200 => "OK",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        status,
        reason,
        ctype,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

pub fn ping(port: u16) -> bool {
    use std::net::SocketAddr;
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    match TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(250)) {
        Ok(mut s) => {
            let _ = s.set_read_timeout(Some(std::time::Duration::from_millis(500)));
            let req = format!(
                "GET /api/ping HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
            );
            if s.write_all(req.as_bytes()).is_err() {
                return false;
            }
            let mut buf = [0u8; 256];
            match s.read(&mut buf) {
                Ok(n) => String::from_utf8_lossy(&buf[..n]).contains("\"ok\":true"),
                Err(_) => false,
            }
        }
        Err(_) => false,
    }
}

pub fn open_target(url: &str, port: u16) -> String {
    format!(
        "http://127.0.0.1:{}/open?url={}",
        port,
        percent_encode(url)
    )
}
