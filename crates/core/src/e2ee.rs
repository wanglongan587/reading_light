use crate::sync::SyncSnapshot;
use anyhow::{Context, Result, anyhow, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use ring::{
    aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey},
    pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;
use zeroize::Zeroizing;

pub const ENVELOPE_FORMAT: &str = "glow-e2ee-v1";
pub const KDF_NAME: &str = "pbkdf2-hmac-sha256";
pub const CIPHER_NAME: &str = "aes-256-gcm";
pub const DEFAULT_PBKDF2_ITERATIONS: u32 = 150_000;
const MIN_PBKDF2_ITERATIONS: u32 = 50_000;
const MAX_PBKDF2_ITERATIONS: u32 = 1_000_000;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const KEY_LEN: usize = 32;

pub const AAD_SYNC_SNAPSHOT: &str = "glow-sync:snapshot";
pub const AAD_BACKUP_SNAPSHOT: &str = "glow-backup:snapshot";

/// Portable authenticated zero-knowledge encryption envelope (`AES-256-GCM` + `PBKDF2-HMAC-SHA256`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EncryptedEnvelope {
    pub format: String,
    pub kdf: String,
    pub iterations: u32,
    pub cipher: String,
    pub salt: String,
    pub nonce: String,
    pub aad: String,
    pub ciphertext: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassphraseStrength {
    Empty,
    Weak,
    Good,
    Strong,
}

impl PassphraseStrength {
    pub fn label(self, english: bool) -> &'static str {
        match (self, english) {
            (Self::Empty, false) => "未设置",
            (Self::Weak, false) => "偏弱（建议 ≥12 位或生成恢复密钥）",
            (Self::Good, false) => "良好",
            (Self::Strong, false) => "高强度",
            (Self::Empty, true) => "Not Set",
            (Self::Weak, true) => "Weak (use 12+ chars or generate key)",
            (Self::Good, true) => "Good",
            (Self::Strong, true) => "Strong",
        }
    }
}

pub fn passphrase_strength(passphrase: &str) -> PassphraseStrength {
    let trimmed = passphrase.trim();
    if trimmed.is_empty() {
        return PassphraseStrength::Empty;
    }
    let len = trimmed.chars().count();
    let has_upper = trimmed.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = trimmed.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
    let has_symbol = trimmed
        .chars()
        .any(|c| !c.is_ascii_alphanumeric() || !c.is_ascii());
    let classes = [has_upper, has_lower, has_digit, has_symbol]
        .into_iter()
        .filter(|&b| b)
        .count();

    if len >= 20 || (len >= 14 && classes >= 3) {
        PassphraseStrength::Strong
    } else if len >= 10 && classes >= 2 {
        PassphraseStrength::Good
    } else {
        PassphraseStrength::Weak
    }
}

/// Generates a high-entropy (80-bit CSPRNG) readable recovery passphrase like
/// `GLOW-K7M4-9X2P-W3QR-8V5N` using an unambiguous Crockford-like alphabet.
pub fn generate_recovery_passphrase() -> String {
    const ALPHABET: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
    let rng = SystemRandom::new();
    let mut raw = [0u8; 16];
    let _ = rng.fill(&mut raw);
    let mut out = String::with_capacity(24);
    out.push_str("GLOW");
    for (idx, byte) in raw.iter().enumerate() {
        if idx % 4 == 0 {
            out.push('-');
        }
        out.push(ALPHABET[(*byte as usize) % ALPHABET.len()] as char);
    }
    out
}

pub fn sync_book_aad(book_id: &str) -> String {
    format!("glow-sync:book:{book_id}")
}

pub fn backup_asset_aad(rel_path: &str) -> String {
    format!("glow-backup:asset:{rel_path}")
}

/// Fast non-destructive check for whether a byte payload is a `glow-e2ee-v1` encrypted envelope.
pub fn is_encrypted_envelope(bytes: &[u8]) -> bool {
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return false;
    };
    val.get("format").and_then(|v| v.as_str()) == Some(ENVELOPE_FORMAT)
}

fn derive_key(passphrase: &str, salt: &[u8], iterations: u32) -> Result<Zeroizing<[u8; KEY_LEN]>> {
    let trimmed = passphrase.trim();
    ensure!(
        trimmed.chars().count() >= 6,
        "端到端加密密钥至少需要 6 个字符，建议使用「生成高强度恢复密钥」"
    );
    ensure!(
        (MIN_PBKDF2_ITERATIONS..=MAX_PBKDF2_ITERATIONS).contains(&iterations),
        "端到端加密参数不在安全允许范围内"
    );
    let iters = NonZeroU32::new(iterations).ok_or_else(|| anyhow!("无效的加密迭代次数"))?;
    let mut key = Zeroizing::new([0u8; KEY_LEN]);
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iters,
        salt,
        trimmed.as_bytes(),
        key.as_mut(),
    );
    Ok(key)
}

/// Encrypts arbitrary bytes into a self-describing JSON `glow-e2ee-v1` AEAD envelope.
pub fn encrypt_bytes(plaintext: &[u8], passphrase: &str, aad: &str) -> Result<Vec<u8>> {
    encrypt_bytes_with_iterations(plaintext, passphrase, aad, DEFAULT_PBKDF2_ITERATIONS)
}

fn encrypt_bytes_with_iterations(
    plaintext: &[u8],
    passphrase: &str,
    aad: &str,
    iterations: u32,
) -> Result<Vec<u8>> {
    let rng = SystemRandom::new();
    let mut salt = [0u8; SALT_LEN];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    rng.fill(&mut salt)
        .map_err(|_| anyhow!("无法获取系统安全随机数（salt）"))?;
    rng.fill(&mut nonce_bytes)
        .map_err(|_| anyhow!("无法获取系统安全随机数（nonce）"))?;

    let key_bytes = derive_key(passphrase, &salt, iterations)?;
    let unbound = UnboundKey::new(&AES_256_GCM, key_bytes.as_ref())
        .map_err(|_| anyhow!("无法初始化 AES-256-GCM 密钥"))?;
    let key = LessSafeKey::new(unbound);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    let mut in_out = plaintext.to_vec();
    key.seal_in_place_append_tag(nonce, Aad::from(aad.as_bytes()), &mut in_out)
        .map_err(|_| anyhow!("本地端到端加密失败"))?;

    let env = EncryptedEnvelope {
        format: ENVELOPE_FORMAT.into(),
        kdf: KDF_NAME.into(),
        iterations,
        cipher: CIPHER_NAME.into(),
        salt: B64.encode(salt),
        nonce: B64.encode(nonce_bytes),
        aad: aad.to_owned(),
        ciphertext: B64.encode(in_out),
    };
    serde_json::to_vec(&env).context("序列化端到端加密信封失败")
}

/// Verifies and decrypts a `glow-e2ee-v1` AEAD envelope.
pub fn decrypt_bytes(
    envelope_bytes: &[u8],
    passphrase: &str,
    expected_aad: &str,
) -> Result<Vec<u8>> {
    let env: EncryptedEnvelope =
        serde_json::from_slice(envelope_bytes).context("无法解析端到端加密信封格式")?;
    ensure!(
        env.format == ENVELOPE_FORMAT && env.kdf == KDF_NAME && env.cipher == CIPHER_NAME,
        "不支持的端到端加密版本或算法"
    );
    ensure!(
        env.aad == expected_aad,
        "密文上下文校验失败（AAD 不匹配），拒绝解密以防止数据替换攻击"
    );
    let salt = B64
        .decode(env.salt.trim())
        .context("加密信封中的 salt 格式无效")?;
    ensure!(salt.len() == SALT_LEN, "加密信封中的 salt 长度异常");
    let nonce_vec = B64
        .decode(env.nonce.trim())
        .context("加密信封中的 nonce 格式无效")?;
    ensure!(nonce_vec.len() == NONCE_LEN, "加密信封中的 nonce 长度异常");
    let mut nonce_arr = [0u8; NONCE_LEN];
    nonce_arr.copy_from_slice(&nonce_vec);

    let mut ciphertext = B64
        .decode(env.ciphertext.trim())
        .context("加密信封中的密文 Base64 无效")?;

    let key_bytes = derive_key(passphrase, &salt, env.iterations)?;
    let unbound = UnboundKey::new(&AES_256_GCM, key_bytes.as_ref())
        .map_err(|_| anyhow!("无法初始化 AES-256-GCM 密钥"))?;
    let key = LessSafeKey::new(unbound);
    let nonce = Nonce::assume_unique_for_key(nonce_arr);

    let plaintext = key
        .open_in_place(nonce, Aad::from(expected_aad.as_bytes()), &mut ciphertext)
        .map_err(|_| anyhow!("同步密钥错误或远端密文已被篡改，无法解密。"))?;
    Ok(plaintext.to_vec())
}

pub fn encrypt_snapshot(snapshot: &SyncSnapshot, passphrase: &str) -> Result<Vec<u8>> {
    let raw = serde_json::to_vec(snapshot).context("序列化同步快照失败")?;
    encrypt_bytes(&raw, passphrase, AAD_SYNC_SNAPSHOT)
}

/// Transparently parses either an E2EE `glow-e2ee-v1` snapshot or a legacy plaintext JSON snapshot.
/// Returns `(snapshot, was_encrypted)`.
pub fn decrypt_or_parse_snapshot(
    bytes: &[u8],
    passphrase: Option<&str>,
) -> Result<(SyncSnapshot, bool)> {
    if is_encrypted_envelope(bytes) {
        let pass = passphrase
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                anyhow!("远端同步快照已开启零知识端到端加密，请先在同步设置中填写您的同步密钥。")
            })?;
        let plain = decrypt_bytes(bytes, pass, AAD_SYNC_SNAPSHOT)?;
        let snap: SyncSnapshot =
            serde_json::from_slice(&plain).context("解密后的同步快照 JSON 格式损坏")?;
        Ok((snap, true))
    } else {
        let snap: SyncSnapshot = serde_json::from_slice(bytes).context("远端同步快照格式损坏")?;
        Ok((snap, false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_readable_high_entropy_recovery_keys_and_scores_strength() {
        let k1 = generate_recovery_passphrase();
        let k2 = generate_recovery_passphrase();
        assert_ne!(k1, k2);
        assert!(k1.starts_with("GLOW-"));
        assert_eq!(k1.len(), 24);
        assert_eq!(passphrase_strength(&k1), PassphraseStrength::Strong);
        assert_eq!(passphrase_strength(""), PassphraseStrength::Empty);
        assert_eq!(passphrase_strength("123456"), PassphraseStrength::Weak);
        assert_eq!(
            passphrase_strength("QuietDesk2026"),
            PassphraseStrength::Good
        );
    }

    #[test]
    fn aead_encrypt_decrypt_detects_wrong_passphrase_tamper_and_aad_mismatch() {
        let pass = "GLOW-K7M4-9X2P-W3QR-8V5N";
        let secret = b"Private midnight reading note with CJK: \xe5\xbe\xae\xe5\x85\x89\xe6\x89\x8b\xe8\xb4\xa6";
        let env_bytes =
            encrypt_bytes_with_iterations(secret, pass, AAD_SYNC_SNAPSHOT, MIN_PBKDF2_ITERATIONS)
                .unwrap();

        assert!(is_encrypted_envelope(&env_bytes));
        let raw_text = String::from_utf8_lossy(&env_bytes);
        assert!(!raw_text.contains("Private midnight"));

        let opened = decrypt_bytes(&env_bytes, pass, AAD_SYNC_SNAPSHOT).unwrap();
        assert_eq!(opened, secret);

        // Wrong passphrase must fail authentication
        assert!(decrypt_bytes(&env_bytes, "WRONG-PASS-9999", AAD_SYNC_SNAPSHOT).is_err());

        // Swapped AAD context must fail
        assert!(decrypt_bytes(&env_bytes, pass, "glow-sync:book:other").is_err());

        // Tampering with ciphertext must fail GCM tag verification
        let mut parsed: EncryptedEnvelope = serde_json::from_slice(&env_bytes).unwrap();
        let mut ct = B64.decode(&parsed.ciphertext).unwrap();
        ct[0] ^= 0xFF;
        parsed.ciphertext = B64.encode(ct);
        let tampered = serde_json::to_vec(&parsed).unwrap();
        assert!(decrypt_bytes(&tampered, pass, AAD_SYNC_SNAPSHOT).is_err());
    }

    #[test]
    fn snapshot_decoder_handles_both_encrypted_and_legacy_plaintext() {
        let snap = SyncSnapshot {
            device_name: "StudyMac".into(),
            reading_minutes_today: 42,
            ..Default::default()
        };
        let plain_bytes = serde_json::to_vec(&snap).unwrap();
        let (parsed_plain, was_enc) = decrypt_or_parse_snapshot(&plain_bytes, None).unwrap();
        assert!(!was_enc);
        assert_eq!(parsed_plain.reading_minutes_today, 42);

        let enc_bytes = encrypt_snapshot(&snap, "GLOW-TEST-KEY-2026").unwrap();
        assert!(decrypt_or_parse_snapshot(&enc_bytes, None).is_err());
        let (parsed_enc, was_enc_2) =
            decrypt_or_parse_snapshot(&enc_bytes, Some("GLOW-TEST-KEY-2026")).unwrap();
        assert!(was_enc_2);
        assert_eq!(parsed_enc.device_name, "StudyMac");
        assert_eq!(parsed_enc.reading_minutes_today, 42);
    }
}
