use anyhow::{Context, Result, anyhow, ensure};
use base64::Engine as _;
use glow_core::{
    State, SyncSettings, e2ee,
    model::now,
    store::atomic_write,
    sync::{MergeReport, SyncSnapshot, merge_state_with_snapshot},
};
use serde_json::{Value, json};
use std::{fs, path::Path, time::Duration};

const SNAPSHOT_PATH: &str = "glow-sync/snapshot.json";
const MAX_SYNC_BOOK_BYTES: u64 = 15 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct SyncOutcome {
    pub merged_state: State,
    #[allow(dead_code)]
    pub report: MergeReport,
    #[allow(dead_code)]
    pub books_uploaded: usize,
    #[allow(dead_code)]
    pub books_downloaded: usize,
    #[allow(dead_code)]
    pub encrypted: bool,
    pub summary: String,
}

fn device_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "GlowDesktop".into())
}

fn http_client() -> Result<reqwest::blocking::Client> {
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
    let encoded = body["content"]
        .as_str()
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .context("GitHub 文件内容解码失败")?;
    Ok(Some((bytes, sha)))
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
        github_get_file(&client, &base, &owner, &repo, &branch, SNAPSHOT_PATH, token)?;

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
            if local_epub.exists() {
                if let Ok(meta) = fs::metadata(&local_epub)
                    && meta.len() <= MAX_SYNC_BOOK_BYTES
                {
                    let exists = github_get_file(
                        &client,
                        &base,
                        &owner,
                        &repo,
                        &branch,
                        upload_path,
                        token,
                    )?
                    .is_some();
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
            } else if should_encrypt
                && let Some((enc_bytes, _)) = github_get_file(
                    &client,
                    &base,
                    &owner,
                    &repo,
                    &branch,
                    &remote_enc_path,
                    token,
                )?
            {
                let plain =
                    e2ee::decrypt_bytes(&enc_bytes, passphrase, &e2ee::sync_book_aad(&book.id))?;
                atomic_write(&local_epub, &plain)?;
                books_downloaded += 1;
            } else if let Some((bytes, _)) = github_get_file(
                &client,
                &base,
                &owner,
                &repo,
                &branch,
                &remote_plain_path,
                token,
            )? {
                atomic_write(&local_epub, &bytes)?;
                books_downloaded += 1;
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
    if books_uploaded > 0 || books_downloaded > 0 {
        summary.push_str(&format!(
            "（电子书上传 {books_uploaded} 本 / 下载 {books_downloaded} 本）"
        ));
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
            if local_epub.exists() && !upload_target.exists() {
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
            } else if !local_epub.exists() {
                if should_encrypt && remote_enc.exists() {
                    let enc = fs::read(&remote_enc)?;
                    let plain =
                        e2ee::decrypt_bytes(&enc, passphrase, &e2ee::sync_book_aad(&book.id))?;
                    atomic_write(&local_epub, &plain)?;
                    books_downloaded += 1;
                } else if remote_plain.exists() {
                    let bytes = fs::read(&remote_plain)?;
                    atomic_write(&local_epub, &bytes)?;
                    books_downloaded += 1;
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
    if books_uploaded > 0 || books_downloaded > 0 {
        summary.push_str(&format!(
            "（电子书同步上传 {books_uploaded} 本 / 拉取 {books_downloaded} 本）"
        ));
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
        encrypted: should_encrypt,
        summary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use glow_core::{EchoResult, JournalEntry};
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

        let mut store_a = glow_core::Store::open(dir_a.clone()).unwrap();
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

        let mut store_b = glow_core::Store::open(dir_b.clone()).unwrap();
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

        let mut store_a = glow_core::Store::open(dir_a.clone()).unwrap();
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
        let store_b = glow_core::Store::open(dir_b.clone()).unwrap();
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
        let store = glow_core::Store::open(tmp.path().to_path_buf()).unwrap();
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
}
