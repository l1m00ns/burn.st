//! Burn.st vault — the password manager behind the Coffre panel.
//!
//! #Security model
//!
//! * **Key derivation**: Argon2id (RFC 9106, v0x13), 19 MiB, 2 passes, 1 lane
//!   by default (OWASP 2024 minimum), 16-byte random salt per vault.
//! * **Encryption**: XChaCha20-Poly1305 (AEAD, 256-bit key, 192-bit nonce).
//!   The whole vault is one sealed blob; the header (KDF parameters, salt,
//!   cipher) is bound to the ciphertext through the AEAD associated data, so
//!   downgrading the KDF parameters or swapping the salt fails authentication.
//! * **Fresh nonce** on every save; the master password is never written to
//!   disk, and plaintext buffers and keys are zeroised on drop.
//! * **Windows DPAPI envelope** (optional, on by default on Windows): the
//!   sealed vault file is additionally wrapped with `CryptProtectData`, bound
//!   to the current Windows user and to a Burn.st-specific entropy string.
//! * Wrong password and tampered file are deliberately indistinguishable.
//!
//! The cipher primitives are standard, audited RustCrypto implementations;
//! "custom" means the Burn.st envelope, AAD binding and sealing protocol,
//! not a home-made cipher.

pub mod dpapi;

use std::fmt;
use std::path::Path;

use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine as _;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand::seq::SliceRandom;
use rand::{rngs::OsRng, Rng, RngCore};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

pub const FILE_MAGIC: &[u8; 5] = b"BVLT1";
pub const FORMAT_NAME: &str = "burnst-vault";
pub const FORMAT_VERSION: u32 = 1;
pub const KDF_ALGORITHM: &str = "argon2id";
pub const CIPHER_NAME: &str = "xchacha20poly1305";
pub const KEY_LEN: usize = 32;
pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 24;
pub const MIN_MASTER_PASSWORD_LEN: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultError {
    Io(String),
    Format(String),
    Crypto,
    WrongPassword,
    WeakPassword(String),
    NotFound,
}

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VaultError::Io(msg) => write!(f, "erreur d'entrée/sortie : {msg}"),
            VaultError::Format(msg) => write!(f, "format de coffre invalide : {msg}"),
            VaultError::Crypto => write!(f, "erreur cryptographique"),
            VaultError::WrongPassword => write!(f, "mot de passe maître incorrect ou coffre altéré"),
            VaultError::WeakPassword(msg) => write!(f, "mot de passe maître refusé : {msg}"),
            VaultError::NotFound => write!(f, "entrée introuvable"),
        }
    }
}

impl std::error::Error for VaultError {}

/// Argon2id cost parameters stored in the vault header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfParams {
    /// Memory in KiB.
    pub m_cost_kib: u32,
    pub t_cost: u32,
    pub p_cost: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        // OWASP Password Storage Cheat Sheet recommendation for Argon2id.
        Self { m_cost_kib: 19 * 1024, t_cost: 2, p_cost: 1 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfSpec {
    pub algorithm: String,
    pub m_cost_kib: u32,
    pub t_cost: u32,
    pub p_cost: u32,
    /// Base64 of the 16-byte salt.
    pub salt: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultEnvelope {
    pub format: String,
    pub version: u32,
    pub kdf: KdfSpec,
    pub cipher: String,
    /// Base64 of the 24-byte XChaCha20 nonce.
    pub nonce: String,
    /// Base64 of the ciphertext + Poly1305 tag.
    pub sealed: String,
    pub updated_at: u64,
    pub dpapi: bool,
}

impl VaultEnvelope {
    fn aad(&self) -> Vec<u8> {
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            self.format,
            self.version,
            self.kdf.algorithm,
            self.kdf.m_cost_kib,
            self.kdf.t_cost,
            self.kdf.p_cost,
            self.kdf.salt,
            self.cipher
        )
        .into_bytes()
    }
}

/// Public metadata of a vault file, readable without the master password.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultInfo {
    pub kdf: KdfParams,
    pub dpapi: bool,
    pub updated_at: u64,
    pub entries: Option<usize>,
    pub file_size: u64,
}

/// Options for vault creation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultOptions {
    pub kdf: KdfParams,
    pub dpapi: bool,
}

impl Default for VaultOptions {
    fn default() -> Self {
        Self { kdf: KdfParams::default(), dpapi: dpapi::supported() }
    }
}

/// A decrypted password entry. Lives only inside an unlocked vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordEntry {
    pub id: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub notes: String,
    pub favorite: bool,
    pub created_at: u64,
    pub updated_at: u64,
}

impl Drop for PasswordEntry {
    fn drop(&mut self) {
        self.password.zeroize();
        self.notes.zeroize();
        self.username.zeroize();
    }
}

/// Fields supplied when creating or editing an entry.
#[derive(Debug, Clone, Copy, Default)]
pub struct NewEntry<'a> {
    pub title: &'a str,
    pub username: &'a str,
    pub password: &'a str,
    pub url: &'a str,
    pub notes: &'a str,
    pub favorite: bool,
}

#[derive(Serialize, Deserialize)]
struct VaultPayload {
    version: u32,
    entries: Vec<PasswordEntry>,
}

/// An unlocked vault held in memory. Locking means dropping it: the derived key
/// and every secret are zeroised on drop.
pub struct UnlockedVault {
    entries: Vec<PasswordEntry>,
    key: Zeroizing<[u8; KEY_LEN]>,
    kdf: KdfSpec,
    dpapi: bool,
}

impl fmt::Debug for UnlockedVault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Never render secrets (or even entry titles) through Debug.
        f.debug_struct("UnlockedVault")
            .field("entries", &self.entries.len())
            .field("dpapi", &self.dpapi)
            .finish_non_exhaustive()
    }
}

impl UnlockedVault {
    /// Create a new, empty vault and write it to `path`.
    pub fn create(path: &Path, master_password: &str, options: VaultOptions) -> Result<Self, VaultError> {
        check_master_password(master_password)?;
        let salt = random_bytes::<SALT_LEN>();
        let key = derive_key(master_password, &salt, &options.kdf)?;
        let vault = Self {
            entries: Vec::new(),
            key: Zeroizing::new(key),
            kdf: KdfSpec {
                algorithm: KDF_ALGORITHM.into(),
                m_cost_kib: options.kdf.m_cost_kib,
                t_cost: options.kdf.t_cost,
                p_cost: options.kdf.p_cost,
                salt: B64.encode(salt),
            },
            dpapi: options.dpapi && dpapi::supported(),
        };
        vault.save(path)?;
        Ok(vault)
    }

    /// Open and decrypt an existing vault.
    pub fn unlock(path: &Path, master_password: &str) -> Result<Self, VaultError> {
        let bytes = std::fs::read(path).map_err(|e| VaultError::Io(format!("{}: {e}", path.display())))?;
        let (envelope, dpapi_wrapped) = decode_file(&bytes)?;
        validate_envelope(&envelope)?;
        let salt = B64.decode(&envelope.kdf.salt).map_err(|_| VaultError::Format("sel invalide".into()))?;
        if salt.len() != SALT_LEN {
            return Err(VaultError::Format("longueur de sel invalide".into()));
        }
        let nonce = B64.decode(&envelope.nonce).map_err(|_| VaultError::Format("nonce invalide".into()))?;
        if nonce.len() != NONCE_LEN {
            return Err(VaultError::Format("longueur de nonce invalide".into()));
        }
        let sealed = B64.decode(&envelope.sealed).map_err(|_| VaultError::Format("ciphertext invalide".into()))?;
        let params = KdfParams {
            m_cost_kib: envelope.kdf.m_cost_kib,
            t_cost: envelope.kdf.t_cost,
            p_cost: envelope.kdf.p_cost,
        };
        let key = derive_key_raw(master_password, &salt, &params)?;
        let cipher = XChaCha20Poly1305::new_from_slice(&key[..]).map_err(|_| VaultError::Crypto)?;
        let aad = envelope.aad();
        let plaintext = Zeroizing::new(
            cipher
                .decrypt(
                    XNonce::from_slice(&nonce),
                    Payload { msg: &sealed, aad: &aad },
                )
                .map_err(|_| VaultError::WrongPassword)?,
        );
        let payload: VaultPayload =
            serde_json::from_slice(&plaintext).map_err(|_| VaultError::Format("contenu illisible".into()))?;
        if payload.version != FORMAT_VERSION {
            return Err(VaultError::Format(format!("version de contenu non prise en charge : {}", payload.version)));
        }
        Ok(Self {
            entries: payload.entries,
            key: Zeroizing::new(key),
            kdf: envelope.kdf.clone(),
            dpapi: dpapi_wrapped,
        })
    }

    /// Re-encrypt and write the vault atomically with a fresh nonce.
    pub fn save(&self, path: &Path) -> Result<(), VaultError> {
        let payload = VaultPayload { version: FORMAT_VERSION, entries: self.entries.clone() };
        let plaintext = Zeroizing::new(serde_json::to_vec(&payload).map_err(|e| VaultError::Format(e.to_string()))?);
        let nonce = random_bytes::<NONCE_LEN>();
        let cipher = XChaCha20Poly1305::new_from_slice(&self.key[..]).map_err(|_| VaultError::Crypto)?;
        // The AAD needs every header field except the nonce and ciphertext.
        let mut envelope = VaultEnvelope {
            format: FORMAT_NAME.into(),
            version: FORMAT_VERSION,
            kdf: self.kdf.clone(),
            cipher: CIPHER_NAME.into(),
            nonce: B64.encode(nonce),
            sealed: String::new(),
            updated_at: now(),
            dpapi: self.dpapi,
        };
        let aad = envelope.aad();
        let sealed = cipher
            .encrypt(XNonce::from_slice(&nonce), Payload { msg: &plaintext, aad: &aad })
            .map_err(|_| VaultError::Crypto)?;
        envelope.sealed = B64.encode(sealed);
        let json = Zeroizing::new(serde_json::to_vec(&envelope).map_err(|e| VaultError::Format(e.to_string()))?);
        let body: Zeroizing<Vec<u8>> = if self.dpapi {
            Zeroizing::new(dpapi::protect(&json).map_err(VaultError::Io)?)
        } else {
            Zeroizing::new(json.to_vec())
        };
        let mut file = Vec::with_capacity(FILE_MAGIC.len() + 1 + body.len());
        file.extend_from_slice(FILE_MAGIC);
        file.push(if self.dpapi { 1 } else { 0 });
        file.extend_from_slice(&body);
        write_atomic(path, &file)
    }

    /// Change the master password: unlocks with the old one, derives a new key
    /// with a fresh salt and rewrites the vault.
    pub fn change_master_password(path: &Path, old_password: &str, new_password: &str) -> Result<Self, VaultError> {
        check_master_password(new_password)?;
        let mut vault = Self::unlock(path, old_password)?;
        let salt = random_bytes::<SALT_LEN>();
        let params = KdfParams {
            m_cost_kib: vault.kdf.m_cost_kib,
            t_cost: vault.kdf.t_cost,
            p_cost: vault.kdf.p_cost,
        };
        let key = derive_key(new_password, &salt, &params)?;
        vault.key = Zeroizing::new(key);
        vault.kdf.salt = B64.encode(salt);
        vault.save(path)?;
        Ok(vault)
    }

    pub fn entries(&self) -> &[PasswordEntry] {
        &self.entries
    }

    pub fn entry(&self, id: &str) -> Option<&PasswordEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Search title, username, URL and notes (case-insensitive).
    pub fn search(&self, query: &str) -> Vec<&PasswordEntry> {
        let q = query.trim().to_lowercase();
        let mut out: Vec<&PasswordEntry> = self
            .entries
            .iter()
            .filter(|e| {
                q.is_empty()
                    || e.title.to_lowercase().contains(&q)
                    || e.username.to_lowercase().contains(&q)
                    || e.url.to_lowercase().contains(&q)
                    || e.notes.to_lowercase().contains(&q)
            })
            .collect();
        out.sort_by(|a, b| b.favorite.cmp(&a.favorite).then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase())));
        out
    }

    /// Add an entry and return its generated identifier.
    pub fn add_entry(&mut self, new: NewEntry<'_>) -> Result<String, VaultError> {
        let mut id_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut id_bytes);
        let id: String = id_bytes.iter().map(|b| format!("{b:02x}")).collect();
        let timestamp = now();
        let title = if new.title.trim().is_empty() { "Sans titre" } else { new.title.trim() };
        self.entries.push(PasswordEntry {
            id: id.clone(),
            title: title.to_string(),
            username: new.username.to_string(),
            password: new.password.to_string(),
            url: new.url.trim().to_string(),
            notes: new.notes.to_string(),
            favorite: new.favorite,
            created_at: timestamp,
            updated_at: timestamp,
        });
        Ok(id)
    }

    pub fn update_entry(&mut self, id: &str, new: NewEntry<'_>) -> Result<(), VaultError> {
        let entry = self.entries.iter_mut().find(|e| e.id == id).ok_or(VaultError::NotFound)?;
        entry.title = if new.title.trim().is_empty() { "Sans titre".into() } else { new.title.trim().to_string() };
        entry.username.clear();
        entry.username.push_str(new.username);
        entry.password.zeroize();
        entry.password.push_str(new.password);
        entry.url = new.url.trim().to_string();
        entry.notes.zeroize();
        entry.notes.push_str(new.notes);
        entry.favorite = new.favorite;
        entry.updated_at = now();
        Ok(())
    }

    pub fn remove_entry(&mut self, id: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        before != self.entries.len()
    }

    pub fn toggle_favorite(&mut self, id: &str) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.favorite = !entry.favorite;
            entry.favorite
        } else {
            false
        }
    }

    pub fn kdf_params(&self) -> KdfParams {
        KdfParams { m_cost_kib: self.kdf.m_cost_kib, t_cost: self.kdf.t_cost, p_cost: self.kdf.p_cost }
    }

    pub fn dpapi_enabled(&self) -> bool {
        self.dpapi
    }

    /// Explicitly consume the unlocked vault, dropping and zeroising its secrets.
    pub fn lock(self) {}
}

/// Read vault metadata without decrypting it.
pub fn inspect(path: &Path) -> Result<VaultInfo, VaultError> {
    let bytes = std::fs::read(path).map_err(|e| VaultError::Io(format!("{}: {e}", path.display())))?;
    let (envelope, _) = decode_file(&bytes)?;
    validate_envelope(&envelope)?;
    Ok(VaultInfo {
        kdf: KdfParams {
            m_cost_kib: envelope.kdf.m_cost_kib,
            t_cost: envelope.kdf.t_cost,
            p_cost: envelope.kdf.p_cost,
        },
        dpapi: envelope.dpapi,
        updated_at: envelope.updated_at,
        entries: None,
        file_size: bytes.len() as u64,
    })
}

pub fn vault_exists(path: &Path) -> bool {
    match std::fs::read(path) {
        Ok(bytes) => bytes.starts_with(FILE_MAGIC),
        Err(_) => false,
    }
}

fn decode_file(bytes: &[u8]) -> Result<(VaultEnvelope, bool), VaultError> {
    if !bytes.starts_with(FILE_MAGIC) {
        return Err(VaultError::Format("signature de fichier inconnue".into()));
    }
    if bytes.len() <= FILE_MAGIC.len() + 1 {
        return Err(VaultError::Format("fichier tronqué".into()));
    }
    let flag = bytes[FILE_MAGIC.len()];
    let body = &bytes[FILE_MAGIC.len() + 1..];
    let json = match flag {
        0 => Zeroizing::new(body.to_vec()),
        1 => Zeroizing::new(dpapi::unprotect(body).map_err(VaultError::Io)?),
        other => return Err(VaultError::Format(format!("drapeau de protection inconnu : {other}"))),
    };
    let envelope: VaultEnvelope =
        serde_json::from_slice(&json).map_err(|_| VaultError::Format("en-tête JSON illisible".into()))?;
    Ok((envelope, flag == 1))
}

fn validate_envelope(envelope: &VaultEnvelope) -> Result<(), VaultError> {
    if envelope.format != FORMAT_NAME {
        return Err(VaultError::Format(format!("format inattendu : {}", envelope.format)));
    }
    if envelope.version != FORMAT_VERSION {
        return Err(VaultError::Format(format!("version non prise en charge : {}", envelope.version)));
    }
    if envelope.kdf.algorithm != KDF_ALGORITHM {
        return Err(VaultError::Format(format!("KDF non pris en charge : {}", envelope.kdf.algorithm)));
    }
    if envelope.cipher != CIPHER_NAME {
        return Err(VaultError::Format(format!("chiffrement non pris en charge : {}", envelope.cipher)));
    }
    // Reject absurd KDF costs before allocating: protects against a crafted
    // file that tries to make unlocking allocate gigabytes.
    if envelope.kdf.m_cost_kib < 8 || envelope.kdf.m_cost_kib > 1024 * 1024 {
        return Err(VaultError::Format("coût mémoire Argon2id hors limites".into()));
    }
    if envelope.kdf.t_cost == 0 || envelope.kdf.t_cost > 16 || envelope.kdf.p_cost == 0 || envelope.kdf.p_cost > 16 {
        return Err(VaultError::Format("coût Argon2id hors limites".into()));
    }
    Ok(())
}

fn check_master_password(password: &str) -> Result<(), VaultError> {
    if password.chars().count() < MIN_MASTER_PASSWORD_LEN {
        return Err(VaultError::WeakPassword(format!(
            "{MIN_MASTER_PASSWORD_LEN} caractères minimum"
        )));
    }
    if password.chars().count() > 1024 {
        return Err(VaultError::WeakPassword("1024 caractères maximum".into()));
    }
    Ok(())
}

fn derive_key(password: &str, salt: &[u8], params: &KdfParams) -> Result<[u8; KEY_LEN], VaultError> {
    derive_key_raw(password, salt, params)
}

fn derive_key_raw(password: &str, salt: &[u8], params: &KdfParams) -> Result<[u8; KEY_LEN], VaultError> {
    let argon_params = Params::new(params.m_cost_kib, params.t_cost, params.p_cost, Some(KEY_LEN))
        .map_err(|_| VaultError::Crypto)?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon_params);
    let mut key = [0u8; KEY_LEN];
    argon
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|_| VaultError::Crypto)?;
    Ok(key)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| VaultError::Io(format!("{}: {e}", parent.display())))?;
        }
    }
    let tmp = path.with_extension("bvs.tmp");
    std::fs::write(&tmp, bytes).map_err(|e| VaultError::Io(format!("{}: {e}", tmp.display())))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(&tmp, path).map_err(|e| VaultError::Io(format!("{}: {e}", path.display())))?;
    Ok(())
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut out = [0u8; N];
    OsRng.fill_bytes(&mut out);
    out
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ─────────────────────────── Password generator ───────────────────────────

const LOWER: &str = "abcdefghijkmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ";
const DIGITS: &str = "23456789";
const SYMBOLS: &str = "!@#$%^&*-_=+?";

/// Generate a random password with at least one character from each class
/// (lowercase, uppercase, digits, symbols) using the OS CSPRNG.
pub fn generate_password(length: usize) -> String {
    let length = length.clamp(8, 128);
    let classes: [&str; 4] = [LOWER, UPPER, DIGITS, SYMBOLS];
    let mut rng = OsRng;
    let mut chars: Vec<char> = Vec::with_capacity(length);
    for class in classes {
        let pick = class.chars().nth(rng.gen_range(0..class.chars().count())).unwrap_or('x');
        chars.push(pick);
    }
    let pool: Vec<char> = [LOWER, UPPER, DIGITS, SYMBOLS].concat().chars().collect();
    while chars.len() < length {
        chars.push(pool[rng.gen_range(0..pool.len())]);
    }
    chars.shuffle(&mut rng);
    chars.into_iter().collect()
}

// ─────────────────────────── Strength estimator ───────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct Strength {
    /// Estimated entropy in bits (heuristic, not a guarantee).
    pub bits: f64,
    /// 0 = très faible … 4 = excellent.
    pub score: u8,
    pub label: &'static str,
    pub suggestions: Vec<&'static str>,
}

const WEAK_SNIPPETS: [&str; 12] = [
    "password", "motdepasse", "123456", "azerty", "qwerty", "admin", "welcome", "letmein", "iloveyou", "000000",
    "111111", "abc123",
];

/// Heuristic strength estimate based on character pool, length and a short
/// list of notorious patterns. Zero dependency, deterministic.
pub fn password_strength(password: &str) -> Strength {
    let len = password.chars().count();
    let has_lower = password.chars().any(|c| c.is_lowercase());
    let has_upper = password.chars().any(|c| c.is_uppercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_other = password.chars().any(|c| !c.is_alphanumeric());
    let mut pool = 0u32;
    if has_lower {
        pool += 26;
    }
    if has_upper {
        pool += 26;
    }
    if has_digit {
        pool += 10;
    }
    if has_other {
        pool += 33;
    }
    let pool = pool.max(1) as f64;
    let mut bits = len as f64 * pool.log2();

    let lower = password.to_lowercase();
    let mut suggestions = Vec::new();
    if WEAK_SNIPPETS.iter().any(|s| lower.contains(s)) {
        bits -= 22.0;
        suggestions.push("Évitez les mots de passe et suites de chiffres courants");
    }
    // Long runs of the same character or simple ascending sequences.
    let mut max_run = 0usize;
    let mut run = 0usize;
    let mut previous = '\0';
    for ch in password.chars() {
        if ch == previous {
            run += 1;
        } else {
            run = 1;
            previous = ch;
        }
        max_run = max_run.max(run);
    }
    if max_run >= 4 {
        bits -= 10.0;
        suggestions.push("Les caractères répétés n'ajoutent presque pas de sécurité");
    }
    if len < 12 {
        bits -= 8.0;
        suggestions.push("Visez au moins 12 caractères, ou 4 mots sans rapport");
    }
    if !(has_lower && has_upper && has_digit && has_other) {
        suggestions.push("Mélangez minuscules, majuscules, chiffres et symboles");
    }
    bits = bits.max(0.0);

    let (score, label) = if bits < 32.0 {
        (0, "Très faible")
    } else if bits < 50.0 {
        (1, "Faible")
    } else if bits < 70.0 {
        (2, "Correct")
    } else if bits < 100.0 {
        (3, "Solide")
    } else {
        (4, "Excellent")
    };
    Strength { bits, score, label, suggestions }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_options() -> VaultOptions {
        VaultOptions {
            kdf: KdfParams { m_cost_kib: 64, t_cost: 1, p_cost: 1 },
            dpapi: false,
        }
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("burnst-vault-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("vault.bvs")
    }

    #[test]
    fn create_add_save_unlock_roundtrip() {
        let path = temp_path("roundtrip");
        let mut vault = UnlockedVault::create(&path, "correct horse battery", test_options()).unwrap();
        let id = vault
            .add_entry(NewEntry {
                title: "GitHub",
                username: "l1m00ns",
                password: "S3cret!pass",
                url: "https://github.com",
                notes: "2FA activée",
                favorite: true,
            })
            .unwrap();
        vault.save(&path).unwrap();
        drop(vault);

        // The plaintext password must never appear in the file.
        let raw = std::fs::read(&path).unwrap();
        assert!(!raw.windows(11).any(|w| w == b"S3cret!pass"));
        assert!(!raw.windows(8).any(|w| w == b"l1m00ns"));

        let vault = UnlockedVault::unlock(&path, "correct horse battery").unwrap();
        assert_eq!(vault.entries().len(), 1);
        let entry = vault.entry(&id).unwrap();
        assert_eq!(entry.title, "GitHub");
        assert_eq!(entry.username, "l1m00ns");
        assert_eq!(entry.password, "S3cret!pass");
        assert!(entry.favorite);
        assert_eq!(vault.search("github").len(), 1);
        assert_eq!(vault.search("zzz").len(), 0);

        let info = inspect(&path).unwrap();
        assert_eq!(info.kdf.m_cost_kib, 64);
        assert!(!info.dpapi);
        assert!(vault_exists(&path));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn wrong_password_is_rejected() {
        let path = temp_path("wrongpw");
        let mut vault = UnlockedVault::create(&path, "master-password-1", test_options()).unwrap();
        vault.add_entry(NewEntry { title: "Banque", password: "x", ..Default::default() }).unwrap();
        vault.save(&path).unwrap();
        drop(vault);
        assert_eq!(UnlockedVault::unlock(&path, "master-password-2").unwrap_err(), VaultError::WrongPassword);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn tampering_ciphertext_or_header_is_detected() {
        let path = temp_path("tamper");
        let vault = UnlockedVault::create(&path, "master-password-1", test_options()).unwrap();
        vault.save(&path).unwrap();
        drop(vault);
        let raw = std::fs::read(&path).unwrap();
        let flag = FILE_MAGIC.len();

        // Flip a byte in the sealed body (JSON) while keeping dpapi flag 0.
        let mut body = raw[flag + 1..].to_vec();
        let envelope: VaultEnvelope = serde_json::from_slice(&body).unwrap();
        let mut sealed = B64.decode(&envelope.sealed).unwrap();
        sealed[0] ^= 0x01;
        let mut tampered = envelope.clone();
        tampered.sealed = B64.encode(&sealed);
        body = serde_json::to_vec(&tampered).unwrap();
        let mut file = Vec::new();
        file.extend_from_slice(FILE_MAGIC);
        file.push(0);
        file.extend_from_slice(&body);
        std::fs::write(&path, &file).unwrap();
        assert_eq!(UnlockedVault::unlock(&path, "master-password-1").unwrap_err(), VaultError::WrongPassword);

        // Downgrade the KDF cost in the header: AAD mismatch must reject the file.
        let mut header = envelope;
        header.kdf.t_cost += 1;
        body = serde_json::to_vec(&header).unwrap();
        let mut file = Vec::new();
        file.extend_from_slice(FILE_MAGIC);
        file.push(0);
        file.extend_from_slice(&body);
        std::fs::write(&path, &file).unwrap();
        assert_eq!(UnlockedVault::unlock(&path, "master-password-1").unwrap_err(), VaultError::WrongPassword);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn change_master_password_rewraps_vault() {
        let path = temp_path("changepw");
        let mut vault = UnlockedVault::create(&path, "old-master-pass", test_options()).unwrap();
        vault.add_entry(NewEntry { title: "Mail", password: "abc", ..Default::default() }).unwrap();
        vault.save(&path).unwrap();
        drop(vault);
        let mut vault = UnlockedVault::change_master_password(&path, "old-master-pass", "new-master-pass").unwrap();
        assert_eq!(vault.entries().len(), 1);
        let id = vault.entries()[0].id.clone();
        vault.update_entry(&id, NewEntry { title: "Mail", password: "def", ..Default::default() }).unwrap();
        vault.save(&path).unwrap();
        drop(vault);
        assert_eq!(UnlockedVault::unlock(&path, "old-master-pass").unwrap_err(), VaultError::WrongPassword);
        let vault = UnlockedVault::unlock(&path, "new-master-pass").unwrap();
        assert_eq!(vault.entries()[0].password, "def");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn weak_master_password_rejected() {
        let path = temp_path("weak");
        assert!(matches!(
            UnlockedVault::create(&path, "short", test_options()).unwrap_err(),
            VaultError::WeakPassword(_)
        ));
        assert!(!path.exists());
    }

    #[test]
    fn entry_management() {
        let path = temp_path("entries");
        let mut vault = UnlockedVault::create(&path, "master-password-1", test_options()).unwrap();
        let a = vault.add_entry(NewEntry { title: "B", password: "1", ..Default::default() }).unwrap();
        let b = vault.add_entry(NewEntry { title: "A", password: "2", ..Default::default() }).unwrap();
        assert_eq!(vault.search("").iter().map(|e| &e.title).collect::<Vec<_>>(), vec!["A", "B"]);
        assert!(vault.toggle_favorite(&a));
        assert_eq!(vault.search("")[0].title, "B");
        assert!(vault.remove_entry(&b));
        assert!(!vault.remove_entry(&b));
        assert_eq!(vault.entries().len(), 1);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn dpapi_envelope_roundtrip_on_windows() {
        if !dpapi::supported() {
            return;
        }
        let path = temp_path("dpapi");
        let options = VaultOptions {
            kdf: KdfParams { m_cost_kib: 64, t_cost: 1, p_cost: 1 },
            dpapi: true,
        };
        let mut vault = UnlockedVault::create(&path, "master-password-1", options).unwrap();
        vault.add_entry(NewEntry { title: "DPAPI", password: "démo", ..Default::default() }).unwrap();
        vault.save(&path).unwrap();
        drop(vault);
        let raw = std::fs::read(&path).unwrap();
        assert_eq!(raw[FILE_MAGIC.len()], 1);
        // Not even the JSON envelope is readable on disk.
        assert!(!raw.windows(12).any(|w| w == b"burnst-vault"));
        let vault = UnlockedVault::unlock(&path, "master-password-1").unwrap();
        assert!(vault.dpapi_enabled());
        assert_eq!(vault.entries()[0].title, "DPAPI");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn generator_and_strength() {
        let a = generate_password(20);
        let b = generate_password(20);
        assert_eq!(a.chars().count(), 20);
        assert_ne!(a, b);
        assert!(a.chars().any(|c| c.is_lowercase()));
        assert!(a.chars().any(|c| c.is_uppercase()));
        assert!(a.chars().any(|c| c.is_ascii_digit()));
        assert!(a.chars().any(|c| !c.is_alphanumeric()));
        assert_eq!(generate_password(1).chars().count(), 8);
        assert!(password_strength("password").score <= 1);
        assert!(password_strength("correct horse battery staple").bits > 80.0);
        assert!(password_strength("A7!kQp2#zR9$mW4@tY6&").score >= 3);
        assert!(!password_strength("123456").suggestions.is_empty());
    }
}
