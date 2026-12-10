use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::request::{ApiRequest, HttpMethod};
use crate::response::ApiResponse;

impl HttpMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
        }
    }
}

// INFO: Executes HTTP/1.1 requests over TcpStream for http:// and falls back to curl for https://.
pub fn execute_request(req: &ApiRequest, timeout: Duration) -> Result<ApiResponse, String> {
    let start = Instant::now();
    if let Some(rest) = req.url.strip_prefix("http://") {
        execute_http_tcp(req, rest, timeout, start)
    } else if req.url.starts_with("https://") {
        execute_via_curl(req, timeout, start)
    } else {
        Err(format!("unsupported URL scheme: {}", req.url))
    }
}

fn execute_http_tcp(
    req: &ApiRequest,
    host_and_path: &str,
    timeout: Duration,
    start: Instant,
) -> Result<ApiResponse, String> {
    let (authority, path) = match host_and_path.split_once('/') {
        Some((h, p)) => (h, format!("/{p}")),
        None => (host_and_path, "/".to_string()),
    };
    let addr_str = if authority.contains(':') {
        authority.to_string()
    } else {
        format!("{authority}:80")
    };
    let addr = addr_str
        .to_socket_addrs()
        .map_err(|e| format!("DNS resolution failed for {addr_str}: {e}"))?
        .next()
        .ok_or_else(|| format!("no socket address found for {addr_str}"))?;

    let mut stream = TcpStream::connect_timeout(&addr, timeout)
        .map_err(|e| format!("TCP connect failed: {e}"))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let body_bytes = req.body.as_deref().unwrap_or("");
    let mut raw = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n",
        req.method.as_str(),
        path,
        authority
    );
    for (k, v) in &req.headers {
        raw.push_str(&format!("{k}: {v}\r\n"));
    }
    if !body_bytes.is_empty() && !req.headers.contains_key("Content-Length") {
        raw.push_str(&format!("Content-Length: {}\r\n", body_bytes.len()));
    }
    raw.push_str("\r\n");
    raw.push_str(body_bytes);

    stream
        .write_all(raw.as_bytes())
        .map_err(|e| format!("write failed: {e}"))?;

    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .map_err(|e| format!("read failed: {e}"))?;

    let text = String::from_utf8_lossy(&buf);
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let mut lines = head.lines();
    let status_line = lines.next().unwrap_or("HTTP/1.1 000 Unknown");
    let mut parts = status_line.splitn(3, ' ');
    let _ver = parts.next();
    let status = parts
        .next()
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let status_text = parts.next().unwrap_or("").to_string();

    let mut headers = HashMap::new();
    for h in lines {
        if let Some((k, v)) = h.split_once(':') {
            headers.insert(k.trim().to_string(), v.trim().to_string());
        }
    }

    Ok(ApiResponse {
        status,
        status_text,
        headers,
        body: body.to_string(),
        elapsed_ms: start.elapsed().as_millis() as u64,
    })
}

fn execute_via_curl(
    req: &ApiRequest,
    timeout: Duration,
    start: Instant,
) -> Result<ApiResponse, String> {
    let mut cmd = Command::new("curl");
    cmd.args([
        "-sS",
        "-i",
        "-X",
        req.method.as_str(),
        "--max-time",
        &timeout.as_secs().max(1).to_string(),
    ]);
    for (k, v) in &req.headers {
        cmd.args(["-H", &format!("{k}: {v}")]);
    }
    if let Some(ref body) = req.body {
        cmd.args(["-d", body]);
    }
    cmd.arg(&req.url);

    let out = cmd
        .output()
        .map_err(|e| format!("failed to spawn curl for HTTPS request: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (head, body) = text
        .split_once("\r\n\r\n")
        .or_else(|| text.split_once("\n\n"))
        .unwrap_or((&text, ""));
    let mut lines = head.lines();
    let status_line = lines.next().unwrap_or("HTTP/1.1 200 OK");
    let mut parts = status_line.splitn(3, ' ');
    let _ = parts.next();
    let status = parts
        .next()
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(200);
    let status_text = parts.next().unwrap_or("OK").to_string();

    let mut headers = HashMap::new();
    for h in lines {
        if let Some((k, v)) = h.split_once(':') {
            headers.insert(k.trim().to_string(), v.trim().to_string());
        }
    }

    Ok(ApiResponse {
        status,
        status_text,
        headers,
        body: body.to_string(),
        elapsed_ms: start.elapsed().as_millis() as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn test_execute_http_request_against_local_listener() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind local port");
        let port = listener.local_addr().expect("local addr").port();

        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut req_buf = [0u8; 512];
                let _ = stream.read(&mut req_buf);
                let _ = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"ok\":true}",
                );
            }
        });

        let req = ApiRequest {
            name: "health".to_string(),
            method: HttpMethod::Get,
            url: format!("http://127.0.0.1:{port}/health"),
            headers: HashMap::new(),
            body: None,
        };
        let resp = execute_request(&req, Duration::from_secs(2)).expect("http request");
        assert_eq!(resp.status, 200);
        assert_eq!(resp.body, "{\"ok\":true}");
    }
}
