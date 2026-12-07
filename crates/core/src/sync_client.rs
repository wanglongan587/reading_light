use crate::{
    State, SyncSettings, e2ee,
    model::now,
    store::atomic_write,
    sync::{MergeReport, SyncSnapshot, merge_state_with_snapshot},
};
use anyhow::{Context, Result, anyhow, ensure};
use base64::Engine as _;
use serde_json::{Value, json};
use std::{fs, path::Path, time::Duration};

const SNAPSHOT_PATH: &str = "glow-sync/snapshot.json";
const MAX_SYNC_BOOK_BYTES: u64 = 15 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct SyncOutcome {
    pub merged_state: State,
    pub report: MergeReport,
    pub books_uploaded: usize,
    pub books_downloaded: usize,
    pub books_failed: usize,
    pub book_errors: Vec<String>,
    pub encrypted: bool,
    pub summary: String,
}

fn is_valid_epub_bytes(bytes: &[u8]) -> bool {
    bytes.len() >= 22
        && bytes.starts_with(b"PK\x03\x04")
        && zip::ZipArchive::new(std::io::Cursor::new(bytes)).is_ok()
}

fn is_valid_local_epub(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if meta.len() < 22 {
        return false;
    }
    fs::read(path)
        .ok()
        .is_some_and(|bytes| is_valid_epub_bytes(&bytes))
}

fn device_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "GlowDesktop".into())
}

fn http_client() -> Result<reqwest::blocking::Client> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(45))
        .user_agent("GlowReading/2.0")
        .build()
        .map_err(|_| anyhow!("无法初始化同步网络连接"))
}

fn github_base(settings: &SyncSettings) -> String {
    let trimmed = settings.github_api_base.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        "https://api.github.com".into()
    } else {
        trimmed.to_owned()
    }
}

fn validate_github_settings(
    settings: &SyncSettings,
    token: &str,
) -> Result<(String, String, String)> {
    let owner = settings.github_owner.trim();
    let repo = settings.github_repo.trim();
    let branch = if settings.github_branch.trim().is_empty() {
        "main"
    } else {
        settings.github_branch.trim()
    };
    ensure!(!owner.is_empty(), "请填写 GitHub 用户名（Owner）");
    ensure!(!repo.is_empty(), "请填写 GitHub 同步仓库名（Repo）");
    ensure!(
        !owner.contains('/') && !repo.contains('/'),
        "请分别填写用户名与仓库名，不要包含斜杠"
    );
    ensure!(
        !token.trim().is_empty(),
        "请填写 GitHub Personal Access Token"
    );
    Ok((owner.to_owned(), repo.to_owned(), branch.to_owned()))
}

/// Verify GitHub token, repository accessibility, and remind user if repository is public.
pub fn test_github_connection(settings: &SyncSettings, token: &str) -> Result<String> {
    let (owner, repo, branch) = validate_github_settings(settings, token)?;
    let url = format!("{}/repos/{owner}/{repo}", github_base(settings));
    let resp = http_client()?
        .get(&url)
        .bearer_auth(token.trim())
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .map_err(|_| anyhow!("无法连接 GitHub API，请检查网络或自定义镜像地址。"))?;

    let status = resp.status().as_u16();
    if status == 401 {
        return Err(anyhow!("GitHub Token 无效或已过期，请重新生成。"));
    }
    if status == 404 {
        return Err(anyhow!(
            "未找到仓库 {owner}/{repo}，或 Token 缺少该仓库的 Contents 读写权限。"
        ));
    }
    ensure!(
        (200..300).contains(&status),
        "GitHub 仓库检查失败（HTTP {status}）。"
    );

    let body: Value = resp.json().unwrap_or(Value::Null);
    let is_private = body["private"].as_bool().unwrap_or(false);
    let can_push = body["permissions"]["push"].as_bool().unwrap_or(true);
    ensure!(
        can_push,
        "当前 Token 只有只读权限，请为仓库 {owner}/{repo} 勾选 Contents: Read and write。"
    );

    if is_private {
        Ok(format!(
            "GitHub 私有仓库 {owner}/{repo}（分支 {branch}）连接成功，可安全开启多端同步！"
        ))
    } else if settings.e2ee_enabled {
        Ok(format!(
            "仓库 {owner}/{repo} 连接成功（已开启零知识 E2EE 加密，仍建议改为 Private 私有仓库）。"
        ))
    } else {
        Ok(format!(
            "仓库 {owner}/{repo} 可连接，但当前是公开仓库！强烈建议先改为 Private 私有仓库，或开启零知识端到端加密。"
        ))
    }
}

pub fn test_sync_connection(settings: &SyncSettings, token: &str) -> Result<String> {
    match settings.mode.as_str() {
        "github" => test_github_connection(settings, token),
        "folder" => {
            let folder = settings.folder_path.trim();
            ensure!(
                !folder.is_empty(),
                "请先选择同步文件夹（如坚果云、OneDrive 或 iCloud 目录）"
            );
            let path = Path::new(folder);
            fs::create_dir_all(path).context("无法访问或创建该同步目录")?;
            let probe = path.join(".glow-sync-probe");
            fs::write(&probe, b"ok").context("该同步目录没有写入权限")?;
            let _ = fs::remove_file(&probe);
            Ok(format!("本地同步目录验证通过：{folder}"))
        }
        _ => Err(anyhow!(
            "请先选择一种同步方式（GitHub 私有仓库 或 本地同步盘目录）。"
        )),
    }
}

/// Run a full Pull -> (Optional E2EE Decrypt) -> Conflict-Free Merge -> (Optional E2EE Encrypt) -> Push sync.
pub fn run_sync(
    store_root: &Path,
    local_state: &State,
    settings: &SyncSettings,
    github_token: &str,
    sync_passphrase: &str,
) -> Result<SyncOutcome> {
    let pass = sync_passphrase.trim();
    if settings.e2ee_enabled {
        ensure!(
            pass.chars().count() >= 6,
            "已开启零知识端到端加密，请先填写至少 6 位同步密钥（或点击「生成高强度恢复密钥」）。"
        );
    }
    match settings.mode.as_str() {
        "github" => sync_github(store_root, local_state, settings, github_token, pass),
        "folder" => sync_folder(store_root, local_state, settings, pass),
        _ => Err(anyhow!("当前未开启多端同步，请先在设置中选择同步方式。")),
    }
}

fn github_get_file(
    client: &reqwest::blocking::Client,
    base: &str,
    owner: &str,
    repo: &str,
    branch: &str,
    path: &str,
    token: &str,
) -> Result<Option<(Vec<u8>, String)>> {
    let url = format!("{base}/repos/{owner}/{repo}/contents/{path}?ref={branch}");
    let resp = client
        .get(&url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .map_err(|_| anyhow!("连接 GitHub 读取同步快照失败，请检查网络。"))?;

    let status = resp.status().as_u16();
    if status == 404 {
        return Ok(None);
    }
    if status == 401 {
        return Err(anyhow!("GitHub Token 无效或已过期。"));
    }
    ensure!(
        (200..300).contains(&status),
        "从 GitHub 拉取 {path} 失败（HTTP {status}）。"
    );

    let body: Value = resp.json().context("GitHub 返回格式无法解析")?;
    let sha = body["sha"].as_str().unwrap_or("").to_owned();
    let declared_size = body["size"].as_u64();
    let encoding = body["encoding"].as_str().unwrap_or("");
    let encoded = body["content"]
        .as_str()
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>();
    if encoding == "none" || (encoded.is_empty() && declared_size.unwrap_or(1) > 0) {
        return Err(anyhow!(
            "GitHub Contents API 未返回 {path} 的文件内容（encoding={encoding}，size={}），请使用 raw 或 Git Blobs API 拉取。",
            declared_size.unwrap_or(0)
        ));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .context("GitHub 文件内容解码失败")?;
    if let Some(expected) = declared_size {
        ensure!(
            bytes.len() as u64 == expected,
            "GitHub 拉取 {path} 长度不匹配（预期 {expected} 字节，实际 {} 字节）。",
            bytes.len()
        );
    }
    Ok(Some((bytes, sha)))
}

fn github_get_blob_raw(
    client: &reqwest::blocking::Client,
    base: &str,
    owner: &str,
    repo: &str,
    sha: &str,
    token: &str,
) -> Result<Vec<u8>> {
    let url = format!("{base}/repos/{owner}/{repo}/git/blobs/{sha}");
    let resp = client
        .get(&url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github.raw")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .map_err(|_| anyhow!("连接 GitHub Blobs API 读取大文件失败，请检查网络。"))?;
    let status = resp.status().as_u16();
    if status == 401 {
        return Err(anyhow!("GitHub Token 无效或已过期。"));
    }
    ensure!(
        (200..300).contains(&status),
        "从 GitHub Blobs API 拉取 {sha} 失败（HTTP {status}）。"
    );
    let expected_len = resp.content_length();
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let raw = resp
        .bytes()
        .map_err(|_| anyhow!("读取 GitHub Blob 数据流中断"))?
        .to_vec();
    if let Some(expected) = expected_len {
        ensure!(
            raw.len() as u64 == expected,
            "GitHub Blob 数据不完整（预期 {expected} 字节，实际 {} 字节）。",
            raw.len()
        );
    }
    if content_type.contains("application/json")
        && let Ok(body) = serde_json::from_slice::<Value>(&raw)
        && body["encoding"].as_str() == Some("base64")
        && let Some(content) = body["content"].as_str()
    {
        let cleaned: String = content.chars().filter(|c| !c.is_whitespace()).collect();
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(cleaned)
            .context("GitHub Blob Base64 解码失败")?;
        ensure!(!decoded.is_empty(), "GitHub Blob 返回空内容");
        return Ok(decoded);
    }
    ensure!(!raw.is_empty(), "GitHub Blob 返回空内容");
    Ok(raw)
}

fn github_lookup_blob_sha(
    client: &reqwest::blocking::Client,
    base: &str,
    owner: &str,
    repo: &str,
    branch: &str,
    path: &str,
    token: &str,
) -> Result<Option<String>> {
    // Try /contents/ metadata first (works for 1..100MB when GitHub returns encoding:"none" + sha)
    let meta_url = format!("{base}/repos/{owner}/{repo}/contents/{path}?ref={branch}");
    if let Ok(resp) = client
        .get(&meta_url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
    {
        let status = resp.status().as_u16();
        if status == 404 {
            return Ok(None);
        }
        if (200..300).contains(&status)
            && let Ok(body) = resp.json::<Value>()
            && let Some(sha) = body["sha"].as_str().filter(|s| !s.is_empty())
        {
            return Ok(Some(sha.to_owned()));
        }
    }
    // Fallback to Git Trees API when /contents/ returns 403 too_large
    let tree_url = format!("{base}/repos/{owner}/{repo}/git/trees/{branch}?recursive=1");
    let resp = client
        .get(&tree_url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .map_err(|_| anyhow!("查询 GitHub 仓库目录树失败，请检查网络。"))?;
    let status = resp.status().as_u16();
    if status == 404 {
        return Ok(None);
    }
    ensure!(
        (200..300).contains(&status),
        "查询 GitHub 仓库目录树失败（HTTP {status}）。"
    );
    let body: Value = resp.json().context("GitHub 目录树响应无法解析")?;
    let sha = body["tree"].as_array().and_then(|items| {
        items.iter().find_map(|entry| {
            (entry["path"].as_str() == Some(path))
                .then(|| entry["sha"].as_str())
                .flatten()
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        })
    });
    Ok(sha)
}

fn github_get_file_raw(
    client: &reqwest::blocking::Client,
    base: &str,
    owner: &str,
    repo: &str,
    branch: &str,
    path: &str,
    token: &str,
) -> Result<Option<Vec<u8>>> {
    let url = format!("{base}/repos/{owner}/{repo}/contents/{path}?ref={branch}");
    let resp = client
        .get(&url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github.raw")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .map_err(|_| anyhow!("连接 GitHub 下载 {path} 失败，请检查网络。"))?;

    let status = resp.status().as_u16();
    if status == 404 {
        return Ok(None);
    }
    if status == 401 {
        return Err(anyhow!("GitHub Token 无效或已过期。"));
    }
    if status == 403 {
        // GitHub or mirror rejected /contents/ for >1MB: fall back to Git Blobs API
        if let Some(sha) = github_lookup_blob_sha(client, base, owner, repo, branch, path, token)? {
            let bytes = github_get_blob_raw(client, base, owner, repo, &sha, token)?;
            return Ok(Some(bytes));
        }
        return Err(anyhow!("从 GitHub 拉取 {path} 失败（HTTP 403）。"));
    }
    ensure!(
        (200..300).contains(&status),
        "从 GitHub 拉取 {path} 失败（HTTP {status}）。"
    );

    let expected_len = resp.content_length();
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    let raw = resp
        .bytes()
        .map_err(|_| anyhow!("下载 {path} 时连接中断"))?
        .to_vec();
    if let Some(expected) = expected_len {
        ensure!(
            raw.len() as u64 == expected,
            "下载 {path} 不完整（预期 {expected} 字节，实际 {} 字节）。",
            raw.len()
        );
    }
    // If an intermediate proxy ignored Accept: raw and returned Contents JSON, handle it safely
    if content_type.contains("application/json")
        && let Ok(body) = serde_json::from_slice::<Value>(&raw)
        && body.get("encoding").is_some()
        && body.get("sha").is_some()
    {
        if body["encoding"].as_str() == Some("none") {
            let sha = body["sha"].as_str().unwrap_or("");
            ensure!(!sha.is_empty(), "GitHub 返回了空的 {path} 内容且缺少 sha。");
            let bytes = github_get_blob_raw(client, base, owner, repo, sha, token)?;
            return Ok(Some(bytes));
        }
        if body["encoding"].as_str() == Some("base64")
            && let Some(content) = body["content"].as_str()
        {
            let cleaned: String = content.chars().filter(|c| !c.is_whitespace()).collect();
            let decoded = base64::engine::general_purpose::STANDARD
                .decode(cleaned)
                .context("GitHub 文件内容解码失败")?;
            ensure!(!decoded.is_empty(), "GitHub 返回了空的 {path} 文件。");
            return Ok(Some(decoded));
        }
    }
    ensure!(!raw.is_empty(), "GitHub 返回了 0 字节文件：{path}。");
    Ok(Some(raw))
}

fn github_remote_file_exists(
    client: &reqwest::blocking::Client,
    base: &str,
    owner: &str,
    repo: &str,
    branch: &str,
    path: &str,
    token: &str,
) -> Result<bool> {
    let url = format!("{base}/repos/{owner}/{repo}/contents/{path}?ref={branch}");
    let resp = client
        .get(&url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .map_err(|_| anyhow!("检查 GitHub 远端文件 {path} 失败，请检查网络。"))?;
    let status = resp.status().as_u16();
    if status == 404 {
        return Ok(false);
    }
    if status == 401 {
        return Err(anyhow!("GitHub Token 无效或已过期。"));
    }
    if (200..300).contains(&status) {
        return Ok(true);
    }
    if status == 403 {
        let body = resp.text().unwrap_or_default();
        if body.contains("too_large") {
            return Ok(true);
        }
        return Err(anyhow!("检查 GitHub 远端文件 {path} 失败（HTTP 403）。"));
    }
    Err(anyhow!(
        "检查 GitHub 远端文件 {path} 失败（HTTP {status}）。"
    ))
}

fn github_get_snapshot(
    client: &reqwest::blocking::Client,
    base: &str,
    owner: &str,
    repo: &str,
    branch: &str,
    path: &str,
    token: &str,
) -> Result<Option<(Vec<u8>, String)>> {
    match github_get_file(client, base, owner, repo, branch, path, token) {
        Ok(val) => Ok(val),
        Err(first_err) => {
            if let Ok(Some(sha)) =
                github_lookup_blob_sha(client, base, owner, repo, branch, path, token)
                && let Ok(Some(bytes)) =
                    github_get_file_raw(client, base, owner, repo, branch, path, token)
            {
                return Ok(Some((bytes, sha)));
            }
            Err(first_err)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn github_put_file(
    client: &reqwest::blocking::Client,
    base: &str,
    owner: &str,
    repo: &str,
    branch: &str,
    path: &str,
    bytes: &[u8],
    sha: Option<&str>,
    message: &str,
    token: &str,
) -> Result<()> {
    let url = format!("{base}/repos/{owner}/{repo}/contents/{path}");
    let content = base64::engine::general_purpose::STANDARD.encode(bytes);
    let mut payload = json!({
        "message": message,
        "content": content,
        "branch": branch,
    });
    if let Some(sha) = sha.filter(|s| !s.is_empty()) {
        payload["sha"] = json!(sha);
    }
    let resp = client
        .put(&url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .json(&payload)
        .send()
        .map_err(|_| anyhow!("推送同步快照到 GitHub 失败，请检查网络。"))?;

    let status = resp.status().as_u16();
    if status == 409 {
        return Err(anyhow!(
            "云端同步快照刚刚被另一台设备更新，请再点一次同步即可自动合并。"
        ));
    }
    if status == 401 || status == 403 {
        return Err(anyhow!(
            "GitHub 拒绝写入，请确认 Token 具备该仓库的 Contents 写入权限。"
        ));
    }
    ensure!(
        (200..300).contains(&status),
        "写入 GitHub 失败（HTTP {status}）。"
    );
    Ok(())
}

fn sync_github(
    store_root: &Path,
    local_state: &State,
    settings: &SyncSettings,
    token: &str,
    passphrase: &str,
) -> Result<SyncOutcome> {
    let (owner, repo, branch) = validate_github_settings(settings, token)?;
    let token = token.trim();
    let base = github_base(settings);
    let client = http_client()?;
    let pass_opt = (!passphrase.is_empty()).then_some(passphrase);

    let remote_file =
        github_get_snapshot(&client, &base, &owner, &repo, &branch, SNAPSHOT_PATH, token)?;

    let (mut merged_state, mut report, remote_sha, remote_was_encrypted) = match remote_file {
        Some((bytes, sha)) => {
            let (remote_snap, was_enc) = e2ee::decrypt_or_parse_snapshot(&bytes, pass_opt)?;
            let (merged, report) = merge_state_with_snapshot(local_state, &remote_snap);
            (merged, report, Some(sha), was_enc)
        }
        None => (
            local_state.clone(),
            MergeReport {
                changed_remote: true,
                ..Default::default()
            },
            None,
            false,
        ),
    };

    // Never silently downgrade an already-encrypted remote repository to plaintext
    let should_encrypt = settings.e2ee_enabled || remote_was_encrypted;
    if should_encrypt {
        ensure!(
            pass_opt.is_some(),
            "远端同步仓库已启用端到端加密，请填写同步密钥后再同步。"
        );
        merged_state.sync.e2ee_enabled = true;
        if !remote_was_encrypted && remote_sha.is_some() {
            // Upgrade legacy plaintext remote snapshot to AES-256-GCM immediately
            report.changed_remote = true;
        }
    }

    let mut books_uploaded = 0usize;
    let mut books_downloaded = 0usize;
    let mut books_failed = 0usize;
    let mut book_errors: Vec<String> = Vec::new();

    if settings.sync_books {
        for book in &merged_state.books {
            let local_epub = store_root.join("books").join(&book.id).join("book.epub");
            let remote_enc_path = format!("glow-sync/books/{}.epub.glowenc", book.id);
            let remote_plain_path = format!("glow-sync/books/{}.epub", book.id);
            let upload_path = if should_encrypt {
                &remote_enc_path
            } else {
                &remote_plain_path
            };
            if is_valid_local_epub(&local_epub) {
                if let Ok(meta) = fs::metadata(&local_epub)
                    && meta.len() <= MAX_SYNC_BOOK_BYTES
                {
                    let exists = github_remote_file_exists(
                        &client,
                        &base,
                        &owner,
                        &repo,
                        &branch,
                        upload_path,
                        token,
                    )?;
                    if !exists {
                        let raw = fs::read(&local_epub)?;
                        let (payload, commit_msg) = if should_encrypt {
                            let enc = e2ee::encrypt_bytes(
                                &raw,
                                passphrase,
                                &e2ee::sync_book_aad(&book.id),
                            )?;
                            (enc, "sync(e2ee): upload encrypted book".to_owned())
                        } else {
                            (raw, format!("sync(book): {}", book.title))
                        };
                        github_put_file(
                            &client,
                            &base,
                            &owner,
                            &repo,
                            &branch,
                            upload_path,
                            &payload,
                            None,
                            &commit_msg,
                            token,
                        )?;
                        books_uploaded += 1;
                    }
                }
            } else {
                let download_res: Result<Option<Vec<u8>>> = (|| {
                    if should_encrypt
                        && let Some(enc_bytes) = github_get_file_raw(
                            &client,
                            &base,
                            &owner,
                            &repo,
                            &branch,
                            &remote_enc_path,
                            token,
                        )?
                    {
                        let plain = e2ee::decrypt_bytes(
                            &enc_bytes,
                            passphrase,
                            &e2ee::sync_book_aad(&book.id),
                        )?;
                        ensure!(
                            is_valid_epub_bytes(&plain),
                            "解密后的电子书「{}」不是有效的 ZIP/EPUB（{} 字节），已拒绝落盘。",
                            book.title,
                            plain.len()
                        );
                        return Ok(Some(plain));
                    }
                    if let Some(bytes) = github_get_file_raw(
                        &client,
                        &base,
                        &owner,
                        &repo,
                        &branch,
                        &remote_plain_path,
                        token,
                    )? {
                        ensure!(
                            is_valid_epub_bytes(&bytes),
                            "下载的电子书「{}」不是有效的 ZIP/EPUB（{} 字节），已拒绝落盘。",
                            book.title,
                            bytes.len()
                        );
                        return Ok(Some(bytes));
                    }
                    Ok(None)
                })();
                match download_res {
                    Ok(Some(valid_bytes)) => {
                        atomic_write(&local_epub, &valid_bytes)?;
                        books_downloaded += 1;
                    }
                    Ok(None) => {}
                    Err(err) => {
                        books_failed += 1;
                        book_errors.push(format!("《{}》：{err}", book.title));
                    }
                }
            }
        }
    }

    if remote_sha.is_none() || report.changed_remote {
        let next_snapshot = SyncSnapshot::from_state(&merged_state, device_name());
        let bytes = if should_encrypt {
            e2ee::encrypt_snapshot(&next_snapshot, passphrase)?
        } else {
            serde_json::to_vec_pretty(&next_snapshot)?
        };
        let commit_msg = if should_encrypt {
            format!(
                "sync(e2ee): Glow Reading {}",
                now().chars().take(19).collect::<String>()
            )
        } else {
            format!(
                "sync: Glow Reading {} ({})",
                now().chars().take(19).collect::<String>(),
                device_name()
            )
        };
        github_put_file(
            &client,
            &base,
            &owner,
            &repo,
            &branch,
            SNAPSHOT_PATH,
            &bytes,
            remote_sha.as_deref(),
            &commit_msg,
            token,
        )?;
    }

    let mut summary = report.summary();
    if books_uploaded > 0 || books_downloaded > 0 || books_failed > 0 {
        if books_failed > 0 {
            summary.push_str(&format!(
                "（电子书上传 {books_uploaded} 本 / 下载 {books_downloaded} 本 / {books_failed} 本下载失败）"
            ));
        } else {
            summary.push_str(&format!(
                "（电子书上传 {books_uploaded} 本 / 下载 {books_downloaded} 本）"
            ));
        }
    }
    if should_encrypt {
        summary.push_str(" [E2EE AES-256-GCM]");
    }
    merged_state.sync.last_sync_at = Some(now());
    merged_state.sync.last_sync_summary = Some(summary.clone());

    Ok(SyncOutcome {
        merged_state,
        report,
        books_uploaded,
        books_downloaded,
        books_failed,
        book_errors,
        encrypted: should_encrypt,
        summary,
    })
}

fn sync_folder(
    store_root: &Path,
    local_state: &State,
    settings: &SyncSettings,
    passphrase: &str,
) -> Result<SyncOutcome> {
    let folder = settings.folder_path.trim();
    ensure!(!folder.is_empty(), "请先选择一个本地同步目录");
    let sync_root = Path::new(folder).join("glow-sync");
    fs::create_dir_all(&sync_root).context("无法创建同步目录")?;
    let snap_path = sync_root.join("snapshot.json");
    let pass_opt = (!passphrase.is_empty()).then_some(passphrase);

    let (mut merged_state, mut report, had_remote, remote_was_encrypted) = if snap_path.exists() {
        let bytes = fs::read(&snap_path).context("读取同步目录中的快照失败")?;
        let (remote_snap, was_enc) = e2ee::decrypt_or_parse_snapshot(&bytes, pass_opt)?;
        let (merged, report) = merge_state_with_snapshot(local_state, &remote_snap);
        (merged, report, true, was_enc)
    } else {
        (
            local_state.clone(),
            MergeReport {
                changed_remote: true,
                ..Default::default()
            },
            false,
            false,
        )
    };

    let should_encrypt = settings.e2ee_enabled || remote_was_encrypted;
    if should_encrypt {
        ensure!(
            pass_opt.is_some(),
            "同步目录中的快照已启用端到端加密，请先填写同步密钥后再同步。"
        );
        merged_state.sync.e2ee_enabled = true;
        if !remote_was_encrypted && had_remote {
            report.changed_remote = true;
        }
    }

    let mut books_uploaded = 0usize;
    let mut books_downloaded = 0usize;
    let mut books_failed = 0usize;
    let mut book_errors: Vec<String> = Vec::new();
    if settings.sync_books {
        let books_dir = sync_root.join("books");
        fs::create_dir_all(&books_dir)?;
        for book in &merged_state.books {
            let local_epub = store_root.join("books").join(&book.id).join("book.epub");
            let remote_enc = books_dir.join(format!("{}.epub.glowenc", book.id));
            let remote_plain = books_dir.join(format!("{}.epub", book.id));
            let upload_target = if should_encrypt {
                &remote_enc
            } else {
                &remote_plain
            };
            if is_valid_local_epub(&local_epub) && !upload_target.exists() {
                if let Ok(meta) = fs::metadata(&local_epub)
                    && meta.len() <= MAX_SYNC_BOOK_BYTES
                {
                    let raw = fs::read(&local_epub)?;
                    let payload = if should_encrypt {
                        e2ee::encrypt_bytes(&raw, passphrase, &e2ee::sync_book_aad(&book.id))?
                    } else {
                        raw
                    };
                    atomic_write(upload_target, &payload)?;
                    books_uploaded += 1;
                }
            } else if !is_valid_local_epub(&local_epub) {
                let pull_res: Result<Option<Vec<u8>>> = (|| {
                    if should_encrypt && remote_enc.exists() {
                        let enc = fs::read(&remote_enc)?;
                        let plain =
                            e2ee::decrypt_bytes(&enc, passphrase, &e2ee::sync_book_aad(&book.id))?;
                        ensure!(
                            is_valid_epub_bytes(&plain),
                            "解密后的电子书「{}」损坏，已拒绝落盘。",
                            book.title
                        );
                        return Ok(Some(plain));
                    }
                    if remote_plain.exists() {
                        let bytes = fs::read(&remote_plain)?;
                        ensure!(
                            is_valid_epub_bytes(&bytes),
                            "同步目录中的电子书「{}」损坏，已拒绝落盘。",
                            book.title
                        );
                        return Ok(Some(bytes));
                    }
                    Ok(None)
                })();
                match pull_res {
                    Ok(Some(valid_bytes)) => {
                        atomic_write(&local_epub, &valid_bytes)?;
                        books_downloaded += 1;
                    }
                    Ok(None) => {}
                    Err(err) => {
                        books_failed += 1;
                        book_errors.push(format!("《{}》：{err}", book.title));
                    }
                }
            }
        }
    }

    if !had_remote || report.changed_remote {
        let next_snapshot = SyncSnapshot::from_state(&merged_state, device_name());
        let bytes = if should_encrypt {
            e2ee::encrypt_snapshot(&next_snapshot, passphrase)?
        } else {
            serde_json::to_vec_pretty(&next_snapshot)?
        };
        atomic_write(&snap_path, &bytes)?;
    }

    let mut summary = report.summary();
    if books_uploaded > 0 || books_downloaded > 0 || books_failed > 0 {
        if books_failed > 0 {
            summary.push_str(&format!(
                "（电子书同步上传 {books_uploaded} 本 / 拉取 {books_downloaded} 本 / {books_failed} 本下载失败）"
            ));
        } else {
            summary.push_str(&format!(
                "（电子书同步上传 {books_uploaded} 本 / 拉取 {books_downloaded} 本）"
            ));
        }
    }
    if should_encrypt {
        summary.push_str(" [E2EE AES-256-GCM]");
    }
    merged_state.sync.last_sync_at = Some(now());
    merged_state.sync.last_sync_summary = Some(summary.clone());

    Ok(SyncOutcome {
        merged_state,
        report,
        books_uploaded,
        books_downloaded,
        books_failed,
        book_errors,
        encrypted: should_encrypt,
        summary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EchoResult, JournalEntry};
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };

    #[test]
    fn folder_sync_merges_two_stores_bidirectionally_including_epub() {
        let tmp = tempfile::tempdir().unwrap();
        let sync_dir = tmp.path().join("cloud-drive");
        let dir_a = tmp.path().join("pc-a");
        let dir_b = tmp.path().join("pc-b");

        let mut store_a = crate::Store::open(dir_a.clone()).unwrap();
        store_a.install_sample().unwrap();
        store_a
            .record(
                "mood",
                "电脑A写下的手账".into(),
                Some("安静".into()),
                EchoResult {
                    quotes: vec![],
                    reply: "晚安".into(),
                    demo: false,
                },
                None,
            )
            .unwrap();

        let settings = SyncSettings {
            mode: "folder".into(),
            folder_path: sync_dir.to_string_lossy().into_owned(),
            sync_books: true,
            ..Default::default()
        };

        let out_a = run_sync(&dir_a, &store_a.state, &settings, "", "").unwrap();
        assert_eq!(out_a.books_uploaded, 1);
        assert!(!out_a.encrypted);

        let mut store_b = crate::Store::open(dir_b.clone()).unwrap();
        store_b.state.journal.push(JournalEntry {
            id: "entry-b".into(),
            created_at: now(),
            kind: "mood".into(),
            input: "电脑B写下的手账".into(),
            mood: Some("期待".into()),
            echo: EchoResult {
                quotes: vec![],
                reply: "早安".into(),
                demo: false,
            },
            location: None,
            favorite: false,
        });

        let out_b = run_sync(&dir_b, &store_b.state, &settings, "", "").unwrap();
        assert_eq!(out_b.books_downloaded, 1);
        assert_eq!(out_b.merged_state.books.len(), 1);
        assert_eq!(out_b.merged_state.journal.len(), 2);
        let book_id = &out_b.merged_state.books[0].id;
        assert!(dir_b.join("books").join(book_id).join("book.epub").exists());
    }

    #[test]
    fn e2ee_folder_sync_encrypts_snapshot_and_epub_and_blocks_wrong_passphrase() {
        let tmp = tempfile::tempdir().unwrap();
        let sync_dir = tmp.path().join("cloud-drive");
        let dir_a = tmp.path().join("pc-a");
        let dir_b = tmp.path().join("pc-b");

        let mut store_a = crate::Store::open(dir_a.clone()).unwrap();
        store_a.install_sample().unwrap();
        store_a
            .record(
                "mood",
                "绝密午夜私人日记正文".into(),
                Some("独处".into()),
                EchoResult {
                    quotes: vec![],
                    reply: "放心，已端到端加密".into(),
                    demo: false,
                },
                None,
            )
            .unwrap();

        let pass = e2ee::generate_recovery_passphrase();
        let settings = SyncSettings {
            mode: "folder".into(),
            folder_path: sync_dir.to_string_lossy().into_owned(),
            sync_books: true,
            e2ee_enabled: true,
            ..Default::default()
        };

        let out_a = run_sync(&dir_a, &store_a.state, &settings, "", &pass).unwrap();
        assert!(out_a.encrypted);
        assert_eq!(out_a.books_uploaded, 1);
        assert!(out_a.summary.contains("E2EE AES-256-GCM"));

        // Verify cloud snapshot on disk is ciphertext and leaks zero plaintext
        let raw_snap = fs::read(sync_dir.join("glow-sync").join("snapshot.json")).unwrap();
        assert!(e2ee::is_encrypted_envelope(&raw_snap));
        assert!(!String::from_utf8_lossy(&raw_snap).contains("绝密午夜私人日记正文"));

        let book_id = &store_a.state.books[0].id;
        let enc_book_path = sync_dir
            .join("glow-sync")
            .join("books")
            .join(format!("{book_id}.epub.glowenc"));
        assert!(enc_book_path.exists());
        assert!(e2ee::is_encrypted_envelope(
            &fs::read(&enc_book_path).unwrap()
        ));

        // Device B cannot decrypt with missing or wrong passphrase
        let store_b = crate::Store::open(dir_b.clone()).unwrap();
        let settings_b_plain = SyncSettings {
            mode: "folder".into(),
            folder_path: sync_dir.to_string_lossy().into_owned(),
            sync_books: true,
            e2ee_enabled: false,
            ..Default::default()
        };
        assert!(run_sync(&dir_b, &store_b.state, &settings_b_plain, "", "").is_err());
        assert!(run_sync(&dir_b, &store_b.state, &settings, "", "WRONG-KEY-1234").is_err());

        // Device B decrypts cleanly with correct passphrase (even if local e2ee toggle wasn't flipped yet!)
        let out_b = run_sync(&dir_b, &store_b.state, &settings_b_plain, "", &pass).unwrap();
        assert!(out_b.encrypted);
        assert!(out_b.merged_state.sync.e2ee_enabled);
        assert_eq!(out_b.books_downloaded, 1);
        assert_eq!(out_b.merged_state.journal.len(), 1);
        assert_eq!(out_b.merged_state.journal[0].input, "绝密午夜私人日记正文");
        assert!(dir_b.join("books").join(book_id).join("book.epub").exists());
    }

    #[test]
    fn github_sync_handles_pull_merge_push_over_rest_api_with_e2ee() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let server = std::thread::spawn(move || {
            let mut put_received = false;
            for step in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut buf = Vec::new();
                let header_end = loop {
                    let mut b = [0u8; 1];
                    stream.read_exact(&mut b).unwrap();
                    buf.push(b[0]);
                    if buf.ends_with(b"\r\n\r\n") {
                        break buf.len();
                    }
                };
                let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
                let content_len: usize = head
                    .lines()
                    .find_map(|l| {
                        let lower = l.to_ascii_lowercase();
                        lower
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if content_len > 0 {
                    buf.resize(header_end + content_len, 0);
                    stream.read_exact(&mut buf[header_end..]).unwrap();
                }
                if step == 0 {
                    assert!(head.starts_with("GET "));
                    let body = r#"{"message":"Not Found"}"#;
                    write!(
                        stream,
                        "HTTP/1.1 404 Not Found\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .unwrap();
                } else {
                    assert!(head.starts_with("PUT "));
                    let payload: Value = serde_json::from_slice(&buf[header_end..]).unwrap();
                    let decoded = base64::engine::general_purpose::STANDARD
                        .decode(payload["content"].as_str().unwrap())
                        .unwrap();
                    assert!(
                        e2ee::is_encrypted_envelope(&decoded),
                        "GitHub E2EE push must upload an encrypted envelope"
                    );
                    put_received = true;
                    let body = r#"{"content":{"sha":"abc123"}}"#;
                    write!(
                        stream,
                        "HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .unwrap();
                }
            }
            put_received
        });

        let tmp = tempfile::tempdir().unwrap();
        let store = crate::Store::open(tmp.path().to_path_buf()).unwrap();
        let settings = SyncSettings {
            mode: "github".into(),
            github_owner: "alice".into(),
            github_repo: "glow-sync-private".into(),
            github_branch: "main".into(),
            github_api_base: format!("http://{addr}"),
            sync_books: false,
            e2ee_enabled: true,
            ..Default::default()
        };
        let outcome = run_sync(
            tmp.path(),
            &store.state,
            &settings,
            "ghp_test_token",
            "GLOW-TEST-PASS-2026",
        )
        .unwrap();
        assert!(outcome.encrypted);
        assert!(outcome.merged_state.sync.last_sync_at.is_some());
        assert!(server.join().unwrap());
    }

    fn test_large_epub_bytes() -> Vec<u8> {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("target")
            .join("fixtures")
            .join("hundred-years.epub");
        if fixture.is_file() {
            return fs::read(&fixture).unwrap();
        }
        // Fallback for clean CI without pre-generated target/fixtures: build a real >1.5 MB valid EPUB
        let mut big_chapter = String::with_capacity(2_200_000);
        big_chapter.push_str("第一章 远方来信\n");
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        for i in 0..24_000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            big_chapter.push_str(&format!(
                "段落{i:05}：微光夜读测试正文 {:016x} {:016x} {:016x}。\n",
                seed,
                seed.rotate_left(17),
                seed.rotate_right(11)
            ));
        }
        let epub = crate::library::text_epub(&big_chapter, "大书同步测试", "测试作者").unwrap();
        assert!(
            epub.len() > 1_100_000,
            "fallback test epub must exceed 1 MB, got {} bytes",
            epub.len()
        );
        epub
    }

    fn sha256_hex_bytes(bytes: &[u8]) -> String {
        use sha2::Digest as _;
        format!("{:x}", sha2::Sha256::digest(bytes))
    }

    type RecordedMockReq = (String, String, Option<String>);

    struct MiniGithubMock {
        addr: std::net::SocketAddr,
        stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        requests: std::sync::Arc<std::sync::Mutex<Vec<RecordedMockReq>>>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl MiniGithubMock {
        fn start(
            initial_files: std::collections::HashMap<String, Vec<u8>>,
            force_403_on_large_json: bool,
            truncate_book_response: Option<Vec<u8>>,
        ) -> Self {
            use std::sync::{
                Arc, Mutex,
                atomic::{AtomicBool, Ordering},
            };
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let stop = Arc::new(AtomicBool::new(false));
            let requests = Arc::new(Mutex::new(Vec::new()));
            let files = Arc::new(Mutex::new(initial_files));

            let stop_bg = Arc::clone(&stop);
            let reqs_bg = Arc::clone(&requests);
            let files_bg = Arc::clone(&files);

            let handle = std::thread::spawn(move || {
                while !stop_bg.load(Ordering::SeqCst) {
                    let Ok((mut stream, _)) = listener.accept() else {
                        break;
                    };
                    if stop_bg.load(Ordering::SeqCst) {
                        break;
                    }
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                    let mut header_buf = Vec::new();
                    let mut eof = false;
                    loop {
                        let mut b = [0u8; 1];
                        match stream.read(&mut b) {
                            Ok(0) => {
                                eof = true;
                                break;
                            }
                            Ok(_) => {
                                header_buf.push(b[0]);
                                if header_buf.ends_with(b"\r\n\r\n") {
                                    break;
                                }
                            }
                            Err(_) => {
                                eof = true;
                                break;
                            }
                        }
                    }
                    if eof || header_buf.is_empty() {
                        continue;
                    }
                    let head = String::from_utf8_lossy(&header_buf).into_owned();
                    let mut lines = head.split("\r\n");
                    let req_line = lines.next().unwrap_or("");
                    let mut parts = req_line.split_whitespace();
                    let method = parts.next().unwrap_or("GET").to_owned();
                    let target = parts.next().unwrap_or("/");
                    let path_only = target.split('?').next().unwrap_or(target).to_owned();
                    let mut accept = None;
                    let mut content_len = 0usize;
                    for line in lines {
                        if let Some((k, v)) = line.split_once(':') {
                            let kl = k.trim().to_ascii_lowercase();
                            if kl == "accept" {
                                accept = Some(v.trim().to_owned());
                            } else if kl == "content-length" {
                                content_len = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                    let mut req_body = vec![0u8; content_len];
                    if content_len > 0 && stream.read_exact(&mut req_body).is_err() {
                        continue;
                    }
                    reqs_bg.lock().unwrap().push((
                        method.clone(),
                        path_only.clone(),
                        accept.clone(),
                    ));

                    let is_raw = accept
                        .as_deref()
                        .is_some_and(|a| a.contains("application/vnd.github.raw"));

                    let (status, ctype, resp_body): (u16, &str, Vec<u8>) = if let Some(rest) =
                        path_only.strip_prefix("/repos/alice/glow/contents/")
                    {
                        let mut map = files_bg.lock().unwrap();
                        if method == "PUT" {
                            let v: Value = serde_json::from_slice(&req_body).unwrap();
                            let decoded = base64::engine::general_purpose::STANDARD
                                .decode(v["content"].as_str().unwrap())
                                .unwrap();
                            let sha = sha256_hex_bytes(&decoded);
                            map.insert(rest.to_owned(), decoded);
                            (
                                201,
                                "application/json",
                                json!({"content": {"sha": sha}}).to_string().into_bytes(),
                            )
                        } else if let Some(bytes) = map.get(rest) {
                            if rest.starts_with("glow-sync/books/")
                                && let Some(ref trunc) = truncate_book_response
                            {
                                if is_raw {
                                    (200, "application/octet-stream", trunc.clone())
                                } else {
                                    let b64 =
                                        base64::engine::general_purpose::STANDARD.encode(trunc);
                                    (
                                        200,
                                        "application/json",
                                        json!({
                                            "sha": "trunc-sha",
                                            "size": trunc.len(),
                                            "encoding": "base64",
                                            "content": b64
                                        })
                                        .to_string()
                                        .into_bytes(),
                                    )
                                }
                            } else if is_raw {
                                (200, "application/octet-stream", bytes.clone())
                            } else if bytes.len() > 1_000_000 {
                                if force_403_on_large_json {
                                    (
                                            403,
                                            "application/json",
                                            json!({
                                                "message": "This API returns blobs up to 1 MB in size. The requested blob is too large to fetch via the API, but you can use the Git Data API to request blobs up to 100 MB in size.",
                                                "errors": [{"code": "too_large"}]
                                            })
                                            .to_string()
                                            .into_bytes(),
                                        )
                                } else {
                                    // Real GitHub REST API semantics for 1..100 MB files
                                    let sha = sha256_hex_bytes(bytes);
                                    (
                                        200,
                                        "application/json",
                                        json!({
                                            "sha": sha,
                                            "size": bytes.len(),
                                            "encoding": "none",
                                            "content": ""
                                        })
                                        .to_string()
                                        .into_bytes(),
                                    )
                                }
                            } else {
                                let sha = sha256_hex_bytes(bytes);
                                let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
                                (
                                    200,
                                    "application/json",
                                    json!({
                                        "sha": sha,
                                        "size": bytes.len(),
                                        "encoding": "base64",
                                        "content": b64
                                    })
                                    .to_string()
                                    .into_bytes(),
                                )
                            }
                        } else {
                            (
                                404,
                                "application/json",
                                br#"{"message":"Not Found"}"#.to_vec(),
                            )
                        }
                    } else if let Some(sha_req) =
                        path_only.strip_prefix("/repos/alice/glow/git/blobs/")
                    {
                        let map = files_bg.lock().unwrap();
                        if let Some(bytes) = map.values().find(|b| sha256_hex_bytes(b) == sha_req) {
                            if is_raw {
                                (200, "application/octet-stream", bytes.clone())
                            } else {
                                let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
                                (
                                    200,
                                    "application/json",
                                    json!({
                                        "sha": sha_req,
                                        "size": bytes.len(),
                                        "encoding": "base64",
                                        "content": b64
                                    })
                                    .to_string()
                                    .into_bytes(),
                                )
                            }
                        } else {
                            (
                                404,
                                "application/json",
                                br#"{"message":"Not Found"}"#.to_vec(),
                            )
                        }
                    } else {
                        (
                            404,
                            "application/json",
                            br#"{"message":"Not Found"}"#.to_vec(),
                        )
                    };

                    let status_text = match status {
                        200 => "OK",
                        201 => "Created",
                        403 => "Forbidden",
                        404 => "Not Found",
                        _ => "Status",
                    };
                    let header = format!(
                        "HTTP/1.1 {status} {status_text}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        resp_body.len()
                    );
                    let _ = stream.write_all(header.as_bytes());
                    let _ = stream.write_all(&resp_body);
                    let _ = stream.flush();
                }
            });

            Self {
                addr,
                stop,
                requests,
                handle: Some(handle),
            }
        }

        fn base_url(&self) -> String {
            format!("http://{}", self.addr)
        }

        fn requests(&self) -> Vec<(String, String, Option<String>)> {
            self.requests.lock().unwrap().clone()
        }
    }

    impl Drop for MiniGithubMock {
        fn drop(&mut self) {
            self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
            let _ = std::net::TcpStream::connect(self.addr);
            if let Some(h) = self.handle.take() {
                let _ = h.join();
            }
        }
    }

    #[test]
    fn github_contents_empty_content_is_rejected() {
        let big = vec![0x50u8; 1_200_000];
        let mut initial = std::collections::HashMap::new();
        initial.insert("glow-sync/books/big.epub".to_owned(), big);
        let mock = MiniGithubMock::start(initial, false, None);
        let client = http_client().unwrap();

        let res = github_get_file(
            &client,
            &mock.base_url(),
            "alice",
            "glow",
            "main",
            "glow-sync/books/big.epub",
            "ghp_token",
        );
        assert!(
            res.is_err(),
            "github_get_file MUST reject encoding:\"none\"/content:\"\" instead of returning Ok(vec![])"
        );
    }

    #[test]
    fn large_book_download_uses_blob_or_raw_api() {
        let epub_bytes = test_large_epub_bytes();
        assert!(epub_bytes.len() > 1_000_000);
        let expected_sha = sha256_hex_bytes(&epub_bytes);

        let tmp = tempfile::tempdir().unwrap();
        let dir_a = tmp.path().join("dev-a");
        let dir_b = tmp.path().join("dev-b");

        let mut store_a = crate::Store::open(dir_a.clone()).unwrap();
        let src_path = tmp.path().join("big.epub");
        fs::write(&src_path, &epub_bytes).unwrap();
        let book_id = store_a.import_book(&src_path, None).unwrap();
        let uploaded_epub = fs::read(dir_a.join("books").join(&book_id).join("book.epub")).unwrap();
        let uploaded_sha = sha256_hex_bytes(&uploaded_epub);
        assert!(uploaded_epub.len() > 1_000_000);
        let _ = expected_sha;

        let mock = MiniGithubMock::start(std::collections::HashMap::new(), false, None);
        let settings = SyncSettings {
            mode: "github".into(),
            github_owner: "alice".into(),
            github_repo: "glow".into(),
            github_branch: "main".into(),
            github_api_base: mock.base_url(),
            sync_books: true,
            e2ee_enabled: false,
            ..Default::default()
        };

        // Device A uploads >1MB book + snapshot
        let out_a = run_sync(&dir_a, &store_a.state, &settings, "ghp_tok", "").unwrap();
        assert_eq!(out_a.books_uploaded, 1);

        // Device B pulls >1MB book from real GitHub-semantics mock (JSON returns encoding:"none", content:"")
        let store_b = crate::Store::open(dir_b.clone()).unwrap();
        let out_b = run_sync(&dir_b, &store_b.state, &settings, "ghp_tok", "").unwrap();
        assert_eq!(out_b.books_downloaded, 1);

        let downloaded_path = dir_b.join("books").join(&book_id).join("book.epub");
        let downloaded = fs::read(&downloaded_path).unwrap();
        assert_eq!(downloaded.len(), uploaded_epub.len());
        assert_eq!(sha256_hex_bytes(&downloaded), uploaded_sha);
        assert_eq!(&downloaded[..4], b"PK\x03\x04");
        crate::library::normalize_epub(&downloaded)
            .expect("downloaded large EPUB must parse cleanly");

        // Verify download request used raw media type or git blobs API
        let reqs = mock.requests();
        let used_raw_or_blob = reqs.iter().any(|(m, p, acc)| {
            m == "GET"
                && ((p.contains("/git/blobs/"))
                    || (p.contains(&format!("/contents/glow-sync/books/{book_id}.epub"))
                        && acc
                            .as_deref()
                            .is_some_and(|a| a.contains("application/vnd.github.raw"))))
        });
        assert!(
            used_raw_or_blob,
            "large book download must use Git Blobs API or application/vnd.github.raw; requests={reqs:?}"
        );
    }

    #[test]
    fn truncated_download_never_writes_zero_byte_epub() {
        let tmp = tempfile::tempdir().unwrap();
        let dir_a = tmp.path().join("dev-a");
        let dir_b = tmp.path().join("dev-b");

        let mut store_a = crate::Store::open(dir_a.clone()).unwrap();
        store_a.install_sample().unwrap();
        let book_id = store_a.state.books[0].id.clone();
        let epub_bytes = fs::read(dir_a.join("books").join(&book_id).join("book.epub")).unwrap();
        let snap = SyncSnapshot::from_state(&store_a.state, "DeviceA".into());
        let snap_bytes = serde_json::to_vec_pretty(&snap).unwrap();

        let mut initial = std::collections::HashMap::new();
        initial.insert(SNAPSHOT_PATH.to_owned(), snap_bytes);
        initial.insert(format!("glow-sync/books/{book_id}.epub"), epub_bytes);

        // Inject 0-byte truncated response for the book download
        let mock = MiniGithubMock::start(initial, false, Some(Vec::new()));
        let settings = SyncSettings {
            mode: "github".into(),
            github_owner: "alice".into(),
            github_repo: "glow".into(),
            github_branch: "main".into(),
            github_api_base: mock.base_url(),
            sync_books: true,
            e2ee_enabled: false,
            ..Default::default()
        };

        let store_b = crate::Store::open(dir_b.clone()).unwrap();
        let res = run_sync(&dir_b, &store_b.state, &settings, "ghp_tok", "");
        let local_epub = dir_b.join("books").join(&book_id).join("book.epub");
        assert!(
            !local_epub.exists(),
            "truncated/0-byte download must NEVER write book.epub to disk"
        );
        match res {
            Ok(out) => {
                assert_eq!(out.books_downloaded, 0);
                assert!(
                    out.summary.contains("下载失败"),
                    "summary must report failed download, got: {}",
                    out.summary
                );
            }
            Err(err) => {
                assert!(!err.to_string().is_empty());
            }
        }
    }

    #[test]
    fn corrupted_local_epub_is_repaired_on_next_sync() {
        let tmp = tempfile::tempdir().unwrap();
        let dir_a = tmp.path().join("dev-a");
        let dir_b = tmp.path().join("dev-b");

        let mut store_a = crate::Store::open(dir_a.clone()).unwrap();
        store_a.install_sample().unwrap();
        let book_id = store_a.state.books[0].id.clone();
        let valid_epub = fs::read(dir_a.join("books").join(&book_id).join("book.epub")).unwrap();
        let expected_sha = sha256_hex_bytes(&valid_epub);

        let snap = SyncSnapshot::from_state(&store_a.state, "DeviceA".into());
        let mut initial = std::collections::HashMap::new();
        initial.insert(
            SNAPSHOT_PATH.to_owned(),
            serde_json::to_vec_pretty(&snap).unwrap(),
        );
        initial.insert(
            format!("glow-sync/books/{book_id}.epub"),
            valid_epub.clone(),
        );

        let mock = MiniGithubMock::start(initial, false, None);
        let settings = SyncSettings {
            mode: "github".into(),
            github_owner: "alice".into(),
            github_repo: "glow".into(),
            github_branch: "main".into(),
            github_api_base: mock.base_url(),
            sync_books: true,
            e2ee_enabled: false,
            ..Default::default()
        };

        // Pre-seed Device B with a corrupted 0-byte local book.epub
        let store_b = crate::Store::open(dir_b.clone()).unwrap();
        let broken_path = dir_b.join("books").join(&book_id).join("book.epub");
        fs::create_dir_all(broken_path.parent().unwrap()).unwrap();
        fs::write(&broken_path, b"").unwrap();
        assert!(broken_path.exists());
        assert_eq!(fs::metadata(&broken_path).unwrap().len(), 0);

        let out_b = run_sync(&dir_b, &store_b.state, &settings, "ghp_tok", "").unwrap();
        assert_eq!(
            out_b.books_downloaded, 1,
            "corrupted 0-byte local book.epub must trigger re-download"
        );
        let repaired = fs::read(&broken_path).unwrap();
        assert_eq!(sha256_hex_bytes(&repaired), expected_sha);
        assert_eq!(&repaired[..4], b"PK\x03\x04");
        crate::library::normalize_epub(&repaired).expect("repaired EPUB must be valid");
    }
}
