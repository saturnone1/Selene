// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 saturnone1 and contributors. Modifications to moonlight-stream/moonlight-qt (GPL-3.0).
//! GameStream generation 7 control channel. The operator supplies the PIN on stdin.
use openssl::{
    asn1::Asn1Time,
    bn::BigNum,
    hash::MessageDigest,
    pkey::{PKey, Private},
    rand::rand_bytes,
    rsa::Rsa,
    sha::sha256,
    sign::{Signer, Verifier},
    ssl::{SslConnector, SslMethod, SslVerifyMode},
    symm::{Cipher, Crypter, Mode},
    x509::{X509, X509NameBuilder},
};
use std::{
    error::Error,
    fs,
    io::{self, Read, Write},
    net::{SocketAddr, TcpStream},
    path::Path,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    },
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
#[derive(Clone)]
struct Identity {
    key: PKey<Private>,
    cert: X509,
    id: String,
}

fn random() -> Result<[u8; 16]> {
    let mut bytes = [0; 16];
    rand_bytes(&mut bytes)?;
    Ok(bytes)
}
fn protect(data: &[u8], encrypt: bool) -> Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len().try_into()?,
        pbData: data.as_ptr().cast_mut(),
    };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        let ok = if encrypt {
            CryptProtectData(
                &input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error().into());
        }
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(bytes)
    }
}
pub fn fresh_pin() -> Result<String> {
    loop {
        let n = u16::from_be_bytes(random()?[..2].try_into()?);
        if n < 60000 {
            return Ok(format!("{:04}", n % 10000));
        }
    }
}
fn publish(path: &Path, data: &[u8]) -> Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().ok_or("missing directory")?)?;
    temp.write_all(data)?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(path)?;
    Ok(())
}
impl Identity {
    fn load(dir: &Path, create: bool) -> Result<Self> {
        let path = dir.join("identity.dpapi");
        if create && !path.try_exists()? {
            fs::create_dir_all(dir)?;
            let key = PKey::from_rsa(Rsa::generate(2048)?)?;
            let mut cert = X509::builder()?;
            cert.set_version(2)?;
            let serial = BigNum::from_slice(&random()?)?.to_asn1_integer()?;
            cert.set_serial_number(&serial)?;
            let mut name = X509NameBuilder::new()?;
            name.append_entry_by_text("CN", "NVIDIA GameStream Client")?;
            let name = name.build();
            cert.set_subject_name(&name)?;
            cert.set_issuer_name(&name)?;
            cert.set_pubkey(&key)?;
            cert.set_not_before(Asn1Time::days_from_now(0)?.as_ref())?;
            cert.set_not_after(Asn1Time::days_from_now(7300)?.as_ref())?;
            cert.sign(&key, MessageDigest::sha256())?;
            let bundle = [key.private_key_to_pem_pkcs8()?, cert.build().to_pem()?].concat();
            publish(&path, &protect(&bundle, true)?)?;
        }
        let pem = protect(&fs::read(path)?, false)?;
        let key = PKey::private_key_from_pem(&pem)?;
        let cert = X509::from_pem(&pem)?;
        if !cert.public_key()?.public_eq(&key) {
            return Err("identity key mismatch".into());
        }
        let id = hex::encode(&sha256(&cert.to_der()?)[..8]);
        Ok(Self { key, cert, id })
    }
}
fn aes(mode: Mode, key: &[u8], input: &[u8]) -> Result<Vec<u8>> {
    let mut ctx = Crypter::new(Cipher::aes_128_ecb(), mode, key, None)?;
    ctx.pad(false);
    let mut out = vec![0; input.len() + 16];
    let n = ctx.update(input, &mut out)?;
    let end = ctx.finalize(&mut out[n..])?;
    out.truncate(n + end);
    Ok(out)
}
fn field(body: &str, tag: &str) -> Result<String> {
    let doc = roxmltree::Document::parse(body)?;
    Ok(doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name(tag))
        .and_then(|n| n.text())
        .ok_or("missing XML field")?
        .to_owned())
}
#[derive(Default)]
pub(crate) struct Abort {
    closed: bool,
    socket: Option<TcpStream>,
}
pub(crate) type Cancellation = std::sync::Arc<std::sync::Mutex<Abort>>;
impl Abort {
    pub(crate) fn watch(cancel: &Cancellation, tcp: &TcpStream) -> io::Result<()> {
        let mut watch = cancel.lock().unwrap();
        if watch.closed {
            return Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "request canceled",
            ));
        }
        watch.socket = Some(tcp.try_clone()?);
        Ok(())
    }
    pub(crate) fn cancel(cancel: &Cancellation) {
        let mut watch = cancel.lock().unwrap();
        watch.closed = true;
        if let Some(socket) = watch.socket.take() {
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
    }
}
pub struct PairJob {
    cancel: Cancellation,
    worker: Option<std::thread::JoinHandle<std::result::Result<(), String>>>,
}
impl PairJob {
    pub fn start(address: SocketAddr, dir: std::path::PathBuf, pin: String) -> Self {
        let cancel = Cancellation::default();
        let watch = cancel.clone();
        let worker = std::thread::spawn(move || {
            approve(address, &dir, &pin, Some(watch)).map_err(|e| e.to_string())
        });
        Self {
            cancel,
            worker: Some(worker),
        }
    }
    pub fn poll(&mut self) -> Option<std::result::Result<(), String>> {
        if !self.worker.as_ref()?.is_finished() {
            return None;
        }
        Some(
            self.worker
                .take()?
                .join()
                .unwrap_or_else(|_| Err("pairing worker stopped".into())),
        )
    }
}
impl Drop for PairJob {
    fn drop(&mut self) {
        Abort::cancel(&self.cancel);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
struct PairStream<'a> {
    tcp: TcpStream,
    cancel: &'a Cancellation,
    deadline: std::time::Instant,
}
impl Read for PairStream<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            if self.cancel.lock().unwrap().closed {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionAborted,
                    "pairing canceled",
                ));
            }
            match self.tcp.read(buf) {
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) && std::time::Instant::now() < self.deadline =>
                {
                    continue;
                }
                result => return result,
            }
        }
    }
}
impl Write for PairStream<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.tcp.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.tcp.flush()
    }
}
struct Host<'a> {
    cancel: Option<Cancellation>,
    address: SocketAddr,
    https: u16,
    identity: &'a Identity,
}
#[derive(Clone)]
pub struct TransferEndpoint {
    address: SocketAddr,
    connector: SslConnector,
    session: String,
}

fn pinned(identity: &Identity, cert: &X509) -> Result<SslConnector> {
    let mut ctx = SslConnector::builder(SslMethod::tls_client())?;
    ctx.set_certificate(&identity.cert)?;
    ctx.set_private_key(&identity.key)?;
    ctx.check_private_key()?;
    let der = cert.to_der()?;
    ctx.set_verify_callback(SslVerifyMode::PEER, move |_, verify| {
        verify.error_depth() == 0
            && verify
                .current_cert()
                .is_some_and(|peer| peer.to_der().is_ok_and(|bytes| bytes == der))
    });
    Ok(ctx.build())
}

#[cfg(test)]
pub(crate) fn test_endpoint(address: SocketAddr, key: &PKey<Private>, cert: &X509, peer: &X509) -> TransferEndpoint {
    let identity = Identity { key: key.clone(), cert: cert.clone(), id: String::new() };
    TransferEndpoint { address, connector: pinned(&identity, peer).unwrap(), session: String::new() }
}
impl TransferEndpoint {
    pub fn post(&self, command: &str, op: &str, fields: &str, data: &[u8]) -> Result<Vec<u8>> {
        let address = self.address;
        let tcp = TcpStream::connect_timeout(&address, Duration::from_secs(5))?;
        tcp.set_read_timeout(Some(Duration::from_secs(10)))?;
        tcp.set_write_timeout(Some(Duration::from_secs(10)))?;
        let mut stream = self.connector.connect(&address.ip().to_string(), tcp)?;
        write!(
            stream,
            "POST /transfer/v1/{command}?session={}&op={op}{fields} HTTP/1.1\r\nHost: {address}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            self.session,
            data.len()
        )?;
        stream.write_all(data)?;
        let (head, bytes) = response(stream)?;
        if head
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            != Some("200")
        {
            return Err(format!(
                "Host rejected {command}: {}",
                String::from_utf8_lossy(&bytes[..bytes.len().min(160)])
            )
            .into());
        }
        Ok(bytes)
    }
}
/// One kept-alive connection to the host's `/clipboard` route, pinned like every other request.
pub struct ClipboardChannel {
    endpoint: TransferEndpoint,
    stream: Option<openssl::ssl::SslStream<TcpStream>>,
}
impl ClipboardChannel {
    pub fn new(endpoint: TransferEndpoint) -> Self {
        Self {
            endpoint,
            stream: None,
        }
    }
    fn send(&mut self, body: &[u8]) -> Result<(String, Vec<u8>)> {
        let address = self.endpoint.address;
        let mut stream = match self.stream.take() {
            Some(stream) => stream,
            None => {
                let limit = Duration::from_secs(2);
                let tcp = TcpStream::connect_timeout(&address, limit)?;
                tcp.set_read_timeout(Some(limit))?;
                tcp.set_write_timeout(Some(limit))?;
                tcp.set_nodelay(true)?;
                self.endpoint.connector.connect(&address.ip().to_string(), tcp)?
            }
        };
        let head = format!(
            "POST /clipboard HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json; charset=utf-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\n\r\n",
            body.len()
        );
        stream.write_all(&[head.as_bytes(), body].concat())?;
        // JSON may escape every byte as six characters.
        let (head, bytes) = bounded_response(&mut stream, crate::clipboard::MAX_TEXT * 6 + 1024)?;
        let lower = head.to_ascii_lowercase();
        if lower.starts_with("http/1.1") && lower.contains("content-length:") && !lower.contains("connection: close") {
            self.stream = Some(stream);
        }
        Ok((head, bytes))
    }
}
impl crate::clipboard::Host for ClipboardChannel {
    fn exchange(&mut self, version: &str, text: Option<&str>) -> crate::clipboard::Reply {
        use crate::clipboard::Reply;
        let mut body = serde_json::json!({"protocol":1,"version":version});
        if let Some(text) = text {
            body["text"] = text.into();
        }
        let body = body.to_string();
        // An idle connection may have been closed by the host. The revision makes a repeat safe.
        let reused = self.stream.is_some();
        let reply = match self.send(body.as_bytes()) {
            Err(_) if reused => self.send(body.as_bytes()),
            reply => reply,
        };
        match reply {
            Ok((head, bytes)) => clipboard_reply(&head, &bytes),
            Err(_) => Reply::Unavailable,
        }
    }
}
fn clipboard_reply(head: &str, bytes: &[u8]) -> crate::clipboard::Reply {
    use crate::clipboard::{Answer, Reply, valid_text};
    let status = head.lines().next().and_then(|l| l.split_whitespace().nth(1));
    let conflict = match status {
        Some("200") => false,
        Some("409") => true,
        Some("404" | "405") => return Reply::Unsupported,
        _ => return Reply::Unavailable,
    };
    let Ok(body) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return Reply::Unavailable;
    };
    let version = body["version"].as_str().filter(|v| (1..=128).contains(&v.len()));
    let text = body["text"].as_str();
    match version {
        Some(version)
            if body["protocol"] == 1
                && (text.is_some() || body["text"].is_null())
                && text.is_none_or(valid_text) =>
        {
            Reply::Answer(Answer {
                version: version.into(),
                text: text.map(str::to_owned),
                conflict,
            })
        }
        _ => Reply::Unavailable,
    }
}
impl Host<'_> {
    fn request(&self, route: &str, query: &str, pin: Option<&X509>) -> Result<String> {
        let mut address = self.address;
        if pin.is_some() {
            address.set_port(self.https)
        }
        let tcp = TcpStream::connect_timeout(&address, Duration::from_secs(5))?;
        if let Some(cancel) = &self.cancel {
            Abort::watch(cancel, &tcp)?;
        }
        tcp.set_write_timeout(Some(Duration::from_secs(5)))?;
        tcp.set_read_timeout(Some(Duration::from_secs(
            if query.contains("getservercert") {
                120
            } else {
                10
            },
        )))?;
        let target = format!(
            "/{route}?uniqueid={}&uuid={}&{query}",
            self.identity.id,
            hex::encode(random()?)
        );
        if let Some(cert) = pin {
            let mut tls = pinned(self.identity, cert)?.connect(&address.ip().to_string(), tcp)?;
            return http(&mut tls, address, &target, true);
        }
        if let Some(cancel) = &self.cancel {
            let timeout = tcp.read_timeout()?.unwrap_or(Duration::from_secs(10));
            tcp.set_read_timeout(Some(Duration::from_millis(250)))?;
            return http(
                PairStream {
                    tcp,
                    cancel,
                    deadline: std::time::Instant::now() + timeout,
                },
                address,
                &target,
                false,
            );
        }
        http(tcp, address, &target, false)
    }
    fn stage(&self, query: &str, cert: Option<&X509>) -> Result<String> {
        let body = self.request(
            "pair",
            &format!("devicename=roth&updateState=1&{query}"),
            cert,
        )?;
        if field(&body, "paired")? != "1" {
            return Err("pairing stage rejected".into());
        }
        Ok(body)
    }
    fn pair(&self, pin: &str) -> Result<X509> {
        let salt = random()?;
        let digest = sha256(&[salt.as_slice(), pin.as_bytes()].concat());
        let key = &digest[..16];
        let first = self.stage(
            &format!(
                "phrase=getservercert&salt={}&clientcert={}",
                hex::encode(salt),
                hex::encode(self.identity.cert.to_pem()?)
            ),
            None,
        )?;
        let cert = X509::from_pem(&hex::decode(field(&first, "plaincert")?)?)?;
        let challenge = random()?;
        let body = self.stage(
            &format!(
                "clientchallenge={}",
                hex::encode(aes(Mode::Encrypt, key, &challenge)?)
            ),
            None,
        )?;
        let response = aes(
            Mode::Decrypt,
            key,
            &hex::decode(field(&body, "challengeresponse")?)?,
        )?;
        if response.len() != 48 {
            return Err("invalid challenge length".into());
        }
        let secret = random()?;
        let proof = sha256(
            &[
                &response[32..],
                self.identity.cert.signature().as_slice(),
                &secret,
            ]
            .concat(),
        );
        let body = self.stage(
            &format!(
                "serverchallengeresp={}",
                hex::encode(aes(Mode::Encrypt, key, &proof)?)
            ),
            None,
        )?;
        let signed = hex::decode(field(&body, "pairingsecret")?)?;
        if signed.len() <= 16 {
            return Err("invalid signed secret".into());
        }
        let (server_secret, sig) = signed.split_at(16);
        let public = cert.public_key()?;
        let mut verify = Verifier::new(MessageDigest::sha256(), &public)?;
        verify.update(server_secret)?;
        let expected = sha256(
            &[
                challenge.as_slice(),
                cert.signature().as_slice(),
                server_secret,
            ]
            .concat(),
        );
        if !verify.verify(sig)? || !openssl::memcmp::eq(&expected, &response[..32]) {
            return Err("host proof rejected".into());
        }
        let mut sign = Signer::new(MessageDigest::sha256(), &self.identity.key)?;
        sign.update(&secret)?;
        self.stage(
            &format!(
                "clientpairingsecret={}",
                hex::encode([secret.as_slice(), &sign.sign_to_vec()?].concat())
            ),
            None,
        )?;
        self.stage("phrase=pairchallenge", Some(&cert))?;
        Ok(cert)
    }
}
fn http(mut stream: impl Read + Write, address: SocketAddr, target: &str, pinned_peer: bool) -> Result<String> {
    write!(
        stream,
        "GET {target} HTTP/1.0\r\nHost: {address}\r\nConnection: close\r\n\r\n"
    )?;
    if target.contains("phrase=getservercert&") {
        eprintln!("Waiting for PIN approval");
    }
    let (head, bytes) = response(stream)?;
    decode_xml(head, bytes, pinned_peer)
}
fn response(stream: impl Read) -> Result<(String, Vec<u8>)> {
    bounded_response(stream, 1024 * 1024)
}
fn bounded_response(stream: impl Read, limit: usize) -> Result<(String, Vec<u8>)> {
    use std::io::BufRead;
    let mut reader = io::BufReader::new(stream);
    let mut head = String::new();
    loop {
        let start = head.len();
        let n = reader
            .by_ref()
            .take((16384 - start) as u64)
            .read_line(&mut head)?;
        if n == 0 || head.len() >= 16384 {
            return Err("invalid HTTP headers".into());
        }
        if &head[start..] == "\r\n" {
            break;
        }
    }
    let length = head
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .map(|(_, v)| v.trim().parse::<usize>())
        .transpose()?;
    let mut bytes = Vec::new();
    match length {
        Some(n) if n <= limit => {
            bytes.resize(n, 0);
            reader.read_exact(&mut bytes)?;
        }
        Some(_) => return Err("response too large".into()),
        None => {
            reader.take(limit as u64 + 1).read_to_end(&mut bytes)?;
            if bytes.len() > limit {
                return Err("response too large".into());
            }
        }
    }
    Ok((head, bytes))
}
fn decode_xml(head: String, bytes: Vec<u8>, pinned_peer: bool) -> Result<String> {
    if pinned_peer && head.lines().next().and_then(|line| line.split_whitespace().nth(1)) == Some("401") {
        return Err(app_error("authentication_failed", "HTTP request rejected"));
    }
    let body = std::str::from_utf8(&bytes)?;
    if head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        != Some("200")
    {
        return Err("HTTP request rejected".into());
    }
    let doc = roxmltree::Document::parse(body)?;
    let root = doc.root_element();
    if pinned_peer && root.has_tag_name("root") && root.attribute("status_code") == Some("401") {
        return Err(app_error("authentication_failed", "GameStream request rejected"));
    }
    if !root.has_tag_name("root") || root.attribute("status_code") != Some("200") {
        return Err("GameStream request rejected".into());
    }
    Ok(body.to_owned())
}
fn locate(
    address: SocketAddr,
    identity: &Identity,
    cancel: Option<Cancellation>,
) -> Result<Host<'_>> {
    let mut host = Host {
        address,
        https: 0,
        cancel,
        identity,
    };
    let info = host.request("serverinfo", "", None)?;
    host.https = field(&info, "HttpsPort")?.parse()?;
    Ok(host)
}
fn trust_path(dir: &Path, address: SocketAddr) -> std::path::PathBuf {
    dir.join(format!("{}.cert", hex::encode(address.to_string())))
}
pub fn has_saved_pairing(dir: &Path, address: SocketAddr) -> bool {
    trust_path(dir, address).is_file()
}
pub fn forget_trust(dir: &Path, address: SocketAddr) -> Result<()> {
    fs::remove_file(trust_path(dir, address))?;
    Ok(())
}
fn approve(address: SocketAddr, dir: &Path, pin: &str, cancel: Option<Cancellation>) -> Result<()> {
    if pin.len() != 4 || !pin.bytes().all(|b| b.is_ascii_digit()) {
        return Err("expected four PIN digits".into());
    }
    let path = trust_path(dir, address);
    if path.try_exists()? {
        return Err("host already has approved trust".into());
    }
    let identity = Identity::load(dir, true)?;
    let host = locate(address, &identity, cancel)?;
    let cert = host.pair(pin)?;
    publish(&path, &cert.to_der()?)
}
/// Covers are cached under the approved certificate and endpoint, separately from user profiles.
pub fn application_cover(
    address: SocketAddr,
    dir: &Path,
    id: u32,
    offline: bool,
) -> Result<std::path::PathBuf> {
    let der = fs::read(trust_path(dir, address))?;
    let folder = dir.join("covers").join(hex::encode(sha256(
        &[address.to_string().as_bytes(), &der].concat(),
    )));
    let path = folder.join(format!("{id}.png"));
    if path.is_file()
        && (offline
            || path
                .metadata()?
                .modified()?
                .elapsed()
                .is_ok_and(|age| age < Duration::from_secs(86400)))
    {
        return Ok(path);
    }
    if offline {
        return Err("Cover unavailable offline".into());
    }
    let identity = Identity::load(dir, false)?;
    let host = locate(address, &identity, None)?;
    let endpoint = SocketAddr::new(address.ip(), host.https);
    let tcp = TcpStream::connect_timeout(&endpoint, Duration::from_secs(3))?;
    tcp.set_read_timeout(Some(Duration::from_secs(4)))?;
    tcp.set_write_timeout(Some(Duration::from_secs(4)))?;
    let mut stream =
        pinned(&identity, &X509::from_der(&der)?)?.connect(&endpoint.ip().to_string(), tcp)?;
    write!(
        stream,
        "GET /appasset?uniqueid={}&uuid={}&appid={id}&AssetType=2&AssetIdx=0 HTTP/1.0\r\nHost: {endpoint}\r\nConnection: close\r\n\r\n",
        identity.id,
        hex::encode(random()?)
    )?;
    let (head, data) = bounded_response(stream, 4194304)?;
    if head
        .lines()
        .next()
        .and_then(|s| s.split_whitespace().nth(1))
        != Some("200")
        || !valid_cover(&data)
    {
        return Err("No supported application cover".into());
    }
    fs::create_dir_all(&folder)?;
    let mut tmp = tempfile::NamedTempFile::new_in(folder)?;
    tmp.write_all(&data)?;
    tmp.persist(&path)?;
    Ok(path)
}
fn valid_cover(bytes: &[u8]) -> bool {
    if bytes.len() < 45
        || bytes.len() > 4194304
        || !bytes.starts_with(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR")
    {
        return false;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (1..=4096).contains(&width)
        && (1..=4096).contains(&height)
        && u64::from(width) * u64::from(height) <= 8388608
        && bytes[bytes.len() - 8..].starts_with(b"IEND")
}

// Classify only failures supported by explicit local or pinned peer evidence.
#[derive(Debug)]
struct AppError {
    code: &'static str,
    message: String,
}
impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl Error for AppError {}
fn app_error(code: &'static str, message: impl ToString) -> Box<dyn Error> {
    Box::new(AppError { code, message: message.to_string() })
}
pub fn application_error_code(error: &(dyn Error + 'static)) -> &'static str {
    error.downcast_ref::<AppError>().map_or("response_unknown", |e| e.code)
}
fn app_identity(dir: &Path, address: SocketAddr) -> Result<(Identity, X509)> {
    let load = || -> Result<_> {
        let identity = Identity::load(dir, false)?;
        let cert = X509::from_der(&fs::read(trust_path(dir, address))?)?;
        Ok((identity, cert))
    };
    load().map_err(|error| app_error("identity_unavailable", error))
}
fn check_cancel(body: &str) -> Result<()> {
    let doc = roxmltree::Document::parse(body)?;
    let mut fields = doc.root_element().children().filter(|n| n.has_tag_name("cancel"));
    let first = fields.next().ok_or("missing XML field")?;
    if fields.next().is_some() || first.children().count() != 1 {
        return Err("Ambiguous quit response".into());
    }
    match first.text() {
        Some("1") => Ok(()),
        Some("0") => Err(app_error("quit_denied", "Host did not confirm quit")),
        _ => Err("Host did not confirm quit".into()),
    }
}
pub fn applications(address: SocketAddr, dir: &Path) -> Result<Vec<(u32, String)>> {
    let (identity, cert) = app_identity(dir, address)?;
    let host = locate(address, &identity, None)?;
    let listing = host.request("applist", "", Some(&cert))?;
    let doc = roxmltree::Document::parse(&listing)?;
    let mut apps = Vec::new();
    for node in doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("App"))
    {
        let value = |key: &str| {
            node.children()
                .find(|n| n.has_tag_name(key))
                .and_then(|n| n.text())
        };
        if let (Some(id), Some(title)) = (
            value("ID").and_then(|id| id.parse().ok()),
            value("AppTitle"),
        ) {
            apps.push((id, title.to_string()));
        }
    }
    Ok(apps)
}
pub(crate) fn play(
    address: SocketAddr,
    dir: &Path,
    app: &str,
    state: &std::sync::Arc<crate::playback::Surface>,
) -> Result<()> {
    let identity = Identity::load(dir, false)?;
    let host = locate(address, &identity, Some(state.cancel.clone()))?;
    let cert = X509::from_der(&fs::read(trust_path(dir, address))?)?;
    let listing = host.request("applist", "", Some(&cert))?;
    let doc = roxmltree::Document::parse(&listing)?;
    let (id, title) = doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("App"))
        .find_map(|n| {
            let get = |k: &str| {
                n.children()
                    .find(|c| c.has_tag_name(k))
                    .and_then(|c| c.text())
            };
            let id = get("ID")?;
            if if app.parse::<u32>().is_ok() {
                id == app
            } else {
                get("AppTitle") == Some(app)
            } {
                Some((id.parse().ok()?, get("AppTitle")?.to_string()))
            } else {
                None
            }
        })
        .ok_or("app not listed by approved host")?;
    let _ = state.app_title.set(title);
    launch(&host, &cert, id, Some(crate::media::Sink::Live(state)))
}
fn launch(
    host: &Host<'_>,
    cert: &X509,
    app: u32,
    sink: Option<crate::media::Sink<'_>>,
) -> Result<()> {
    let key = random()?;
    let key_id = u32::from_be_bytes(random()?[..4].try_into()?);
    let settings = match &sink {
        Some(crate::media::Sink::Live(surface)) => surface.settings.clone(),
        _ => Default::default(),
    };
    let (width, height, fps, host_audio) = (
        settings.width,
        settings.height,
        settings.fps,
        u8::from(settings.host_audio),
    );
    let sops = u8::from(settings.host_display);
    let pads = if settings.controller {
        if settings.force_gamepad {
            1
        } else {
            crate::gamepad::connected_mask()
        }
    } else {
        0
    };
    let surround = (settings.speaker_mask() << 16) | u32::from(settings.channels);
    let query = format!(
        "appid={app}&mode={width}x{height}x{fps}&additionalStates=1&sops={sops}&rikey={}&rikeyid={key_id}&localAudioPlayMode={host_audio}&surroundAudioInfo={surround}&remoteControllersBitmap={pads}&gcmap={pads}&gcpersist=0&corever=1{}",
        hex::encode(key),
        if settings.hdr { "&hdrMode=1" } else { "" }
    );
    let live = matches!(sink, Some(crate::media::Sink::Live(_)));
    let session_info = host.request("serverinfo", "", Some(cert))?;
    if let Some(crate::media::Sink::Live(surface)) = &sink {
        let caps = field(&session_info, "ServerCodecModeSupport")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1);
        let format = settings.select_codec(caps)?;
        surface
            .video_format
            .store(format, std::sync::atomic::Ordering::Release);
    }
    let current = field(&session_info, "currentgame")?.parse::<u32>()?;
    let route = match (live, current) {
        (_, 0) => "launch",
        (true, id) if id == app => "resume",
        _ => return Err("Host has an active application".into()),
    };
    let body = host
        .request(route, &query, Some(cert))
        .map_err(|e| format!("{route}: {e}"))?;
    if let Some(crate::media::Sink::Live(surface)) = &sink {
        surface
            .launched_app
            .store(app, std::sync::atomic::Ordering::Release);
        *surface.endpoint.lock().unwrap() = Some(TransferEndpoint {
            address: SocketAddr::new(host.address.ip(), host.https),
            connector: pinned(host.identity, cert)?,
            session: hex::encode(sha256(&key)),
        });
    }
    let is_probe = !matches!(sink, Some(crate::media::Sink::Live(_)));
    let probe = field(&body, "sessionUrl0").and_then(|url| {
        crate::rtsp::describe(host.address.ip(), &url, &key, sink.map(|s| (s, key_id)))
    });
    if is_probe {
        let cancel = host.request("cancel", "", Some(cert));
        let n = probe?;
        println!("Authenticated launch and RTSP description ({n} SDP bytes)");
        cancel.map_err(|e| format!("application cancel: {e}"))?;
    } else {
        probe?;
    }
    Ok(())
}
pub fn command(
    pair: bool,
    address: SocketAddr,
    dir: &Path,
    app: Option<u32>,
    capture: Option<&Path>,
) -> Result<()> {
    if pair {
        if std::io::IsTerminal::is_terminal(&io::stdin()) {
            return Err("supply the PIN through private stdin".into());
        }
        let mut line = String::new();
        io::stdin().lock().take(8).read_to_string(&mut line)?;
        let pin = line.trim_end_matches(['\r', '\n']);
        approve(address, dir, pin, None)?;
        println!("Paired");
        return Ok(());
    }
    let identity = Identity::load(dir, false)?;
    let host = locate(address, &identity, None)?;
    let cert = X509::from_der(&fs::read(trust_path(dir, address))?)?;
    if let Some(app) = app {
        return launch(&host, &cert, app, capture.map(crate::media::Sink::Files));
    }
    let body = host.request("applist", "", Some(&cert))?;
    let doc = roxmltree::Document::parse(&body)?;
    for app in doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("App"))
    {
        let value = |tag: &str| {
            app.children()
                .find(|n| n.has_tag_name(tag))
                .and_then(|n| n.text())
        };
        println!(
            "{}",
            serde_json::json!({"id":value("ID"),"title":value("AppTitle")})
        );
    }
    Ok(())
}
pub fn host_details(address: SocketAddr, dir: &Path) -> Result<String> {
    let info = crate::discovery::server_info(address).map_err(io::Error::other)?;
    let mut details = format!(
        "Endpoint: {address}\r\nHost: {}\r\nHost ID: {}",
        field(&info, "hostname")?,
        field(&info, "uniqueid")?
    );
    if !trust_path(dir, address).is_file() {
        details.push_str("\r\nPairing: required for this Rust identity");
        return Ok(details);
    }
    let identity = Identity::load(dir, false)?;
    let host = locate(address, &identity, None)?;
    let cert = X509::from_der(&fs::read(trust_path(dir, address))?)?;
    let authenticated = host.request("serverinfo", "", Some(&cert))?;
    details.push_str(&format!(
        "\r\nPairing: authenticated\r\nCurrent application ID: {}",
        field(&authenticated, "currentgame")?
    ));
    Ok(details)
}

pub fn current_application(address: SocketAddr, dir: &Path) -> Result<u32> {
    let (identity, cert) = app_identity(dir, address)?;
    let host = locate(address, &identity, None)?;
    let body = host.request("serverinfo", "", Some(&cert))?;
    Ok(field(&body, "currentgame")?.parse()?)
}
pub fn quit_selected_application(address: SocketAddr, dir: &Path, expected: u32) -> Result<()> {
    finish_application(address, dir, expected, false)
}
pub(crate) fn finish_application(
    address: SocketAddr,
    dir: &Path,
    expected: u32,
    allow_already_ended: bool,
) -> Result<()> {
    if expected == 0 {
        return Err("Select a running application first".into());
    }
    let (identity, cert) = app_identity(dir, address)?;
    let host = locate(address, &identity, None)?;
    let info = host.request("serverinfo", "", Some(&cert))?;
    let current = field(&info, "currentgame")?.parse::<u32>()?;
    if current == 0 && allow_already_ended {
        return Ok(());
    }
    if current != expected {
        return Err(app_error("target_changed", "The selected application is no longer running"));
    }
    check_cancel(&host.request("cancel", "", Some(&cert))?)?;
    // Acknowledgment may precede shutdown. Recheck on the same pinned connection
    // identity and never retry cancel if another application takes its place.
    for attempt in 0..6 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(250));
        }
        let observed = host.request("serverinfo", "", Some(&cert))?;
        if field(&observed, "currentgame")?.parse::<u32>()? != expected {
            return Ok(());
        }
    }
    Err(app_error("quit_unconfirmed", "The host acknowledged quit but still reports the selected application running"))
}

#[cfg(test)]
mod application_art_tests {
    use super::*;
    #[test]
    fn cover_limits_precede_native_decode() {
        let mut header = vec![0; 45];
        header[..16].copy_from_slice(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR");
        header[16..20].copy_from_slice(&400u32.to_be_bytes());
        header[20..24].copy_from_slice(&600u32.to_be_bytes());
        header[37..41].copy_from_slice(b"IEND");
        assert!(valid_cover(&header));
        header[16..20].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(!valid_cover(&header));
        assert!(!valid_cover(&header[..20]));
        let too_big = b"HTTP/1.1 200 OK\r\nContent-Length: 4194305\r\n\r\n";
        assert!(bounded_response(&too_big[..], 4194304).is_err());
    }
}

#[cfg(test)]
mod app_result_tests {
    use super::*;
    #[test]
    fn only_explicit_negative_is_denial() {
        check_cancel("<root><cancel>1</cancel></root>").unwrap();
        for (fields, expected) in [
            ("<cancel>0</cancel>", "quit_denied"),
            ("<cancel>2</cancel>", "response_unknown"),
            ("<cancel>0</cancel><cancel>1</cancel>", "response_unknown"),
            ("<cancel>0<x/></cancel>", "response_unknown"),
            ("", "response_unknown"),
        ] {
            let error = check_cancel(&format!("<root>{fields}</root>")).unwrap_err();
            assert_eq!(application_error_code(&*error), expected);
        }
    }
    #[test]
    fn only_pinned_401_confirms_auth_failure() {
        for (status, xml, pinned, expected) in [
            (401, 200, true, "authentication_failed"),
            (200, 401, true, "authentication_failed"),
            (401, 200, false, "response_unknown"),
            (403, 200, true, "response_unknown"),
            (200, 403, true, "response_unknown"),
            (503, 200, true, "response_unknown"),
        ] {
            let error = decode_xml(format!("HTTP/1.1 {status} X"), format!("<root status_code='{xml}'/>").into_bytes(), pinned).unwrap_err();
            assert_eq!(application_error_code(&*error), expected);
        }
        assert_eq!(application_error_code(&io::Error::from(io::ErrorKind::TimedOut)), "response_unknown");
    }
}
