//! TLS 1.3 client connections (rustls, ring provider) for Tulpa's TCP channels: co-simulation
//! (`cosim::connect("tls://host:port")`) and, later, the package registry.
//!
//! * TLS 1.3 only. A server offering TLS 1.2 or older fails the handshake: no downgrade.
//! * Server identity: verified against a private CA bundle (`ca`), or the Mozilla root set.
//! * Mutual TLS: `cert` + `key` (PEM) present a client certificate.
//! * Defaults come from `TULPA_TLS_CA`, `TULPA_TLS_CERT`, `TULPA_TLS_KEY`.

use rustls::pki_types::pem::{Error as PemError, PemObject};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Default, Clone, Debug)]
pub struct TlsOpts {
    pub ca: Option<PathBuf>,
    pub cert: Option<PathBuf>,
    pub key: Option<PathBuf>,
    pub server_name: Option<String>,
}

impl TlsOpts {
    pub fn from_env() -> TlsOpts {
        let p = |k: &str| std::env::var_os(k).map(PathBuf::from);
        TlsOpts {
            ca: p("TULPA_TLS_CA"),
            cert: p("TULPA_TLS_CERT"),
            key: p("TULPA_TLS_KEY"),
            server_name: None,
        }
    }
}

pub type TlsStream = StreamOwned<ClientConnection, TcpStream>;

fn read_certs(p: &PathBuf) -> Result<Vec<CertificateDer<'static>>, String> {
    let data = std::fs::read(p).map_err(|e| format!("tls: cannot read {}: {e}", p.display()))?;
    let certs: Vec<_> = CertificateDer::pem_slice_iter(&data)
        .collect::<Result<_, _>>()
        .map_err(|e| format!("tls: {}: {e}", p.display()))?;
    if certs.is_empty() {
        return Err(format!("tls: {} contains no PEM certificates", p.display()));
    }
    Ok(certs)
}

fn read_key(p: &PathBuf) -> Result<PrivateKeyDer<'static>, String> {
    let data = std::fs::read(p).map_err(|e| format!("tls: cannot read {}: {e}", p.display()))?;
    PrivateKeyDer::from_pem_slice(&data).map_err(|e| match e {
        PemError::NoItemsFound => format!("tls: {} contains no private key", p.display()),
        e => format!("tls: {}: {e:?}", p.display()),
    })
}

pub fn client_config(o: &TlsOpts) -> Result<Arc<ClientConfig>, String> {
    let mut roots = RootCertStore::empty();
    match &o.ca {
        Some(ca) => {
            for c in read_certs(ca)? {
                roots
                    .add(c)
                    .map_err(|e| format!("tls: bad CA certificate in {}: {e}", ca.display()))?;
            }
        }
        None => roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned()),
    }
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let b = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| format!("tls: {e}"))?
        .with_root_certificates(roots);
    let cfg = match (&o.cert, &o.key) {
        (Some(c), Some(k)) => b
            .with_client_auth_cert(read_certs(c)?, read_key(k)?)
            .map_err(|e| format!("tls: client certificate: {e}"))?,
        (None, None) => b.with_no_client_auth(),
        _ => return Err("tls: mutual TLS needs both cert and key".into()),
    };
    Ok(Arc::new(cfg))
}

/// Connects to `host:port` and completes a TLS 1.3 handshake (errors surface here, not on the
/// first read).
pub fn connect(addr: &str, o: &TlsOpts) -> Result<TlsStream, String> {
    let host = o.server_name.clone().unwrap_or_else(|| {
        let h = addr.rsplit_once(':').map(|(h, _)| h).unwrap_or(addr);
        h.trim_start_matches('[').trim_end_matches(']').to_string()
    });
    let name = ServerName::try_from(host.clone())
        .map_err(|_| format!("tls: invalid server name '{host}'"))?;
    let cfg = client_config(o)?;
    let mut conn = ClientConnection::new(cfg, name).map_err(|e| format!("tls: {e}"))?;
    let mut sock =
        TcpStream::connect(addr).map_err(|e| format!("tls: cannot reach {addr}: {e}"))?;
    let _ = sock.set_nodelay(true);
    while conn.is_handshaking() {
        conn.complete_io(&mut sock)
            .map_err(|e| format!("tls: handshake with {addr} failed: {e}"))?;
    }
    Ok(StreamOwned::new(conn, sock))
}

/// Negotiated protocol version and cipher suite, e.g. ("TLSv1_3", "TLS13_AES_256_GCM_SHA384").
pub fn describe(s: &TlsStream) -> (String, String) {
    let v = s
        .conn
        .protocol_version()
        .map(|v| format!("{v:?}"))
        .unwrap_or_default();
    let c = s
        .conn
        .negotiated_cipher_suite()
        .map(|c| format!("{:?}", c.suite()))
        .unwrap_or_default();
    (v, c)
}
