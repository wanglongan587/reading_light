#![allow(dead_code)]

use base64::Engine as _;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, VecDeque},
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::Duration,
};

#[derive(Debug, Clone)]
pub struct RecordedRequest {
    pub method: String,
    pub path: String,
    pub query: Option<String>,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl RecordedRequest {
    pub fn body_str(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn body_json(&self) -> serde_json::Result<Value> {
        serde_json::from_slice(&self.body)
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }
}

#[derive(Debug, Clone)]
pub enum FaultAction {
    Status {
        status: u16,
        content_type: String,
        body: Vec<u8>,
    },
    CorruptPayload {
        status: u16,
        content_type: String,
        body: Vec<u8>,
    },
    Latency {
        delay: Duration,
        inner: Option<Box<FaultAction>>,
    },
    Disconnect,
}

impl FaultAction {
    pub fn json_status(status: u16, body: Value) -> Self {
        Self::Status {
            status,
            content_type: "application/json".into(),
            body: body.to_string().into_bytes(),
        }
    }

    pub fn text_status(status: u16, body: impl Into<String>) -> Self {
        Self::Status {
            status,
            content_type: "text/plain; charset=utf-8".into(),
            body: body.into().into_bytes(),
        }
    }
}

#[derive(Debug, Clone)]
struct FaultRule {
    path_prefix: String,
    remaining: Option<usize>,
    action: FaultAction,
}

#[derive(Debug, Clone)]
pub struct GitHubFile {
    pub bytes: Vec<u8>,
    pub sha: String,
}

#[derive(Debug, Clone)]
pub struct StubHttpAsset {
    pub status: u16,
    pub content_type: String,
    /// 额外响应头（`Location` / `Retry-After` 等）。
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// 无 `Content-Length` 的分块流式路由：用于验证客户端在流式读取到上限时**提前中止**。
#[derive(Debug, Clone)]
pub struct StubStreamRoute {
    pub status: u16,
    pub content_type: String,
    /// 计划写出的总字节数。
    pub total_bytes: u64,
    /// 每个分块的字节数。
    pub chunk_size: usize,
}

struct StubState {
    requests: Vec<RecordedRequest>,
    faults: Vec<FaultRule>,
    // GitHub state
    github_private: bool,
    github_can_push: bool,
    expected_github_token: Option<String>,
    github_files: BTreeMap<String, GitHubFile>,
    github_seq: u64,
    // OpenAI / TTS state
    chat_replies: VecDeque<String>,
    default_chat_reply: String,
    responses_replies: VecDeque<String>,
    default_responses_reply: String,
    tts_audio: Vec<u8>,
    // Generic HTTP routes
    http_routes: BTreeMap<String, StubHttpAsset>,
    // Chunked streaming routes + 实际写出的字节数（按 path 统计）
    stream_routes: BTreeMap<String, StubStreamRoute>,
    written: BTreeMap<String, u64>,
}

impl Default for StubState {
    fn default() -> Self {
        Self {
            requests: Vec::new(),
            faults: Vec::new(),
            github_private: true,
            github_can_push: true,
            expected_github_token: None,
            github_files: BTreeMap::new(),
            github_seq: 0,
            chat_replies: VecDeque::new(),
            default_chat_reply: "今晚的夜色很轻，先喝口温水，慢慢把这一页读完。".into(),
            responses_replies: VecDeque::new(),
            default_responses_reply: "今晚的夜色很轻，先喝口温水，慢慢把这一页读完。".into(),
            tts_audio: vec![0xABu8; 512],
            http_routes: BTreeMap::new(),
            stream_routes: BTreeMap::new(),
            written: BTreeMap::new(),
        }
    }
}

pub struct StubServers {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    state: Arc<Mutex<StubState>>,
    handle: Option<JoinHandle<()>>,
}

impl StubServers {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback stub listener");
        let addr = listener.local_addr().expect("stub local_addr");
        let stop = Arc::new(AtomicBool::new(false));
        let state = Arc::new(Mutex::new(StubState::default()));

        let stop_bg = Arc::clone(&stop);
        let state_bg = Arc::clone(&state);
        let handle = std::thread::Builder::new()
            .name("glow-e2e-stub".into())
            .spawn(move || server_loop(listener, stop_bg, state_bg))
            .expect("spawn glow-e2e-stub");

        Self {
            addr,
            stop,
            state,
            handle: Some(handle),
        }
    }

    pub fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    pub fn url(&self, path: &str) -> String {
        if path.starts_with('/') {
            format!("http://{}{}", self.addr, path)
        } else {
            format!("http://{}/{}", self.addr, path)
        }
    }

    pub fn recorded_requests(&self) -> Vec<RecordedRequest> {
        self.state.lock().unwrap().requests.clone()
    }

    pub fn recorded_requests_for(&self, path_prefix: &str) -> Vec<RecordedRequest> {
        self.state
            .lock()
            .unwrap()
            .requests
            .iter()
            .filter(|r| r.path.starts_with(path_prefix))
            .cloned()
            .collect()
    }

    pub fn clear_requests(&self) {
        self.state.lock().unwrap().requests.clear();
    }

    pub fn fail_next(&self, path_prefix: &str, count: usize, action: FaultAction) {
        if count == 0 {
            return;
        }
        self.state.lock().unwrap().faults.push(FaultRule {
            path_prefix: path_prefix.to_owned(),
            remaining: Some(count),
            action,
        });
    }

    pub fn set_sticky_fault(&self, path_prefix: &str, action: FaultAction) {
        self.state.lock().unwrap().faults.push(FaultRule {
            path_prefix: path_prefix.to_owned(),
            remaining: None,
            action,
        });
    }

    pub fn clear_faults(&self) {
        self.state.lock().unwrap().faults.clear();
    }

    pub fn set_repo_visibility(&self, private: bool, can_push: bool) {
        let mut st = self.state.lock().unwrap();
        st.github_private = private;
        st.github_can_push = can_push;
    }

    pub fn set_expected_github_token(&self, token: Option<&str>) {
        self.state.lock().unwrap().expected_github_token = token.map(str::to_owned);
    }

    pub fn github_file(&self, path: &str) -> Option<Vec<u8>> {
        self.state
            .lock()
            .unwrap()
            .github_files
            .get(path)
            .map(|f| f.bytes.clone())
    }

    pub fn github_file_sha(&self, path: &str) -> Option<String> {
        self.state
            .lock()
            .unwrap()
            .github_files
            .get(path)
            .map(|f| f.sha.clone())
    }

    pub fn put_github_file_as_remote_device(&self, path: &str, bytes: Vec<u8>) -> String {
        let mut st = self.state.lock().unwrap();
        st.github_seq += 1;
        let sha = compute_blob_sha(&bytes, st.github_seq);
        st.github_files.insert(
            path.to_owned(),
            GitHubFile {
                bytes,
                sha: sha.clone(),
            },
        );
        sha
    }

    pub fn enqueue_chat_reply(&self, content: impl Into<String>) {
        self.state
            .lock()
            .unwrap()
            .chat_replies
            .push_back(content.into());
    }

    pub fn set_default_chat_reply(&self, content: impl Into<String>) {
        self.state.lock().unwrap().default_chat_reply = content.into();
    }

    pub fn enqueue_responses_reply(&self, text: impl Into<String>) {
        self.state
            .lock()
            .unwrap()
            .responses_replies
            .push_back(text.into());
    }

    pub fn set_default_responses_reply(&self, text: impl Into<String>) {
        self.state.lock().unwrap().default_responses_reply = text.into();
    }

    pub fn set_tts_audio(&self, bytes: Vec<u8>) {
        self.state.lock().unwrap().tts_audio = bytes;
    }

    pub fn register_route(
        &self,
        path: &str,
        content_type: impl Into<String>,
        body: impl Into<Vec<u8>>,
    ) {
        self.register_route_with_status(path, 200, content_type, body);
    }

    pub fn register_route_with_status(
        &self,
        path: &str,
        status: u16,
        content_type: impl Into<String>,
        body: impl Into<Vec<u8>>,
    ) {
        self.register_route_full(path, status, content_type, Vec::new(), body);
    }

    /// 注册带额外响应头的路由（`Location` / `Retry-After` 等）。
    pub fn register_route_full(
        &self,
        path: &str,
        status: u16,
        content_type: impl Into<String>,
        headers: Vec<(String, String)>,
        body: impl Into<Vec<u8>>,
    ) {
        let normalized = if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        };
        self.state.lock().unwrap().http_routes.insert(
            normalized,
            StubHttpAsset {
                status,
                content_type: content_type.into(),
                headers,
                body: body.into(),
            },
        );
    }

    /// 注册一个重定向路由（默认 302）。
    pub fn register_redirect(&self, path: &str, status: u16, location: &str) {
        self.register_route_full(
            path,
            status,
            "text/plain; charset=utf-8",
            vec![("Location".to_owned(), location.to_owned())],
            Vec::new(),
        );
    }

    /// 注册一个无 `Content-Length` 的分块流式路由。
    pub fn register_stream_route(
        &self,
        path: &str,
        content_type: impl Into<String>,
        total_bytes: u64,
        chunk_size: usize,
    ) {
        let normalized = if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        };
        self.state.lock().unwrap().stream_routes.insert(
            normalized,
            StubStreamRoute {
                status: 200,
                content_type: content_type.into(),
                total_bytes,
                chunk_size,
            },
        );
    }

    /// 某个 path 的响应体实际写出的字节数（客户端提前中止时小于计划总量）。
    pub fn bytes_written_for(&self, path: &str) -> u64 {
        self.state
            .lock()
            .unwrap()
            .written
            .get(path)
            .copied()
            .unwrap_or(0)
    }
}

impl Drop for StubServers {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn compute_blob_sha(bytes: &[u8], seq: u64) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.update(seq.to_le_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(40);
    for b in &digest[..20] {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

fn server_loop(listener: TcpListener, stop: Arc<AtomicBool>, state: Arc<Mutex<StubState>>) {
    while !stop.load(Ordering::SeqCst) {
        let Ok((mut stream, _)) = listener.accept() else {
            break;
        };
        if stop.load(Ordering::SeqCst) {
            break;
        }
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
        handle_stream(&mut stream, &state);
    }
}

fn handle_stream(stream: &mut TcpStream, state: &Arc<Mutex<StubState>>) {
    let req = match read_http_request(stream) {
        Ok(Some(r)) => r,
        Ok(None) | Err(_) => return,
    };

    let fault = {
        let mut st = state.lock().unwrap();
        st.requests.push(req.clone());
        take_matching_fault(&mut st.faults, &req.path)
    };

    if let Some(action) = fault {
        let mut current = Some(action);
        while let Some(act) = current.take() {
            match act {
                FaultAction::Disconnect => {
                    let _ = stream.shutdown(std::net::Shutdown::Both);
                    return;
                }
                FaultAction::Latency { delay, inner } => {
                    std::thread::sleep(delay);
                    current = inner.map(|b| *b);
                }
                FaultAction::Status {
                    status,
                    content_type,
                    body,
                }
                | FaultAction::CorruptPayload {
                    status,
                    content_type,
                    body,
                } => {
                    let _ = write_http_response(stream, status, &content_type, &body);
                    return;
                }
            }
        }
    }

    let stream_route = {
        let st = state.lock().unwrap();
        st.stream_routes.get(&req.path).cloned()
    };
    if let Some(route) = stream_route {
        write_chunked_stream(stream, &route, state, &req.path);
        return;
    }

    let (status, content_type, body) = route_request(&req, state);
    let headers = {
        let st = state.lock().unwrap();
        st.http_routes
            .get(&req.path)
            .map(|asset| asset.headers.clone())
            .unwrap_or_default()
    };
    let _ = write_http_response_with_headers(stream, status, &content_type, &headers, &body);
}

fn take_matching_fault(faults: &mut Vec<FaultRule>, path: &str) -> Option<FaultAction> {
    let idx = faults
        .iter()
        .position(|rule| path.starts_with(&rule.path_prefix))?;
    let action = faults[idx].action.clone();
    if let Some(rem) = &mut faults[idx].remaining {
        *rem = rem.saturating_sub(1);
        if *rem == 0 {
            faults.remove(idx);
        }
    }
    Some(action)
}

fn read_http_request(stream: &mut TcpStream) -> io::Result<Option<RecordedRequest>> {
    let mut header_buf = Vec::with_capacity(512);
    loop {
        let mut byte = [0u8; 1];
        match stream.read(&mut byte) {
            Ok(0) => {
                if header_buf.is_empty() {
                    return Ok(None);
                }
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "EOF before end of HTTP headers",
                ));
            }
            Ok(_) => {
                header_buf.push(byte[0]);
                if header_buf.ends_with(b"\r\n\r\n") {
                    break;
                }
                if header_buf.len() > 64 * 1024 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "HTTP headers exceed 64 KiB",
                    ));
                }
            }
            Err(e) => return Err(e),
        }
    }

    let head = String::from_utf8_lossy(&header_buf);
    let mut lines = head.split("\r\n");
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_ascii_uppercase();
    let target = parts.next().unwrap_or("/");
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_owned(), Some(q.to_owned())),
        None => (target.to_owned(), None),
    };

    let mut headers = BTreeMap::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if let Some((name, val)) = line.split_once(':') {
            headers.insert(name.trim().to_ascii_lowercase(), val.trim().to_owned());
        }
    }

    let is_chunked = headers
        .get("transfer-encoding")
        .is_some_and(|v| v.to_ascii_lowercase().contains("chunked"));
    let body = if is_chunked {
        read_chunked_body(stream)?
    } else if let Some(len) = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
    {
        let mut buf = vec![0u8; len];
        if len > 0 {
            stream.read_exact(&mut buf)?;
        }
        buf
    } else {
        Vec::new()
    };

    Ok(Some(RecordedRequest {
        method,
        path,
        query,
        headers,
        body,
    }))
}

fn read_line_crlf(stream: &mut TcpStream) -> io::Result<String> {
    let mut line = Vec::new();
    loop {
        let mut b = [0u8; 1];
        stream.read_exact(&mut b)?;
        line.push(b[0]);
        if line.ends_with(b"\r\n") {
            line.truncate(line.len() - 2);
            return Ok(String::from_utf8_lossy(&line).into_owned());
        }
        if line.len() > 16 * 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "chunked line too long",
            ));
        }
    }
}

fn read_chunked_body(stream: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        let size_line = read_line_crlf(stream)?;
        let hex_part = size_line.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(hex_part, 16)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid chunked size"))?;
        if size == 0 {
            loop {
                let trailer = read_line_crlf(stream)?;
                if trailer.is_empty() {
                    break;
                }
            }
            break;
        }
        let start = out.len();
        out.resize(start + size, 0);
        stream.read_exact(&mut out[start..])?;
        let mut crlf = [0u8; 2];
        stream.read_exact(&mut crlf)?;
    }
    Ok(out)
}

fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        _ => "Status",
    }
}

fn write_http_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &[u8],
) -> io::Result<()> {
    write_http_response_with_headers(stream, status, content_type, &[], body)
}

fn write_http_response_with_headers(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    headers: &[(String, String)],
    body: &[u8],
) -> io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n",
        status,
        reason_phrase(status),
        content_type,
        body.len()
    );
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

/// 分块（`Transfer-Encoding: chunked`、无 `Content-Length`）写出响应体，
/// 并记录**实际写出的字节数**：客户端一旦中止连接，后续写入立即停止。
fn write_chunked_stream(
    stream: &mut TcpStream,
    route: &StubStreamRoute,
    state: &Arc<Mutex<StubState>>,
    path: &str,
) {
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
        route.status,
        reason_phrase(route.status),
        route.content_type
    );
    if stream.write_all(head.as_bytes()).is_err() {
        state.lock().unwrap().written.insert(path.to_owned(), 0);
        return;
    }
    let chunk = vec![b'x'; route.chunk_size.max(1)];
    let mut written: u64 = 0;
    while written < route.total_bytes {
        let size = ((route.total_bytes - written) as usize).min(chunk.len());
        let mut frame = format!("{size:x}\r\n").into_bytes();
        frame.extend_from_slice(&chunk[..size]);
        frame.extend_from_slice(b"\r\n");
        if stream.write_all(&frame).is_err() {
            break;
        }
        written += size as u64;
    }
    if written >= route.total_bytes {
        let _ = stream.write_all(b"0\r\n\r\n");
    }
    let _ = stream.flush();
    state
        .lock()
        .unwrap()
        .written
        .insert(path.to_owned(), written);
}

fn check_github_auth(req: &RecordedRequest, st: &StubState) -> bool {
    let Some(expected) = &st.expected_github_token else {
        return true;
    };
    let expected_header = format!("Bearer {expected}");
    req.header("authorization") == Some(expected_header.as_str())
}

fn route_request(req: &RecordedRequest, state: &Arc<Mutex<StubState>>) -> (u16, String, Vec<u8>) {
    let mut st = state.lock().unwrap();

    // GitHub API: /repos/{owner}/{repo} and /repos/{owner}/{repo}/contents/{path}
    if let Some(rest) = req.path.strip_prefix("/repos/") {
        if !check_github_auth(req, &st) {
            return (
                401,
                "application/json".into(),
                br#"{"message":"Bad credentials"}"#.to_vec(),
            );
        }
        let segments: Vec<&str> = rest.split('/').collect();
        if segments.len() == 2 && req.method == "GET" {
            let body = json!({
                "private": st.github_private,
                "permissions": {
                    "push": st.github_can_push
                }
            });
            return (
                200,
                "application/json".into(),
                body.to_string().into_bytes(),
            );
        }
        if segments.len() >= 5
            && segments[2] == "git"
            && segments[3] == "blobs"
            && req.method == "GET"
        {
            let blob_sha = segments[4];
            let wants_raw = req
                .header("accept")
                .is_some_and(|a| a.contains("application/vnd.github.raw"));
            return match st.github_files.values().find(|f| f.sha == blob_sha) {
                Some(file) if wants_raw => {
                    (200, "application/octet-stream".into(), file.bytes.clone())
                }
                Some(file) => {
                    let encoded = base64::engine::general_purpose::STANDARD.encode(&file.bytes);
                    let body = json!({
                        "sha": file.sha,
                        "size": file.bytes.len(),
                        "encoding": "base64",
                        "content": encoded,
                    });
                    (
                        200,
                        "application/json".into(),
                        body.to_string().into_bytes(),
                    )
                }
                None => (
                    404,
                    "application/json".into(),
                    br#"{"message":"Not Found"}"#.to_vec(),
                ),
            };
        }
        if segments.len() >= 5
            && segments[2] == "git"
            && segments[3] == "trees"
            && req.method == "GET"
        {
            let tree: Vec<serde_json::Value> = st
                .github_files
                .iter()
                .map(|(path, file)| {
                    json!({
                        "path": path,
                        "type": "blob",
                        "sha": file.sha,
                        "size": file.bytes.len(),
                    })
                })
                .collect();
            let body = json!({ "tree": tree, "truncated": false });
            return (
                200,
                "application/json".into(),
                body.to_string().into_bytes(),
            );
        }
        if segments.len() >= 4 && segments[2] == "contents" {
            let file_path = segments[3..].join("/");
            let wants_raw = req
                .header("accept")
                .is_some_and(|a| a.contains("application/vnd.github.raw"));
            if req.method == "GET" {
                return match st.github_files.get(&file_path) {
                    Some(file) => {
                        if wants_raw {
                            (200, "application/octet-stream".into(), file.bytes.clone())
                        } else if file.bytes.len() > 1_000_000 {
                            // Real GitHub REST API semantics for 1..100 MB objects in JSON mode
                            let body = json!({
                                "sha": file.sha,
                                "size": file.bytes.len(),
                                "content": "",
                                "encoding": "none",
                            });
                            (
                                200,
                                "application/json".into(),
                                body.to_string().into_bytes(),
                            )
                        } else {
                            let encoded =
                                base64::engine::general_purpose::STANDARD.encode(&file.bytes);
                            let body = json!({
                                "sha": file.sha,
                                "size": file.bytes.len(),
                                "content": encoded,
                                "encoding": "base64",
                            });
                            (
                                200,
                                "application/json".into(),
                                body.to_string().into_bytes(),
                            )
                        }
                    }
                    None => (
                        404,
                        "application/json".into(),
                        br#"{"message":"Not Found"}"#.to_vec(),
                    ),
                };
            }
            if req.method == "PUT" {
                if !st.github_can_push {
                    return (
                        403,
                        "application/json".into(),
                        br#"{"message":"Forbidden"}"#.to_vec(),
                    );
                }
                let Ok(payload) = req.body_json() else {
                    return (
                        400,
                        "application/json".into(),
                        br#"{"message":"Invalid JSON"}"#.to_vec(),
                    );
                };
                let req_sha = payload["sha"].as_str().filter(|s| !s.is_empty());
                let current_sha = st.github_files.get(&file_path).map(|f| f.sha.as_str());
                if req_sha != current_sha {
                    return (
                        409,
                        "application/json".into(),
                        br#"{"message":"sha mismatch"}"#.to_vec(),
                    );
                }
                let Some(content_b64) = payload["content"].as_str() else {
                    return (
                        400,
                        "application/json".into(),
                        br#"{"message":"Missing content"}"#.to_vec(),
                    );
                };
                let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(content_b64)
                else {
                    return (
                        400,
                        "application/json".into(),
                        br#"{"message":"Invalid base64"}"#.to_vec(),
                    );
                };
                st.github_seq += 1;
                let new_sha = compute_blob_sha(&decoded, st.github_seq);
                st.github_files.insert(
                    file_path,
                    GitHubFile {
                        bytes: decoded,
                        sha: new_sha.clone(),
                    },
                );
                let body = json!({
                    "content": { "sha": new_sha }
                });
                return (
                    201,
                    "application/json".into(),
                    body.to_string().into_bytes(),
                );
            }
        }
    }

    // OpenAI / TTS routes
    if req.method == "GET" && req.path == "/v1/models" {
        let body = json!({
            "data": [
                {"id": "gpt-4.1-mini-2025-04-14"},
                {"id": "qwen2.5:7b"}
            ]
        });
        return (
            200,
            "application/json".into(),
            body.to_string().into_bytes(),
        );
    }

    if req.method == "POST" && req.path == "/v1/chat/completions" {
        let content = st
            .chat_replies
            .pop_front()
            .unwrap_or_else(|| st.default_chat_reply.clone());
        let body = json!({
            "choices": [{
                "message": {
                    "content": content
                }
            }]
        });
        return (
            200,
            "application/json".into(),
            body.to_string().into_bytes(),
        );
    }

    if req.method == "POST" && req.path == "/v1/responses" {
        let text = st
            .responses_replies
            .pop_front()
            .unwrap_or_else(|| st.default_responses_reply.clone());
        let body = json!({
            "status": "completed",
            "output": [{
                "type": "message",
                "role": "assistant",
                "content": [{
                    "type": "output_text",
                    "text": text
                }]
            }]
        });
        return (
            200,
            "application/json".into(),
            body.to_string().into_bytes(),
        );
    }

    if req.method == "POST" && req.path == "/v1/audio/speech" {
        return (200, "audio/mpeg".into(), st.tts_audio.clone());
    }

    // Registered generic routes (OPDS, EPUB, RSS, Atom, HTML)
    if let Some(asset) = st.http_routes.get(&req.path) {
        return (asset.status, asset.content_type.clone(), asset.body.clone());
    }

    (
        404,
        "application/json".into(),
        br#"{"error":"not_found"}"#.to_vec(),
    )
}
