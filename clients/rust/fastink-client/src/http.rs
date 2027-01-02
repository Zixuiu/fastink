//! A tiny HTTP/1.1 GET client for the loopback FastInk service.
//!
//! The service runs on 127.0.0.1, the CLI has to start in a few milliseconds
//! and must not pull a TLS stack in, so plain `std::net::TcpStream` is enough.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use crate::Error;

pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

pub fn get(host: &str, port: u16, path: &str, timeout: Duration) -> Result<Response, Error> {
    let address = format!("{host}:{port}");
    let target = address
        .to_socket_addrs()
        .map_err(|error| Error::Io(format!("resolve {address}: {error}")))?
        .next()
        .ok_or_else(|| Error::Io(format!("resolve {address}: no address")))?;
    let mut stream = TcpStream::connect_timeout(&target, timeout)
        .map_err(|error| Error::Io(format!("connect {address}: {error}")))?;
    stream
        .set_read_timeout(Some(timeout))
        .and_then(|_| stream.set_write_timeout(Some(timeout)))
        .map_err(|error| Error::Io(error.to_string()))?;
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nAccept: application/json\r\nAccept-Encoding: identity\r\nConnection: close\r\nUser-Agent: fastink-client/{}\r\n\r\n",
        env!("CARGO_PKG_VERSION")
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|error| Error::Io(format!("write {address}: {error}")))?;
    let mut raw = Vec::with_capacity(8 * 1024);
    stream
        .read_to_end(&mut raw)
        .map_err(|error| Error::Io(format!("read {address}: {error}")))?;
    parse(&raw)
}

fn parse(raw: &[u8]) -> Result<Response, Error> {
    let split = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| Error::Protocol("malformed HTTP response: no header terminator".into()))?;
    let head = std::str::from_utf8(&raw[..split])
        .map_err(|error| Error::Protocol(format!("malformed HTTP headers: {error}")))?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or_default();
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<u16>().ok())
        .ok_or_else(|| Error::Protocol(format!("malformed status line: {status_line:?}")))?;
    let mut chunked = false;
    let mut length = None;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim().to_ascii_lowercase();
        let value = value.trim();
        if name == "transfer-encoding" && value.to_ascii_lowercase().contains("chunked") {
            chunked = true;
        } else if name == "content-length" {
            length = value.parse::<usize>().ok();
        }
    }
    let body = &raw[split + 4..];
    let body = if chunked {
        dechunk(body)?
    } else if let Some(length) = length {
        body[..body.len().min(length)].to_vec()
    } else {
        body.to_vec()
    };
    Ok(Response { status, body })
}

fn dechunk(mut body: &[u8]) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    loop {
        let Some(end) = body.windows(2).position(|window| window == b"\r\n") else {
            return Err(Error::Protocol("truncated chunked body".into()));
        };
        let size_line = std::str::from_utf8(&body[..end])
            .map_err(|error| Error::Protocol(error.to_string()))?;
        let size = usize::from_str_radix(size_line.split(';').next().unwrap_or("").trim(), 16)
            .map_err(|error| Error::Protocol(format!("bad chunk size {size_line:?}: {error}")))?;
        body = &body[end + 2..];
        if size == 0 {
            break;
        }
        if body.len() < size {
            return Err(Error::Protocol("truncated chunk".into()));
        }
        out.extend_from_slice(&body[..size]);
        body = &body[size..];
        if body.starts_with(b"\r\n") {
            body = &body[2..];
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn reads_content_length_body() {
        let raw = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
        let response = parse(raw).unwrap();
        assert_eq!(response.status, 200);
        assert_eq!(response.body, b"{}");
    }

    #[test]
    fn reads_chunked_body() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\n{}\r\n0\r\n\r\n";
        assert_eq!(parse(raw).unwrap().body, b"{}");
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse(b"nope").is_err());
    }
}
