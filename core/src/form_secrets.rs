//! Shared key store for Form apps (CONTRACTS.md C5, rules a to f), the Rust port of
//! `form_secrets.py`, function for function.
//!
//! Order: the OS keychain through keyring; only when no keychain answers, an AES-GCM sealed
//! file in the data folder whose key file lives in the user config folder. On Android the
//! caller passes the unwrapped data key and no key file is written. Values are never logged
//! and the process environment is never changed.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};

const MAGIC: &[u8] = b"FSS1";
const NONCE: usize = 12;
const KEY_BYTES: usize = 32;
const FILE_NAME: &str = "secrets.sealed";
const KEY_NAME: &str = "secrets.key";
const KNOWN_NAME: &str = "keys.json";
const INDEX: &str = ".names";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretsError(pub String);

impl std::fmt::Display for SecretsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SecretsError {}

type Result<T> = std::result::Result<T, SecretsError>;

fn fail<T>(text: impl Into<String>) -> Result<T> {
    Err(SecretsError(text.into()))
}

fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_default()
}

pub fn config_dir(app_id: &str) -> PathBuf {
    if cfg!(target_os = "windows") {
        let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| home().join("AppData").join("Roaming"));
        return base.join(format!("{app_id}-keys"));
    }
    if cfg!(target_os = "macos") {
        return home().join("Library").join("Application Support").join(format!("{app_id}-keys"));
    }
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config"));
    base.join(app_id)
}

fn check_name(name: &str) -> Result<&str> {
    if name.is_empty() || name.starts_with('.') || name.chars().any(|c| (c as u32) < 32) {
        return fail("a secret name must be a non-empty string without control characters, not starting with a dot");
    }
    Ok(name)
}

fn kind<E: std::fmt::Debug>(err: &E) -> String {
    let text = format!("{err:?}");
    text.split(['(', ' ', '{']).next().unwrap_or("Error").to_string()
}

#[cfg(not(target_os = "android"))]
mod chain {
    pub struct Keychain;

    pub enum Miss {
        Absent,
        Failed(String),
    }

    fn entry(service: &str, name: &str) -> Result<keyring::Entry, Miss> {
        keyring::Entry::new(service, name).map_err(|e| Miss::Failed(super::kind(&e)))
    }

    impl Keychain {
        pub fn backend(&self) -> &'static str {
            if cfg!(target_os = "macos") {
                "Keyring"
            } else if cfg!(target_os = "windows") {
                "WinVaultKeyring"
            } else {
                "SecretServiceKeyring"
            }
        }

        pub fn get(&self, service: &str, name: &str) -> Result<Option<String>, Miss> {
            match entry(service, name)?.get_password() {
                Ok(value) => Ok(Some(value)),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(e) => Err(Miss::Failed(super::kind(&e))),
            }
        }

        pub fn set(&self, service: &str, name: &str, value: &str) -> Result<(), Miss> {
            entry(service, name)?.set_password(value).map_err(|e| Miss::Failed(super::kind(&e)))
        }

        pub fn delete(&self, service: &str, name: &str) -> Result<(), Miss> {
            match entry(service, name)?.delete_credential() {
                Ok(()) => Ok(()),
                Err(keyring::Error::NoEntry) => Err(Miss::Absent),
                Err(e) => Err(Miss::Failed(super::kind(&e))),
            }
        }
    }

    pub fn find() -> Option<Keychain> {
        if cfg!(any(target_os = "macos", target_os = "windows", target_os = "linux", target_os = "freebsd", target_os = "openbsd")) {
            Some(Keychain)
        } else {
            None
        }
    }
}

#[cfg(target_os = "android")]
mod chain {
    pub struct Keychain;

    pub enum Miss {
        Absent,
        Failed(String),
    }

    impl Keychain {
        pub fn backend(&self) -> &'static str {
            "none"
        }
        pub fn get(&self, _service: &str, _name: &str) -> Result<Option<String>, Miss> {
            Err(Miss::Failed("NoKeychain".into()))
        }
        pub fn set(&self, _service: &str, _name: &str, _value: &str) -> Result<(), Miss> {
            Err(Miss::Failed("NoKeychain".into()))
        }
        pub fn delete(&self, _service: &str, _name: &str) -> Result<(), Miss> {
            Err(Miss::Absent)
        }
    }

    pub fn find() -> Option<Keychain> {
        None
    }
}

use chain::{Keychain, Miss};

fn miss_kind(m: Miss) -> String {
    match m {
        Miss::Absent => "NoEntry".into(),
        Miss::Failed(k) => k,
    }
}

fn random(len: usize) -> Result<Vec<u8>> {
    let mut out = vec![0u8; len];
    getrandom::getrandom(&mut out).map_err(|_| SecretsError("the system gave no random bytes".into()))?;
    Ok(out)
}

#[cfg(unix)]
fn private_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
}

#[cfg(not(unix))]
fn private_mode(_path: &Path, _mode: u32) {}

fn open_private(path: &Path, exclusive: bool) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true);
    if exclusive {
        options.create_new(true);
    } else {
        options.create(true).truncate(true);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

fn write_private(path: &Path, data: &[u8], exclusive: bool) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
        private_mode(parent, 0o700);
    }
    if exclusive {
        let mut f = open_private(path, true)?;
        f.write_all(data)?;
        f.flush()?;
        f.sync_all()?;
        return Ok(());
    }
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let thread = format!("{:?}", std::thread::current().id()).chars().filter(char::is_ascii_digit).collect::<String>();
    let tmp = path.with_file_name(format!(".{name}.{}.{thread}.tmp", std::process::id()));
    let written = (|| {
        let mut f = open_private(&tmp, false)?;
        f.write_all(data)?;
        f.flush()?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    private_mode(path, 0o600);
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Keychain,
    File,
    Android,
}

struct Inner {
    mode: Option<Mode>,
    kr: Option<Keychain>,
    held: BTreeMap<String, String>,
}

pub struct Store {
    pub app_id: String,
    pub data_dir: PathBuf,
    pub file: PathBuf,
    pub key_file: Option<PathBuf>,
    aad: Vec<u8>,
    android: Option<[u8; KEY_BYTES]>,
    inner: Mutex<Inner>,
}

fn same_folder(a: &Path, b: &Path) -> bool {
    let resolved = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    resolved(a) == resolved(b)
}

impl Store {
    pub fn new(app_id: &str, data_dir: &Path, android_key: Option<&[u8]>, key_dir: Option<&Path>) -> Result<Store> {
        if app_id.is_empty() || app_id.chars().any(|c| matches!(c, '/' | '\\' | ':')) {
            return fail("the app id must be a plain non-empty name");
        }
        let mut store = Store {
            app_id: app_id.to_string(),
            data_dir: data_dir.to_path_buf(),
            file: data_dir.join(FILE_NAME),
            key_file: None,
            aad: [b"form-secrets:".as_slice(), app_id.as_bytes()].concat(),
            android: None,
            inner: Mutex::new(Inner { mode: None, kr: None, held: BTreeMap::new() }),
        };
        if let Some(raw) = android_key {
            if raw.len() != KEY_BYTES {
                return fail("the Android data key must be 32 bytes");
            }
            let mut key = [0u8; KEY_BYTES];
            key.copy_from_slice(raw);
            store.android = Some(key);
            store.inner.get_mut().unwrap().mode = Some(Mode::Android);
            return Ok(store);
        }
        let key_file = key_dir.map(Path::to_path_buf).unwrap_or_else(|| config_dir(app_id)).join(KEY_NAME);
        if key_file.parent().is_some_and(|p| same_folder(p, data_dir)) {
            return fail("the key folder and the data folder are the same; the key must live apart from the sealed file");
        }
        store.key_file = Some(key_file);
        Ok(store)
    }

    fn mode_of(&self, inner: &mut Inner) -> Mode {
        if let Some(mode) = inner.mode {
            return mode;
        }
        let mut kr = chain::find();
        if let Some(found) = &kr {
            if found.get(&self.app_id, INDEX).is_err() {
                kr = None;
            }
        }
        let mode = if kr.is_some() { Mode::Keychain } else { Mode::File };
        inner.kr = kr;
        inner.mode = Some(mode);
        mode
    }

    pub fn mode(&self) -> Mode {
        let mut inner = self.inner.lock().unwrap();
        self.mode_of(&mut inner)
    }

    pub fn where_(&self) -> serde_json::Value {
        let mut inner = self.inner.lock().unwrap();
        match self.mode_of(&mut inner) {
            Mode::Keychain => serde_json::json!({ "store": "system", "backend": inner.kr.as_ref().map(Keychain::backend).unwrap_or("keychain") }),
            Mode::Android => serde_json::json!({ "store": "file", "backend": "encrypted file, its key in the Android Keystore" }),
            Mode::File => serde_json::json!({ "store": "file", "backend": "encrypted file readable only by you, its key in the user config folder" }),
        }
    }

    fn key_path(&self) -> &Path {
        self.key_file.as_deref().unwrap_or(Path::new(""))
    }

    fn key(&self, create: bool) -> Result<Option<[u8; KEY_BYTES]>> {
        if let Some(key) = self.android {
            return Ok(Some(key));
        }
        let key_file = self.key_path();
        let raw = match std::fs::read(key_file) {
            Ok(raw) => raw,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if !create {
                    return Ok(None);
                }
                if self.file.exists() {
                    return fail(format!(
                        "the key file {} is missing, so the sealed secrets in {} cannot be opened; restore the key file or remove the sealed file to start over",
                        key_file.display(),
                        self.file.display()
                    ));
                }
                let fresh = random(KEY_BYTES)?;
                match write_private(key_file, &fresh, true) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(e) => return fail(format!("the key file {} cannot be written ({})", key_file.display(), kind(&e.kind()))),
                }
                return self.key(false);
            }
            Err(e) => return fail(format!("the key file {} cannot be read ({})", key_file.display(), kind(&e.kind()))),
        };
        if raw.len() != KEY_BYTES {
            return fail(format!("the key file {} is not a 32-byte key; it was left as it is", key_file.display()));
        }
        let mut key = [0u8; KEY_BYTES];
        key.copy_from_slice(&raw);
        Ok(Some(key))
    }

    fn read_map(&self) -> Result<BTreeMap<String, String>> {
        let blob = match std::fs::read(&self.file) {
            Ok(blob) => blob,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(e) => return fail(format!("the sealed file {} cannot be read ({})", self.file.display(), kind(&e.kind()))),
        };
        let Some(key) = self.key(false)? else {
            return fail(format!("the key file {} is missing, so the sealed secrets in {} cannot be opened", self.key_path().display(), self.file.display()));
        };
        if blob.len() < MAGIC.len() + NONCE + 16 || !blob.starts_with(MAGIC) {
            return fail(format!("the sealed file {} is damaged", self.file.display()));
        }
        let body = &blob[MAGIC.len()..];
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| SecretsError("the data key is not a 32-byte key".into()))?;
        let plain = cipher
            .decrypt(Nonce::from_slice(&body[..NONCE]), Payload { msg: &body[NONCE..], aad: &self.aad })
            .map_err(|_| SecretsError(format!("the sealed file {} does not open with its key; nothing was changed", self.file.display())))?;
        serde_json::from_slice::<BTreeMap<String, String>>(&plain).map_err(|_| SecretsError(format!("the sealed file {} opened but holds no valid map", self.file.display())))
    }

    fn write_map(&self, values: &BTreeMap<String, String>) -> Result<()> {
        let key = self.key(true)?.ok_or_else(|| SecretsError(format!("the key file {} cannot be made", self.key_path().display())))?;
        let nonce = random(NONCE)?;
        let plain = serde_json::to_vec(values).map_err(|_| SecretsError("the secrets could not be written as a map".into()))?;
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| SecretsError("the data key is not a 32-byte key".into()))?;
        let sealed = cipher.encrypt(Nonce::from_slice(&nonce), Payload { msg: &plain, aad: &self.aad }).map_err(|_| SecretsError("the secrets could not be sealed".into()))?;
        let blob = [MAGIC, &nonce, &sealed].concat();
        write_private(&self.file, &blob, false).map_err(|e| SecretsError(format!("the sealed file {} cannot be written ({})", self.file.display(), kind(&e.kind()))))
    }

    fn file_change(&self, name: &str, value: Option<&str>) -> Result<()> {
        let mut values = self.read_map()?;
        match value {
            None => {
                if values.remove(name).is_none() {
                    return Ok(());
                }
            }
            Some(v) => {
                values.insert(name.to_string(), v.to_string());
            }
        }
        self.write_map(&values)
    }

    fn index(&self, kr: &Keychain) -> Result<Vec<String>> {
        let raw = kr.get(&self.app_id, INDEX).map_err(|m| SecretsError(format!("the system keychain did not answer ({})", miss_kind(m))))?;
        let found: Vec<String> = raw.and_then(|r| serde_json::from_str::<serde_json::Value>(&r).ok()).and_then(|v| v.as_array().cloned()).unwrap_or_default().into_iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
        let mut names: Vec<String> = found.into_iter().collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        names.sort();
        Ok(names)
    }

    fn index_put(&self, kr: &Keychain, names: Vec<String>) -> std::result::Result<(), Miss> {
        let set: std::collections::BTreeSet<String> = names.into_iter().collect();
        let list: Vec<String> = set.into_iter().collect();
        kr.set(&self.app_id, INDEX, &serde_json::to_string(&list).unwrap_or_else(|_| "[]".into()))
    }

    fn keychain_set(&self, kr: &Keychain, name: &str, value: &str) -> Result<()> {
        let refused = |m: Miss| SecretsError(format!("the system keychain refused {name:?} ({})", miss_kind(m)));
        kr.set(&self.app_id, name, value).map_err(refused)?;
        if kr.get(&self.app_id, name).map_err(refused)?.as_deref() != Some(value) {
            return fail(format!("the system keychain did not keep {name:?}"));
        }
        let known = self.index(kr)?;
        if !known.iter().any(|n| n == name) {
            let mut next = known;
            next.push(name.to_string());
            self.index_put(kr, next).map_err(refused)?;
        }
        Ok(())
    }

    /// The saved names, each with the last four characters of its value ("" until it is first read). Only the
    /// first call on a machine without the list asks the store for its names.
    pub fn known(&self) -> Result<BTreeMap<String, String>> {
        let kept = std::fs::read(self.data_dir.join(KNOWN_NAME)).ok().and_then(|raw| serde_json::from_slice::<BTreeMap<String, serde_json::Value>>(&raw).ok());
        if let Some(map) = kept {
            return Ok(map.into_iter().map(|(name, v)| (name, v["last4"].as_str().unwrap_or_default().to_string())).collect());
        }
        let map: BTreeMap<String, String> = self.names()?.into_iter().map(|name| (name, String::new())).collect();
        self.known_put(&map);
        Ok(map)
    }

    fn known_put(&self, map: &BTreeMap<String, String>) {
        let out: BTreeMap<&String, serde_json::Value> = map.iter().map(|(name, last4)| (name, serde_json::json!({ "last4": last4 }))).collect();
        let _ = write_private(&self.data_dir.join(KNOWN_NAME), &serde_json::to_vec_pretty(&out).unwrap_or_default(), false);
    }

    fn note(&self, name: &str, value: Option<&str>) {
        let Ok(mut map) = self.known() else { return };
        let ends = value.map(|v| if v.chars().count() < 12 { String::new() } else { v.chars().skip(v.chars().count() - 4).collect() });
        if map.get(name) == ends.as_ref() {
            return;
        }
        match ends {
            Some(ends) => map.insert(name.to_string(), ends),
            None => map.remove(name),
        };
        self.known_put(&map);
    }

    pub fn get(&self, name: &str) -> Result<Option<String>> {
        check_name(name)?;
        if let Some(value) = self.inner.lock().unwrap().held.get(name) {
            return Ok(Some(value.clone()));
        }
        let value = self.fetch(name)?;
        if let Some(v) = &value {
            self.inner.lock().unwrap().held.insert(name.to_string(), v.clone());
        }
        self.note(name, value.as_deref());
        Ok(value)
    }

    pub fn set(&self, name: &str, value: &str) -> Result<()> {
        check_name(name)?;
        self.inner.lock().unwrap().held.remove(name);
        self.keep(name, value)?;
        self.inner.lock().unwrap().held.insert(name.to_string(), value.to_string());
        self.note(name, Some(value));
        Ok(())
    }

    pub fn delete(&self, name: &str) -> Result<()> {
        check_name(name)?;
        self.inner.lock().unwrap().held.remove(name);
        self.drop_from_store(name)?;
        self.note(name, None);
        Ok(())
    }

    fn fetch(&self, name: &str) -> Result<Option<String>> {
        let mut inner = self.inner.lock().unwrap();
        if self.mode_of(&mut inner) != Mode::Keychain {
            return Ok(self.read_map()?.get(name).cloned());
        }
        let kr = inner.kr.as_ref().expect("keychain mode has a keychain");
        let value = kr.get(&self.app_id, name).map_err(|m| SecretsError(format!("the system keychain did not answer for {name:?} ({})", miss_kind(m))))?;
        if value.is_some() {
            return Ok(value);
        }
        if !self.file.exists() {
            return Ok(None);
        }
        let value = self.read_map()?.get(name).cloned();
        if let Some(v) = &value {
            self.keychain_set(kr, name, v)?;
            self.file_change(name, None)?;
        }
        Ok(value)
    }

    fn keep(&self, name: &str, value: &str) -> Result<()> {
        let mut inner = self.inner.lock().unwrap();
        if self.mode_of(&mut inner) == Mode::Keychain {
            let kr = inner.kr.as_ref().expect("keychain mode has a keychain");
            self.keychain_set(kr, name, value)?;
            if self.file.exists() {
                self.file_change(name, None)?;
            }
            Ok(())
        } else {
            self.file_change(name, Some(value))
        }
    }

    fn drop_from_store(&self, name: &str) -> Result<()> {
        let mut inner = self.inner.lock().unwrap();
        if self.mode_of(&mut inner) == Mode::Keychain {
            let kr = inner.kr.as_ref().expect("keychain mode has a keychain");
            let refused = |m: Miss| SecretsError(format!("the system keychain refused to delete {name:?} ({})", miss_kind(m)));
            match kr.delete(&self.app_id, name) {
                Ok(()) | Err(Miss::Absent) => {}
                Err(m) => return Err(refused(m)),
            }
            let known = self.index(kr)?;
            if known.iter().any(|n| n == name) {
                self.index_put(kr, known.into_iter().filter(|n| n != name).collect()).map_err(refused)?;
            }
            if !self.file.exists() {
                return Ok(());
            }
        }
        self.file_change(name, None)
    }

    pub fn names(&self) -> Result<Vec<String>> {
        let mut inner = self.inner.lock().unwrap();
        if self.mode_of(&mut inner) != Mode::Keychain {
            return Ok(self.read_map()?.into_keys().collect());
        }
        let kr = inner.kr.as_ref().expect("keychain mode has a keychain");
        let mut found: std::collections::BTreeSet<String> = self.index(kr)?.into_iter().collect();
        if self.file.exists() {
            found.extend(self.read_map()?.into_keys());
        }
        Ok(found.into_iter().collect())
    }

    /// Seal a legacy plain value. Returns the stored value; the caller removes its plain copy
    /// only after this returns without an error.
    pub fn migrate_plain(&self, name: &str, value: &str) -> Result<Option<String>> {
        check_name(name)?;
        if value.is_empty() {
            return Ok(None);
        }
        if let Some(kept) = self.get(name)? {
            return Ok(Some(kept));
        }
        self.set(name, value)?;
        if self.fetch(name)?.as_deref() != Some(value) {
            return fail(format!("{name:?} could not be sealed; keep the plain copy"));
        }
        Ok(Some(value.to_string()))
    }
}

static CURRENT: Mutex<Option<Arc<Store>>> = Mutex::new(None);

pub fn configure(app_id: &str, data_dir: &Path, android_key: Option<&[u8]>, key_dir: Option<&Path>) -> Result<Arc<Store>> {
    let store = Arc::new(Store::new(app_id, data_dir, android_key, key_dir)?);
    *CURRENT.lock().unwrap() = Some(store.clone());
    Ok(store)
}

pub fn configured() -> bool {
    CURRENT.lock().unwrap().is_some()
}

pub fn store() -> Result<Arc<Store>> {
    CURRENT.lock().unwrap().clone().ok_or_else(|| SecretsError("form_secrets::configure() was not called".into()))
}

pub fn get(name: &str) -> Result<Option<String>> {
    store()?.get(name)
}

pub fn set(name: &str, value: &str) -> Result<()> {
    store()?.set(name, value)
}

pub fn delete(name: &str) -> Result<()> {
    store()?.delete(name)
}

pub fn known() -> Result<BTreeMap<String, String>> {
    store()?.known()
}

pub fn names() -> Result<Vec<String>> {
    store()?.names()
}

pub fn migrate_plain(name: &str, value: &str) -> Result<Option<String>> {
    store()?.migrate_plain(name, value)
}

pub fn where_() -> Result<serde_json::Value> {
    Ok(store()?.where_())
}
