//! Minimal HTTP/1.1 for the registry: a client (plain TCP or TLS 1.3 via `crate::tls`) and a
//! small threaded server (plain, or TLS 1.3 with rustls). One request per connection.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

pub const MAX_BODY: usize = 128 << 20;

pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

fn split_url(url: &str) -> Result<(bool, String, String), String> {
    let (tls, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(format!(
            "unsupported URL '{url}' (http://, https:// or file://)"
        ));
    };
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let hp = if hostport.contains(':') {
        hostport.to_string()
    } else {
        format!("{hostport}:{}", if tls { 443 } else { 80 })
    };
    Ok((tls, hp, path.to_string()))
}

fn read_response(r: &mut impl BufRead) -> Result<Response, String> {
    let mut line = String::new();
    r.read_line(&mut line).map_err(|e| format!("http: {e}"))?;
    let status: u16 = line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("http: bad status line '{}'", line.trim()))?;
    let mut len = None;
    let mut chunked = false;
    loop {
        line.clear();
        r.read_line(&mut line).map_err(|e| format!("http: {e}"))?;
        let l = line.trim_end();
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            match k.trim().to_ascii_lowercase().as_str() {
                "content-length" => len = v.trim().parse::<usize>().ok(),
                "transfer-encoding" => chunked = v.to_ascii_lowercase().contains("chunked"),
                _ => {}
            }
        }
    }
    let mut body = Vec::new();
    if chunked {
        loop {
            line.clear();
            r.read_line(&mut line).map_err(|e| e.to_string())?;
            let n = usize::from_str_radix(line.trim().split(';').next().unwrap_or("0"), 16)
                .map_err(|_| "http: bad chunk")?;
            if n == 0 {
                break;
            }
            if body.len() + n > MAX_BODY {
                return Err("http: response too large".into());
            }
            let mut c = vec![0; n + 2];
            r.read_exact(&mut c).map_err(|e| e.to_string())?;
            body.extend_from_slice(&c[..n]);
        }
    } else if let Some(n) = len {
        if n > MAX_BODY {
            return Err("http: response too large".into());
        }
        body.resize(n, 0);
        r.read_exact(&mut body).map_err(|e| format!("http: {e}"))?;
    } else {
        r.take(MAX_BODY as u64)
            .read_to_end(&mut body)
            .map_err(|e| e.to_string())?;
    }
    Ok(Response { status, body })
}

/// Performs one request. `https://` uses TLS 1.3 (`TULPA_TLS_CA` etc. apply).
pub fn request(
    method: &str,
    url: &str,
    body: &[u8],
    headers: &[(&str, String)],
) -> Result<Response, String> {
    let (tls, hostport, path) = split_url(url)?;
    let host = hostport
        .rsplit_once(':')
        .map(|(h, _)| h)
        .unwrap_or(&hostport)
        .to_string();
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: tulpa/{}\r\nAccept-Encoding: identity\r\nConnection: close\r\nContent-Length: {}\r\n", env!("CARGO_PKG_VERSION"), body.len());
    for (k, v) in headers {
        if k.contains(['\r', '\n']) || v.contains(['\r', '\n']) {
            return Err("http: invalid header".into());
        }
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    req.push_str("\r\n");
    if tls {
        let mut s = crate::tls::connect(&hostport, &crate::tls::TlsOpts::from_env())?;
        s.write_all(req.as_bytes())
            .and_then(|_| s.write_all(body))
            .and_then(|_| s.flush())
            .map_err(|e| format!("http: {e}"))?;
        read_response(&mut BufReader::new(s))
    } else {
        let mut s =
            TcpStream::connect(&hostport).map_err(|e| format!("cannot reach {hostport}: {e}"))?;
        s.set_read_timeout(Some(Duration::from_secs(60))).ok();
        s.write_all(req.as_bytes())
            .and_then(|_| s.write_all(body))
            .map_err(|e| format!("http: {e}"))?;
        read_response(&mut BufReader::new(s))
    }
}

// ---------------------------------------------------------------- server

pub struct Request {
    pub method: String,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn q(&self, k: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(a, _)| a == k)
            .map(|(_, v)| v.as_str())
    }
}

pub fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 3 <= b.len() => {
                if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                    out.push(v);
                    i += 2;
                } else {
                    out.push(b'%');
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn read_request(r: &mut impl BufRead) -> Result<Request, String> {
    let mut line = String::new();
    r.read_line(&mut line).map_err(|e| e.to_string())?;
    let mut it = line.split_whitespace();
    let method = it.next().ok_or("bad request")?.to_string();
    let target = it.next().ok_or("bad request")?.to_string();
    let mut len = 0usize;
    loop {
        line.clear();
        if r.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
            break;
        }
        let l = line.trim_end();
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                len = v.trim().parse().map_err(|_| "bad content-length")?;
            }
        }
    }
    if len > MAX_BODY {
        return Err("body too large".into());
    }
    let mut body = vec![0; len];
    r.read_exact(&mut body).map_err(|e| e.to_string())?;
    let (path, qs) = target.split_once('?').unwrap_or((&target, ""));
    let query = qs
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (url_decode(k), url_decode(v))
        })
        .collect();
    Ok(Request {
        method,
        path: url_decode(path),
        query,
        body,
    })
}

fn write_response<W: Write + ?Sized>(w: &mut W, status: u16, ctype: &str, body: &[u8]) {
    let reason = match status {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        413 => "Payload Too Large",
        422 => "Unprocessable Entity",
        _ => "Error",
    };
    let _ = write!(w, "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n", body.len());
    let _ = w.write_all(body);
    let _ = w.flush();
}

pub type Handler = Arc<dyn Fn(Request) -> (u16, &'static str, Vec<u8>) + Send + Sync>;

/// Serves forever on `listener`. With `tls`, every connection is TLS 1.3.
pub fn serve(listener: TcpListener, tls: Option<Arc<rustls::ServerConfig>>, h: Handler) {
    for s in listener.incoming().flatten() {
        let h = h.clone();
        let tls = tls.clone();
        std::thread::spawn(move || {
            s.set_read_timeout(Some(Duration::from_secs(30))).ok();
            match tls {
                Some(cfg) => {
                    let Ok(conn) = rustls::ServerConnection::new(cfg) else {
                        return;
                    };
                    let mut t = rustls::StreamOwned::new(conn, s);
                    // read side buffered separately from the write side of the same stream
                    let req = read_request(&mut BufReader::new(&mut t));
                    match req {
                        Ok(req) => {
                            let (st, ct, body) = h(req);
                            write_response(&mut t, st, ct, &body);
                        }
                        Err(e) => write_response(&mut t, 400, "text/plain", e.as_bytes()),
                    }
                    t.conn.send_close_notify();
                    let _ = t.flush();
                }
                None => {
                    let Ok(mut w) = s.try_clone() else { return };
                    match read_request(&mut BufReader::new(s)) {
                        Ok(req) => {
                            let (st, ct, body) = h(req);
                            write_response(&mut w, st, ct, &body);
                        }
                        Err(e) => write_response(&mut w, 400, "text/plain", e.as_bytes()),
                    }
                }
            }
        });
    }
}

/// TLS 1.3-only server configuration from PEM files.
pub fn server_tls(cert: &str, key: &str) -> Result<Arc<rustls::ServerConfig>, String> {
    use rustls::pki_types::pem::PemObject;
    use rustls::pki_types::{CertificateDer, PrivateKeyDer};
    let cdata = std::fs::read(cert).map_err(|e| format!("{cert}: {e}"))?;
    let certs: Vec<_> = CertificateDer::pem_slice_iter(&cdata)
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{cert}: {e:?}"))?;
    if certs.is_empty() {
        return Err(format!("{cert}: no PEM certificates"));
    }
    let kdata = std::fs::read(key).map_err(|e| format!("{key}: {e}"))?;
    let k = PrivateKeyDer::from_pem_slice(&kdata).map_err(|e| format!("{key}: {e:?}"))?;
    let cfg = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_protocol_versions(&[&rustls::version::TLS13])
    .map_err(|e| e.to_string())?
    .with_no_client_auth()
    .with_single_cert(certs, k)
    .map_err(|e| e.to_string())?;
    Ok(Arc::new(cfg))
}
