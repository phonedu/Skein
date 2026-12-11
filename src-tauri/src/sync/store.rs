//! Where the built-in sync keeps what it needs between runs: connections
//! shared by vaults (secrets in an owner-only file), each vault's binding
//! to a connection and prefix, the local base, and the last run's outcome.
//! Nothing here is remote data or a log of file contents.

use crate::app_dirs::AppDirs;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::Manager;
use textus_sync::chunk::hash_hex;
use textus_sync::kodo;
use textus_sync::path::relative_path;
use textus_sync::protocol::{Base, KEEP_DAYS};
use textus_sync::SyncError;
use uuid::Uuid;

const STORE_VERSION: u32 = 3;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    /// The connection this vault binds to; empty means "make one for this
    /// folder" (what a fresh setup does).
    #[serde(default)]
    pub connection_id: String,
    pub provider: String,
    pub endpoint: String,
    #[serde(default)]
    pub bucket: String,
    /// This vault's effective remote prefix.
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub path_style: bool,
    /// `standard` (If-None-Match), `oss` (x-oss-forbid-overwrite), or
    /// `kodo` (a native upload token with insertOnly).
    #[serde(default = "s3_flavor")]
    pub s3_flavor: String,
    #[serde(default = "keep")]
    pub keep_days: u32,
    /// Whether this device chose the keep setting (only then does it
    /// replace the folder's). Set when the value changes or on request.
    #[serde(default)]
    pub keep_chosen: bool,
    /// Whether this vault's repository is end-to-end encrypted.
    #[serde(default)]
    pub encrypted: bool,
    /// The local vault identity; secrets are keyed by it, so a moved
    /// folder keeps its password.
    #[serde(default)]
    pub vault_id: String,
}

fn keep() -> u32 {
    90
}

fn s3_flavor() -> String {
    "standard".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Credentials {
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub access_key: String,
    #[serde(default)]
    pub secret_key: String,
    /// Per-vault encryption password; never stored with the connection.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sync_password: String,
}

impl Credentials {
    fn merge(&self, old: &Credentials) -> Credentials {
        Credentials {
            username: if self.username.is_empty() {
                old.username.clone()
            } else {
                self.username.clone()
            },
            password: if self.password.is_empty() {
                old.password.clone()
            } else {
                self.password.clone()
            },
            access_key: if self.access_key.is_empty() {
                old.access_key.clone()
            } else {
                self.access_key.clone()
            },
            secret_key: if self.secret_key.is_empty() {
                old.secret_key.clone()
            } else {
                self.secret_key.clone()
            },
            sync_password: String::new(),
        }
    }

    pub fn has_for(&self, provider: &str) -> bool {
        if provider == "s3" {
            !self.access_key.is_empty() && !self.secret_key.is_empty()
        } else {
            // WebDAV servers may take an empty password.
            !self.username.is_empty()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Connection {
    id: String,
    provider: String,
    endpoint: String,
    #[serde(default)]
    bucket: String,
    /// The base under which a new vault of this connection gets its own
    /// sub-repository.
    #[serde(default)]
    prefix: String,
    #[serde(default)]
    region: String,
    #[serde(default)]
    path_style: bool,
    #[serde(default = "s3_flavor")]
    s3_flavor: String,
}

/// Kodo keeps no address field: its region decides the S3 endpoint, and
/// only the regions Qiniu publishes (each with an upload host) are valid.
/// Every other provider keeps the address the user typed.
fn normalize_connection(connection: &mut Connection) -> Result<(), String> {
    if connection.provider != "s3" || connection.s3_flavor != "kodo" {
        return Ok(());
    }
    let region = connection.region.trim().to_ascii_lowercase();
    if region.is_empty() {
        return Err(SyncError::new("regionRequired").to_string());
    }
    if kodo::upload_host(&region).is_none() {
        return Err(SyncError::new("unsupportedRegion").to_string());
    }
    connection.region = region;
    connection.endpoint = kodo::s3_endpoint(&connection.region);
    connection.path_style = true;
    Ok(())
}

/// One repository this vault writes to. A vault keeps one backend per
/// connection, each with its own prefix, repository id, local base, last
/// run and encryption descriptor pin; only the active one syncs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackendState {
    prefix: String,
    /// The remote repository this backend writes to; a prefix change makes
    /// a new one, and the local base and last run are named after it.
    #[serde(default)]
    repository_id: String,
    #[serde(default)]
    encrypted: bool,
    /// The encryption descriptor fingerprint last seen on this repository.
    /// Each backend is its own remote, so this cannot be shared between
    /// them; a different value means the remote was re-encrypted.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pin: String,
}

impl BackendState {
    fn new(prefix: String, encrypted: bool) -> Self {
        Self {
            prefix,
            repository_id: Uuid::new_v4().simple().to_string(),
            encrypted,
            pin: String::new(),
        }
    }

    fn has_repository(&self) -> bool {
        !self.repository_id.is_empty()
    }
}

/// A vault and every backend it has bound. `active` names the connection
/// whose backend syncs now; switching changes only this field.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VaultState {
    root: String,
    #[serde(default)]
    vault_id: String,
    #[serde(default = "keep")]
    keep_days: u32,
    #[serde(default)]
    keep_chosen: bool,
    active: String,
    backends: BTreeMap<String, BackendState>,
}

impl VaultState {
    fn active_backend(&self) -> Option<&BackendState> {
        self.backends.get(&self.active)
    }
}

/// The v2 shape: one binding per vault. Read once, then rewritten as a
/// `VaultState` with a single backend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyBinding {
    root: String,
    connection_id: String,
    prefix: String,
    #[serde(default)]
    vault_id: String,
    #[serde(default)]
    repository_id: String,
    #[serde(default = "keep")]
    keep_days: u32,
    #[serde(default)]
    keep_chosen: bool,
    #[serde(default)]
    encrypted: bool,
}

impl LegacyBinding {
    fn into_state(self) -> VaultState {
        let backend = BackendState {
            prefix: self.prefix,
            repository_id: self.repository_id,
            encrypted: self.encrypted,
            pin: String::new(),
        };
        VaultState {
            root: self.root,
            vault_id: self.vault_id,
            keep_days: self.keep_days,
            keep_chosen: self.keep_chosen,
            active: self.connection_id.clone(),
            backends: BTreeMap::from([(self.connection_id, backend)]),
        }
    }
}

/// A vault as read from disk: the current multi-backend shape, or the
/// single-binding shape it grew out of. The two are told apart by their
/// required fields, so an old file is never half-read as a new one.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
enum VaultEntry {
    State(VaultState),
    Legacy(LegacyBinding),
}

impl VaultEntry {
    fn into_state(self) -> VaultState {
        match self {
            VaultEntry::State(state) => state,
            VaultEntry::Legacy(binding) => binding.into_state(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoreFileRead {
    version: u32,
    #[serde(default)]
    connections: BTreeMap<String, Connection>,
    #[serde(default)]
    vaults: BTreeMap<String, VaultEntry>,
}

impl StoreFileRead {
    /// The file as the current version sees it: every old single-binding
    /// vault becomes one with a single backend, and the next save writes
    /// that shape back. `version` is required only so the older map-shaped
    /// file is not mistaken for this one.
    fn normalize(self) -> StoreFile {
        let _ = self.version;
        StoreFile {
            version: STORE_VERSION,
            connections: self.connections,
            vaults: self
                .vaults
                .into_iter()
                .map(|(key, entry)| (key, entry.into_state()))
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoreFile {
    version: u32,
    #[serde(default)]
    connections: BTreeMap<String, Connection>,
    #[serde(default)]
    vaults: BTreeMap<String, VaultState>,
}

impl StoreFile {
    fn empty() -> Self {
        Self {
            version: STORE_VERSION,
            connections: BTreeMap::new(),
            vaults: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SecretFile {
    version: u32,
    #[serde(default)]
    connections: BTreeMap<String, Credentials>,
    /// Password and descriptor pin, per local vault identity.
    #[serde(default)]
    vaults: BTreeMap<String, VaultSecret>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultSecret {
    #[serde(default)]
    pub sync_password: String,
    #[serde(default)]
    pub pin: String,
}

impl SecretFile {
    fn empty() -> Self {
        Self {
            version: STORE_VERSION,
            connections: BTreeMap::new(),
            vaults: BTreeMap::new(),
        }
    }
}

// The pre-multi-vault files: a map from a folder's hash to its own config,
// and the same key to its credentials. Read once, then rewritten in the
// connection/binding shape on the next save.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyStored {
    root: String,
    config: Config,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct LegacyConfigs(BTreeMap<String, LegacyStored>);

#[derive(Debug, Default, Serialize, Deserialize)]
struct LegacySecrets(BTreeMap<String, Credentials>);

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum AnyStore {
    Current(StoreFileRead),
    Legacy(LegacyConfigs),
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum AnySecrets {
    Current(SecretFile),
    Legacy(LegacySecrets),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastRun {
    pub at: String,
    pub result: Option<textus_sync::SyncResult>,
    pub error: Option<String>,
}

static WRITING: Mutex<()> = Mutex::new(());

struct StorePaths {
    config: PathBuf,
    secrets: PathBuf,
    data: PathBuf,
}

impl StorePaths {
    /// A vault's old, folder-keyed base: still read when an identity or
    /// repository id is missing, and renamed on the next save.
    fn base(&self, root: &Path) -> PathBuf {
        self.data.join(format!("base-{}.json", root_key(root)))
    }

    /// The active backend's base. A vault with an identity and repository
    /// keeps it when its folder moves; older bindings fall back to the
    /// folder's key until their next save.
    fn base_for(&self, root: &Path, vault: Option<&VaultState>) -> PathBuf {
        match vault.and_then(|vault| vault.active_backend().map(|backend| (vault, backend))) {
            Some((vault, backend)) => self.base_for_backend(root, vault, backend),
            None => self.base(root),
        }
    }

    fn base_for_backend(&self, root: &Path, vault: &VaultState, backend: &BackendState) -> PathBuf {
        if !vault.vault_id.is_empty() && backend.has_repository() {
            self.data.join(format!(
                "base-{}-{}.json",
                vault.vault_id, backend.repository_id
            ))
        } else {
            self.base(root)
        }
    }

    /// The old folder-keyed last run, kept for files written before each
    /// backend had its own.
    fn last(&self, root: &Path) -> PathBuf {
        self.data.join(format!("last-{}.json", root_key(root)))
    }

    fn last_for(&self, root: &Path, vault: Option<&VaultState>) -> PathBuf {
        match vault.and_then(|vault| vault.active_backend().map(|backend| (vault, backend))) {
            Some((vault, backend)) => self.last_for_backend(root, vault, backend),
            None => self.last(root),
        }
    }

    fn last_for_backend(&self, root: &Path, vault: &VaultState, backend: &BackendState) -> PathBuf {
        if !vault.vault_id.is_empty() && backend.has_repository() {
            self.data.join(format!(
                "last-{}-{}.json",
                vault.vault_id, backend.repository_id
            ))
        } else {
            self.last(root)
        }
    }
}

fn store_paths(app: &tauri::AppHandle) -> Result<StorePaths, String> {
    let config = app.path().own_config_dir().map_err(|e| e.to_string())?;
    let data = app
        .path()
        .own_data_dir()
        .map_err(|e| e.to_string())?
        .join("sync");
    std::fs::create_dir_all(&data).map_err(|e| e.to_string())?;
    Ok(StorePaths {
        config: config.join("sync.json"),
        secrets: config.join("sync_secrets.json"),
        data,
    })
}

fn root_key(root: &Path) -> String {
    hash_hex(root.to_string_lossy().as_bytes())
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(crate::json_file::parse_or_set_aside(path, &bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

fn read_state(paths: &StorePaths) -> Result<(StoreFile, SecretFile), String> {
    let store = read_json::<AnyStore>(&paths.config)?;
    let secrets = read_json::<AnySecrets>(&paths.secrets)?;
    let (store, mut secrets) = match (store, secrets) {
        (Some(AnyStore::Current(store)), Some(AnySecrets::Current(secrets))) => {
            (store.normalize(), secrets)
        }
        (Some(AnyStore::Current(store)), Some(AnySecrets::Legacy(secrets))) => (
            store.normalize(),
            SecretFile {
                version: STORE_VERSION,
                connections: secrets.0,
                vaults: BTreeMap::new(),
            },
        ),
        (Some(AnyStore::Current(store)), None) => (store.normalize(), SecretFile::empty()),
        (Some(AnyStore::Legacy(store)), secrets) => {
            let legacy_secrets = match secrets {
                Some(AnySecrets::Legacy(secrets)) => secrets,
                _ => LegacySecrets::default(),
            };
            migrate(store, legacy_secrets)
        }
        (None, Some(AnySecrets::Current(secrets))) => (StoreFile::empty(), secrets),
        (None, Some(AnySecrets::Legacy(secrets))) => (
            StoreFile::empty(),
            SecretFile {
                version: STORE_VERSION,
                connections: secrets.0,
                vaults: BTreeMap::new(),
            },
        ),
        (None, None) => (StoreFile::empty(), SecretFile::empty()),
    };
    // The keychain, when there is one, holds what the file left out.
    for (id, credentials) in secrets.connections.iter_mut() {
        if let Some(stored) = super::secrets::load_connection(id) {
            *credentials = stored;
        }
    }
    for (id, secret) in secrets.vaults.iter_mut() {
        if let Some(stored) = super::secrets::load_vault(id) {
            *secret = stored;
        }
    }
    // Before backends had their own descriptor pin, the vault had one. It
    // belongs to whichever backend was active; the store is authoritative
    // once a file is written in the new shape.
    let mut store = store;
    for vault in store.vaults.values_mut() {
        let Some(secret) = secrets.vaults.get_mut(&vault.vault_id) else {
            continue;
        };
        if secret.pin.is_empty() {
            continue;
        }
        let pin = std::mem::take(&mut secret.pin);
        if let Some(backend) = vault.backends.get_mut(&vault.active) {
            if backend.pin.is_empty() {
                backend.pin = pin;
            }
        }
    }
    Ok((store, secrets))
}

fn write_state(paths: &StorePaths, store: &StoreFile, secrets: &SecretFile) -> Result<(), String> {
    crate::json_file::save_pretty(&paths.config, store).map_err(|e| e.to_string())?;
    // What the keychain takes leaves the file; what it refuses stays, so a
    // machine without one keeps working as before.
    let mut on_disk = secrets.clone();
    for (id, credentials) in on_disk.connections.iter_mut() {
        if credentials.username.is_empty()
            && credentials.password.is_empty()
            && credentials.access_key.is_empty()
            && credentials.secret_key.is_empty()
        {
            super::secrets::forget_connection(id);
            continue;
        }
        if super::secrets::save_connection(id, credentials) {
            *credentials = Credentials::default();
        }
    }
    for (id, secret) in on_disk.vaults.iter_mut() {
        if secret.sync_password.is_empty() && secret.pin.is_empty() {
            super::secrets::forget_vault(id);
            continue;
        }
        if super::secrets::save_vault(id, secret) {
            *secret = VaultSecret::default();
        }
    }
    let json = serde_json::to_string(&on_disk).map_err(|e| e.to_string())?;
    crate::atomic::write_secret_sync(&paths.secrets, json).map_err(|e| e.to_string())
}

/// An old per-folder config becomes a connection of its own, with the same
/// prefix, so nothing in an existing setup moves.
fn migrate(legacy: LegacyConfigs, secrets: LegacySecrets) -> (StoreFile, SecretFile) {
    let mut store = StoreFile::empty();
    let mut secret_file = SecretFile::empty();
    for (key, stored) in legacy.0 {
        let id = format!("c-{key}");
        let config = stored.config;
        store.connections.insert(
            id.clone(),
            Connection {
                id: id.clone(),
                provider: config.provider.clone(),
                endpoint: config.endpoint.clone(),
                bucket: config.bucket.clone(),
                prefix: config.prefix.clone(),
                region: config.region.clone(),
                path_style: config.path_style,
                s3_flavor: config.s3_flavor.clone(),
            },
        );
        store.vaults.insert(
            key.clone(),
            VaultState {
                root: stored.root,
                vault_id: String::new(),
                keep_days: config.keep_days,
                keep_chosen: config.keep_chosen,
                active: id.clone(),
                backends: BTreeMap::from([(
                    id.clone(),
                    BackendState {
                        prefix: config.prefix,
                        repository_id: String::new(),
                        encrypted: false,
                        pin: String::new(),
                    },
                )]),
            },
        );
        if let Some(credentials) = secrets.0.get(&key) {
            secret_file.connections.insert(id, credentials.clone());
        }
    }
    (store, secret_file)
}

fn identity_path(root: &Path) -> PathBuf {
    root.join(".textus").join("sync-vault.json")
}

fn read_identity(root: &Path) -> Option<String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Identity {
        vault_id: String,
    }
    read_json::<Identity>(&identity_path(root))
        .ok()
        .flatten()
        .map(|identity| identity.vault_id)
        .filter(|id| !id.is_empty())
}

fn vault_id(root: &Path) -> String {
    read_identity(root).unwrap_or_else(|| Uuid::new_v4().simple().to_string())
}

fn write_identity_file(root: &Path, id: &str) {
    let path = identity_path(root);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(
        &path,
        serde_json::to_vec_pretty(&serde_json::json!({ "vaultId": id })).unwrap_or_default(),
    );
}

fn write_identity(root: &Path, id: &str) {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Identity {
        vault_id: String,
    }
    if let Some(identity) = read_json::<Identity>(&identity_path(root)).ok().flatten() {
        if !identity.vault_id.is_empty() {
            return;
        }
    }
    write_identity_file(root, id);
}

fn slug(root: &Path) -> String {
    let name = root
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let mut slug = String::new();
    let mut dash = false;
    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
            dash = false;
        } else if !dash && !slug.is_empty() {
            slug.push('-');
            dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        "vault".to_string()
    } else {
        slug.chars().take(32).collect()
    }
}

fn new_prefix(connection: &Connection, root: &Path, vault_id: &str) -> String {
    let base = connection.prefix.trim_matches('/');
    let id = vault_id.get(..8).unwrap_or(vault_id);
    let sub = format!("{}-{id}", slug(root));
    if base.is_empty() {
        sub
    } else {
        format!("{base}/{sub}")
    }
}

#[path = "store_ops.rs"]
mod store_ops;
pub use store_ops::*;

#[path = "store_admin.rs"]
mod store_admin;
pub use store_admin::*;

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
