//! Loading, saving and switching one vault's backends.

use super::*;

pub fn fork_vault(app: &tauri::AppHandle, root: &Path) -> Result<(), String> {
    let _guard = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    fork_at(&store_paths(app)?, root)
}

pub(super) fn fork_at(paths: &StorePaths, root: &Path) -> Result<(), String> {
    let (store, _) = read_state(paths)?;
    if store.vaults.contains_key(&root_key(root)) {
        return Err(SyncError::new("invalidConfig").to_string());
    }
    let id = Uuid::new_v4().simple().to_string();
    write_identity_file(root, &id);
    Ok(())
}

/// The vault for `root`: its own, or the one whose folder this is after
/// a move (the old folder is gone, the identity file came along).
pub(super) fn resolved_vault(store: &StoreFile, root: &Path) -> Option<(String, VaultState)> {
    let key = root_key(root);
    if let Some(vault) = store.vaults.get(&key) {
        if Path::new(&vault.root) == root {
            return Some((key, vault.clone()));
        }
    }
    let id = read_identity(root)?;
    store
        .vaults
        .iter()
        .find(|(_, vault)| vault.vault_id == id && !Path::new(&vault.root).exists())
        .map(|(key, vault)| (key.clone(), vault.clone()))
}

pub fn load_vault_secret(app: &tauri::AppHandle, vault_id: &str) -> Result<VaultSecret, String> {
    if vault_id.is_empty() {
        return Ok(VaultSecret::default());
    }
    let (store, secrets) = read_state(&store_paths(app)?)?;
    let mut secret = secrets.vaults.get(vault_id).cloned().unwrap_or_default();
    // The descriptor pin belongs to the backend now; fall back to the
    // per-vault one only while an old file has not been rewritten.
    if let Some(vault) = store
        .vaults
        .values()
        .find(|vault| vault.vault_id == vault_id)
    {
        if let Some(backend) = vault.active_backend() {
            secret.pin = backend.pin.clone();
        }
    }
    Ok(secret)
}

pub fn save_vault_pin(app: &tauri::AppHandle, vault_id: &str, pin: &str) -> Result<(), String> {
    if vault_id.is_empty() {
        return Ok(());
    }
    let _guard = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let paths = store_paths(app)?;
    let (mut store, mut secrets) = read_state(&paths)?;
    let mut saved = false;
    for vault in store.vaults.values_mut() {
        if vault.vault_id != vault_id {
            continue;
        }
        if let Some(backend) = vault.backends.get_mut(&vault.active) {
            backend.pin = pin.to_string();
            saved = true;
        }
    }
    if !saved {
        secrets.vaults.entry(vault_id.to_string()).or_default().pin = pin.to_string();
    }
    write_state(&paths, &store, &secrets)
}

pub fn canonical_root(root: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(root)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !path.is_dir() {
        return Err(crate::errors::error("notFolder"));
    }
    Ok(path)
}

pub fn load(app: &tauri::AppHandle, root: &Path) -> Result<Option<(Config, Credentials)>, String> {
    load_at(&store_paths(app)?, root)
}

pub(super) fn load_at(
    paths: &StorePaths,
    root: &Path,
) -> Result<Option<(Config, Credentials)>, String> {
    let (store, secrets) = read_state(paths)?;
    let Some((_, vault)) = resolved_vault(&store, root) else {
        return Ok(None);
    };
    let Some(backend) = vault.active_backend() else {
        return Ok(None);
    };
    let Some(connection) = store.connections.get(&vault.active) else {
        return Ok(None);
    };
    let credentials = secrets
        .connections
        .get(&connection.id)
        .cloned()
        .unwrap_or_default();
    Ok(Some((
        Config {
            connection_id: connection.id.clone(),
            provider: connection.provider.clone(),
            endpoint: connection.endpoint.clone(),
            bucket: connection.bucket.clone(),
            prefix: backend.prefix.clone(),
            region: connection.region.clone(),
            path_style: connection.path_style,
            s3_flavor: connection.s3_flavor.clone(),
            keep_days: vault.keep_days,
            keep_chosen: vault.keep_chosen,
            encrypted: backend.encrypted,
            vault_id: vault.vault_id.clone(),
        },
        credentials,
    )))
}

fn move_file(from: PathBuf, to: PathBuf) {
    if from != to && from.exists() && !to.exists() {
        if let Some(parent) = to.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::rename(&from, &to);
    }
}

/// Saves the connection and binds this vault to it. Binding a connection
/// the vault already has a backend for switches to that backend and keeps
/// its base, last run and repository; any other backend of the vault stays
/// exactly as it was. An existing connection used by other vaults keeps its
/// endpoint and credentials: only the binding (prefix and keep) changes, and
/// empty credential fields mean "keep them".
pub fn save(
    app: &tauri::AppHandle,
    root: &Path,
    config: Config,
    credentials: Credentials,
) -> Result<(), String> {
    let _guard = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    save_at(&store_paths(app)?, root, config, credentials)
}

pub(super) fn save_at(
    paths: &StorePaths,
    root: &Path,
    config: Config,
    credentials: Credentials,
) -> Result<(), String> {
    let key = root_key(root);
    let (mut store, mut secrets) = read_state(paths)?;
    let mut existing = store.vaults.get(&key).cloned();
    // A folder that moved keeps its identity file; the old path is gone,
    // so follow the identity instead of treating it as a new vault.
    if existing.is_none() {
        if let Some((old_key, vault)) = resolved_vault(&store, root) {
            store.vaults.remove(&old_key);
            existing = Some(vault);
        }
    }
    let requested = config.connection_id.trim().to_string();
    let connection_id = if requested == "new" {
        // The page's "new connection" choice must not fall back to the
        // folder's current connection.
        format!("c-{}", Uuid::new_v4().simple())
    } else if !requested.is_empty() {
        requested
    } else if let Some(active) = existing
        .as_ref()
        .map(|vault| vault.active.clone())
        .filter(|id| !id.is_empty())
    {
        active
    } else {
        format!("c-{key}")
    };
    let is_new = !store.connections.contains_key(&connection_id);
    // Another vault keeping a backend on this connection still uses its
    // credentials, even when that backend is not its current one.
    let used_by_others = store
        .vaults
        .iter()
        .any(|(other, vault)| other != &key && vault.backends.contains_key(&connection_id));
    let mut connection = store
        .connections
        .get(&connection_id)
        .cloned()
        .unwrap_or(Connection {
            id: connection_id.clone(),
            provider: config.provider.clone(),
            endpoint: config.endpoint.clone(),
            bucket: String::new(),
            prefix: String::new(),
            region: String::new(),
            path_style: false,
            s3_flavor: s3_flavor(),
        });
    if !used_by_others {
        connection.provider = config.provider.clone();
        connection.endpoint = config.endpoint.clone();
        connection.bucket = config.bucket.clone();
        connection.region = config.region.clone();
        connection.path_style = config.path_style;
        connection.s3_flavor = config.s3_flavor.clone();
        if is_new {
            connection.prefix = config.prefix.trim_matches('/').to_string();
        }
        normalize_connection(&mut connection)?;
    }
    validate_connection(&connection)?;
    if config.provider == "s3"
        && (connection.bucket.trim().is_empty() || connection.region.trim().is_empty())
    {
        return Err(SyncError::new("invalidConfig").to_string());
    }

    let old_credentials = secrets
        .connections
        .get(&connection_id)
        .cloned()
        .unwrap_or_default();
    let sync_password = credentials.sync_password.clone();
    let mut connection_credentials = credentials;
    connection_credentials.sync_password.clear();
    let credentials = connection_credentials.merge(&old_credentials);
    validate_credentials(&connection.provider, &credentials)?;

    let vault_id = existing
        .as_ref()
        .map(|vault| vault.vault_id.clone())
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| vault_id(root));
    if existing.is_none()
        && store
            .vaults
            .values()
            .any(|vault| !vault.vault_id.is_empty() && vault.vault_id == vault_id)
    {
        // A copied folder carries the same .textus/sync-vault.json. Do not
        // quietly bind it to the original's identity; the page asks first.
        return Err(SyncError::new("vaultCopied").to_string());
    }
    let target = existing
        .as_ref()
        .and_then(|vault| vault.backends.get(&connection_id).cloned());
    // A Hub connection is one repository shared by every paired device: its
    // vaults bind at the Hub's root, never in a sub-repository of their own.
    let hub_repository = connection.provider == "webdav"
        && connection.endpoint.trim_end_matches('/').contains("/hub/");
    let mut prefix = config.prefix.trim_matches('/').to_string();
    if prefix.is_empty() {
        if let Some(backend) = &target {
            // Switching back to a backend keeps the remote folder it had.
            prefix = backend.prefix.clone();
        } else if !hub_repository {
            // Every other new backend — a brand-new connection included —
            // gets its own sub-repository, never the remote root.
            prefix = new_prefix(&connection, root, &vault_id);
        }
    }
    if !prefix.is_empty() && !relative_path(&prefix) {
        return Err(SyncError::new("invalidPrefix").to_string());
    }
    // A one-vault connection's default follows that vault when the prefix
    // was its mirror, so a later second vault starts from the new base.
    if !used_by_others
        && existing.as_ref().is_some_and(|vault| {
            vault
                .backends
                .get(&connection_id)
                .is_some_and(|backend| backend.prefix == connection.prefix)
        })
    {
        connection.prefix = prefix.clone();
    }
    let previous_keep = existing.as_ref().map(|vault| vault.keep_days);
    let keep_days = config.keep_days;
    if !KEEP_DAYS.contains(&keep_days) {
        return Err(SyncError::new("invalidConfig").to_string());
    }
    let keep_chosen = config.keep_chosen
        || previous_keep.is_some_and(|days| days != keep_days)
        || (previous_keep.is_none() && keep_days != 90);

    // Two vaults must not share one repository: they would fight over the
    // same head.
    if store.vaults.iter().any(|(other, vault)| {
        other != &key
            && vault
                .backends
                .get(&connection_id)
                .is_some_and(|backend| backend.prefix == prefix)
    }) {
        return Err(SyncError::new("repositoryInUse").to_string());
    }
    // Every backend of one vault must be encrypted the same way with the
    // same password: switching to a backend that differs would write
    // plaintext where the vault expects sealed objects, or the reverse.
    if existing.as_ref().is_some_and(|vault| {
        vault
            .backends
            .values()
            .any(|backend| backend.encrypted != config.encrypted)
    }) {
        return Err(SyncError::new("encryptionChanged").to_string());
    }
    let previous_secret = secrets.vaults.get(&vault_id).cloned().unwrap_or_default();
    let sync_password = if sync_password.is_empty() {
        previous_secret.sync_password
    } else {
        sync_password
    };
    if config.encrypted {
        textus_sync::encryption::validate_password(&sync_password)
            .map_err(|error| error.to_string())?;
    }
    let same_backend = target
        .as_ref()
        .is_some_and(|backend| backend.prefix == prefix);
    let pin = if same_backend {
        target
            .as_ref()
            .map(|backend| backend.pin.clone())
            .unwrap_or_default()
    } else {
        // A different repository starts with no descriptor fingerprint.
        String::new()
    };
    let repository_id = if same_backend {
        target
            .as_ref()
            .map(|backend| backend.repository_id.clone())
            .filter(|id| !id.is_empty())
            .unwrap_or_else(|| Uuid::new_v4().simple().to_string())
    } else {
        Uuid::new_v4().simple().to_string()
    };

    let backend = BackendState {
        prefix,
        repository_id,
        encrypted: config.encrypted,
        pin,
    };

    let mut vault = existing.clone().unwrap_or_else(|| VaultState {
        root: String::new(),
        vault_id: vault_id.clone(),
        keep_days,
        keep_chosen,
        active: connection_id.clone(),
        backends: BTreeMap::new(),
    });
    vault.root = root.to_string_lossy().into_owned();
    vault.vault_id = vault_id.clone();
    vault.keep_days = keep_days;
    vault.keep_chosen = keep_chosen;
    vault.active = connection_id.clone();
    vault.backends.insert(connection_id.clone(), backend);

    // Bases and last runs are per backend: only the backend being bound or
    // rebuilt is touched. A moved folder carries its identity, so a
    // repository-keyed file keeps its path; the old folder-keyed fallback
    // moves to the repository name.
    if let Some(old) = &existing {
        let old_root = Path::new(&old.root);
        for (id, old_backend) in &old.backends {
            let Some(current) = vault.backends.get(id) else {
                continue;
            };
            if id == &vault.active && !same_backend {
                // A prefix change invalidates only this backend.
                let _ = std::fs::remove_file(paths.base_for_backend(old_root, old, old_backend));
                let _ = std::fs::remove_file(paths.last_for_backend(old_root, old, old_backend));
                continue;
            }
            move_file(
                paths.base_for_backend(old_root, old, old_backend),
                paths.base_for_backend(root, &vault, current),
            );
            move_file(
                paths.last_for_backend(old_root, old, old_backend),
                paths.last_for_backend(root, &vault, current),
            );
        }
    }

    write_identity(root, &vault_id);
    store.connections.insert(connection_id.clone(), connection);
    store.vaults.insert(key, vault);
    secrets
        .connections
        .insert(connection_id.clone(), credentials);
    // The descriptor pin lives with its backend now.
    secrets.vaults.insert(
        vault_id,
        VaultSecret {
            sync_password,
            pin: String::new(),
        },
    );
    store.version = STORE_VERSION;
    secrets.version = STORE_VERSION;
    write_state(paths, &store, &secrets)
}

/// The credentials saved for a connection, if it exists. The LAN Hub uses
/// it to find the desktop's own token before starting the server.
pub fn connection_credentials(
    app: &tauri::AppHandle,
    connection_id: &str,
) -> Result<Option<Credentials>, String> {
    let (_, secrets) = read_state(&store_paths(app)?)?;
    Ok(secrets.connections.get(connection_id).cloned())
}

/// Creates or updates one connection without binding a vault to it. The Hub
/// section uses this for the desktop's own WebDAV connection; binding stays
/// a separate, explicit action.
pub fn save_connection(
    app: &tauri::AppHandle,
    connection_id: &str,
    config: &Config,
    credentials: &Credentials,
) -> Result<(), String> {
    let _guard = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let paths = store_paths(app)?;
    let (mut store, mut secrets) = read_state(&paths)?;
    let existing = store.connections.get(connection_id).cloned();
    let mut connection = existing.clone().unwrap_or_else(|| Connection {
        id: connection_id.to_string(),
        provider: config.provider.clone(),
        endpoint: config.endpoint.clone(),
        bucket: String::new(),
        prefix: String::new(),
        region: String::new(),
        path_style: false,
        s3_flavor: s3_flavor(),
    });
    connection.provider = config.provider.clone();
    connection.endpoint = config.endpoint.clone();
    connection.bucket = config.bucket.clone();
    connection.region = config.region.clone();
    connection.path_style = config.path_style;
    connection.s3_flavor = config.s3_flavor.clone();
    connection.prefix = config.prefix.trim_matches('/').to_string();
    validate_connection(&connection)?;
    if connection.provider == "s3"
        && (connection.bucket.trim().is_empty() || connection.region.trim().is_empty())
    {
        return Err(SyncError::new("invalidConfig").to_string());
    }
    let old = secrets
        .connections
        .get(connection_id)
        .cloned()
        .unwrap_or_default();
    let mut merged = credentials.clone();
    merged.sync_password.clear();
    let credentials = merged.merge(&old);
    validate_credentials(&connection.provider, &credentials)?;
    let remote_changed = existing.as_ref().is_some_and(|old| old != &connection);
    store
        .connections
        .insert(connection_id.to_string(), connection);
    secrets
        .connections
        .insert(connection_id.to_string(), credentials);
    if remote_changed {
        for vault in store
            .vaults
            .values()
            .filter(|vault| vault.backends.contains_key(connection_id))
        {
            let root = Path::new(&vault.root);
            if let Some(backend) = vault.backends.get(connection_id) {
                let _ = std::fs::remove_file(paths.base_for_backend(root, vault, backend));
                let _ = std::fs::remove_file(paths.last_for_backend(root, vault, backend));
            }
        }
    }
    write_state(&paths, &store, &secrets)
}

/// Binds a vault to a connection at the connection's root, with no prefix:
/// the desktop and a paired phone must write the same repository. This is
/// the Hub section's explicit "connect this vault" action; it is not part
/// of starting the server, and a vault that already used the Hub keeps its
/// baseline.
pub fn bind_connection(
    app: &tauri::AppHandle,
    root: &Path,
    connection_id: &str,
) -> Result<(), String> {
    let _guard = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let paths = store_paths(app)?;
    let (mut store, secrets) = read_state(&paths)?;
    let Some(connection) = store.connections.get(connection_id).cloned() else {
        return Err(SyncError::new("notFound").to_string());
    };
    let key = root_key(root);
    let existing = store.vaults.get(&key).cloned();
    let vault_id = existing
        .as_ref()
        .map(|vault| vault.vault_id.clone())
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| vault_id(root));
    // A new Hub backend joins the vault's encryption state; its password is
    // the vault's own, so all backends stay consistent.
    let encrypted = existing
        .as_ref()
        .and_then(|vault| vault.active_backend())
        .map(|backend| backend.encrypted)
        .unwrap_or(false);
    let backend = existing
        .as_ref()
        .and_then(|vault| vault.backends.get(connection_id).cloned())
        .unwrap_or_else(|| BackendState::new(String::new(), encrypted));
    let mut vault = existing.unwrap_or_else(|| VaultState {
        root: String::new(),
        vault_id: vault_id.clone(),
        keep_days: 90,
        keep_chosen: false,
        active: connection.id.clone(),
        backends: BTreeMap::new(),
    });
    vault.root = root.to_string_lossy().to_string();
    vault.vault_id = vault_id.clone();
    vault.active = connection.id.clone();
    vault.backends.insert(connection.id, backend);
    write_identity(root, &vault_id);
    store.vaults.insert(key, vault);
    write_state(&paths, &store, &secrets)
}
