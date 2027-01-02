// Pure-Rust Web API gap probe harness for the Obscura engine bootstrap.
// Serves a local page (probe + echo endpoint), drives the engine binary with
// `fetch --eval`, and classifies each probe check as pass or fail.
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::sync::Arc;

const PROBE_JS: &str = include_str!("../../obscura-kernel/webapi_gap_probe.js");

fn build_page() -> String {
    let js = PROBE_JS.trim().trim_end_matches(';');
    let mut page = String::from(
        "<!doctype html><html><head><title>probe</title></head><body><script>window.__r='';try{(",
    );
    page.push_str(js);
    page.push_str(
        ").then(function(r){window.__r=r;},function(e){window.__r=JSON.stringify({promiseErr:String(e)});});}catch(e){window.__r=JSON.stringify({syncErr:String(e)});}</script></body></html>",
    );
    page
}

fn handle_conn(mut stream: std::net::TcpStream, page: Arc<String>) {
    let mut buf = [0u8; 8192];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut lines = req.lines();
    let first = lines.next().unwrap_or("");
    let path = first.split_whitespace().nth(1).unwrap_or("/");
    let (status, ctype, body) = if path.starts_with("/probe-echo.json") {
        let body_in = req
            .split("\r\n\r\n")
            .nth(1)
            .unwrap_or("")
            .trim_end_matches('\0')
            .to_string();
        let method = first.split_whitespace().next().unwrap_or("GET");
        let escaped = body_in
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "");
        let body = format!(
            "{{\"ok\":true,\"method\":\"{}\",\"body\":\"{}\"}}",
            method, escaped
        );
        ("200 OK", "application/json", body)
    } else {
        ("200 OK", "text/html; charset=utf-8", page.as_ref().clone())
    };
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n{}",
        status,
        ctype,
        body.len(),
        body
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn classify(v: &serde_json::Value) -> (bool, String) {
    match v {
        serde_json::Value::Bool(b) => (*b, if *b { "true".into() } else { "false".into() }),
        serde_json::Value::Number(n) => (true, n.to_string()),
        serde_json::Value::Null => (false, "null".into()),
        serde_json::Value::Array(a) => (!a.is_empty(), format!("{} items", a.len())),
        serde_json::Value::Object(map) => {
            let mut bad = None;
            for (k, v) in map {
                if v == &serde_json::Value::Bool(false) {
                    bad = Some(format!("{} is false", k));
                }
                if k == "state" {
                    if let Some(st) = v.as_str() {
                        if st != "complete" {
                            bad = Some(format!("readyState={}", st));
                        }
                    }
                }
            }
            (bad.is_none(), bad.unwrap_or_else(|| "object".into()))
        }
        serde_json::Value::String(s) => {
            let bad = s.starts_with("THROW:")
                || s == "missing"
                || s.starts_with("missing:")
                || s == "no-webgl"
                || s == "no-webgl2"
                || s == "no-context"
                || s == "no-subtle"
                || s == "timeout"
                || s.starts_with("timeout")
                || s == "PENDING"
                || s == "null"
                || s == "undefined"
                || s.starts_with("ERR");
            (!bad, s.chars().take(140).collect())
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let binary = std::env::var("OBSCURA_BIN").unwrap_or_else(|_| {
        args.get(1)
            .cloned()
            .unwrap_or_else(|| "/root/obscura/target/release-dist/obscura".to_string())
    });
    let wait = args.get(2).cloned().unwrap_or_else(|| "3".to_string());
    let page = Arc::new(build_page());
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local probe server");
    let port = listener.local_addr().unwrap().port();
    let page_for_server = page.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let p = page_for_server.clone();
            std::thread::spawn(move || handle_conn(stream, p));
        }
    });
    let url = format!("http://127.0.0.1:{}/probe.html", port);
    let output = Command::new(&binary)
        .args([
            "--stealth",
            "--allow-private-network",
            "fetch",
            "--quiet",
            "--wait",
            &wait,
            "--eval",
            "window.__r",
            &url,
        ])
        .output()
        .expect("run obscura binary");
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let json_txt = match stdout.find('{') {
        Some(i) => stdout[i..].to_string(),
        None => stdout.clone(),
    };
    let data: serde_json::Value = match serde_json::from_str(&json_txt) {
        Ok(v) => v,
        Err(e) => {
            println!(
                "{{\"error\":\"parse: {}\",\"rc\":{},\"stdout\":{:?},\"stderr\":{:?}}}",
                e,
                output.status.code().unwrap_or(-1),
                stdout.chars().take(1000).collect::<String>(),
                stderr.chars().take(1000).collect::<String>()
            );
            std::process::exit(1);
        }
    };
    let mut cats: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut failures: Vec<serde_json::Value> = Vec::new();
    let mut total_pass = 0usize;
    let mut total = 0usize;
    let mut results = serde_json::Map::new();
    if let serde_json::Value::Object(cat_map) = &data {
        for (cat, checks) in cat_map {
            if cat == "__pending" {
                continue;
            }
            if let serde_json::Value::Object(cm) = checks {
                let mut cat_out = serde_json::Map::new();
                for (k, v) in cm {
                    let (ok, _) = classify(v);
                    total += 1;
                    let e = cats.entry(cat.clone()).or_insert((0, 0));
                    if ok {
                        total_pass += 1;
                        e.0 += 1;
                    } else {
                        e.1 += 1;
                        failures.push(serde_json::json!({"cat": cat, "name": k, "got": v}));
                    }
                    cat_out.insert(k.clone(), serde_json::json!({"ok": ok, "got": v}));
                }
                results.insert(cat.clone(), serde_json::Value::Object(cat_out));
            }
        }
    }
    let mut summary = serde_json::Map::new();
    for (cat, (p, f)) in &cats {
        summary.insert(cat.clone(), serde_json::json!({"pass": p, "fail": f}));
    }
    let report = serde_json::json!({
        "total": total,
        "pass": total_pass,
        "fail": total - total_pass,
        "summary": summary,
        "failures": failures,
        "results": results,
        "rc": output.status.code().unwrap_or(-1),
        "pending": data.get("__pending").cloned().unwrap_or(serde_json::Value::Null)
    });
    if let Some(path) = args.get(3) {
        std::fs::write(path, serde_json::to_string_pretty(&report).unwrap()).ok();
    }
    println!(
        "WEBAPI PROBE: {}/{} pass, {} fail",
        total_pass,
        total,
        total - total_pass
    );
    for (cat, (p, f)) in &cats {
        println!("  {:12} pass {:3}  fail {:3}", cat, p, f);
    }
    for fail in &failures {
        println!(
            "  FAIL {}::{} => {}",
            fail["cat"].as_str().unwrap_or(""),
            fail["name"].as_str().unwrap_or(""),
            fail["got"]
                .to_string()
                .chars()
                .take(160)
                .collect::<String>()
        );
    }
}
