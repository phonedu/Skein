//! Forgetting a binding, bases and last runs, and the connection and vault lists.

use super::*;

pub fn forget(app: &tauri::AppHandle, root: &Path) -> Result<(), String> {
    let _guard = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    forget_at(&store_paths(app)?, root)
}

pub(super) fn forget_at(paths: &StorePaths, root: &Path) -> Result<(), String> {
    let (mut store, mut secrets) = read_state(paths)?;
    let Some((key, vault)) = resolved_vault(&store, root) else {
        return Ok(());
    };
    let vault_id = vault.vault_id.clone();
    let connections: Vec<String> = vault.backends.keys().cloned().collect();
    for backend in vault.backends.values() {
        let _ = std::fs::remove_file(paths.base_for_backend(root, &vault, backend));
        let _ = std::fs::remove_file(paths.last_for_backend(root, &vault, backend));
    }
    let _ = std::fs::remove_file(paths.base(root));
    let _ = std::fs::remove_file(paths.last(root));
    store.vaults.remove(&key);
    secrets.vaults.remove(&vault_id);
    crate::sync::secrets::forget_vault(&vault_id);
    for connection in connections {
        if store
            .vaults
            .values()
            .any(|vault| vault.backends.contains_key(&connection))
        {
            continue;
        }
        store.connections.remove(&connection);
        secrets.connections.remove(&connection);
        crate::sync::secrets::forget_connection(&connection);
    }
    write_state(paths, &store, &secrets)
}

/// Drops this vault's local base and last run for the backend it currently
/// uses, so the next sync treats that remote as new: the person accepted the
/// remote head after a rewound or forked one. The bindings, connections and
/// remote data stay, and every other backend keeps its own run state.
pub fn clear_run_state(app: &tauri::AppHandle, root: &Path) -> Result<(), String> {
    clear_run_state_at(&store_paths(app)?, root)
}

pub(super) fn clear_run_state_at(paths: &StorePaths, root: &Path) -> Result<(), String> {
    let (store, _) = read_state(paths)?;
    let Some((_, vault)) = resolved_vault(&store, root) else {
        return Err(crate::errors::error("notConfigured"));
    };
    if let Some(backend) = vault.active_backend() {
        let _ = std::fs::remove_file(paths.base_for_backend(root, &vault, backend));
        let _ = std::fs::remove_file(paths.last_for_backend(root, &vault, backend));
    }
    // The old folder-keyed files, while a vault has not been rewritten yet.
    let _ = std::fs::remove_file(paths.base(root));
    let _ = std::fs::remove_file(paths.last(root));
    Ok(())
}

pub fn load_base(app: &tauri::AppHandle, root: &Path) -> Result<Base, String> {
    load_base_at(&store_paths(app)?, root)
}

pub(super) fn load_base_at(paths: &StorePaths, root: &Path) -> Result<Base, String> {
    let (store, _) = read_state(paths)?;
    let vault = resolved_vault(&store, root).map(|(_, vault)| vault);
    read_base(&paths.base_for(root, vault.as_ref()))
}

/// The base of one named backend. A run that started on it keeps reading
/// and writing that backend even if the person switches meanwhile.
pub fn load_base_for(
    app: &tauri::AppHandle,
    root: &Path,
    connection_id: &str,
) -> Result<Base, String> {
    load_base_for_at(&store_paths(app)?, root, connection_id)
}

pub(super) fn load_base_for_at(
    paths: &StorePaths,
    root: &Path,
    connection_id: &str,
) -> Result<Base, String> {
    let (store, _) = read_state(paths)?;
    match backend_of(&store, root, connection_id) {
        Some((vault, backend)) => read_base(&paths.base_for_backend(root, &vault, &backend)),
        None => Ok(Base::empty()),
    }
}

fn read_base(path: &Path) -> Result<Base, String> {
    match std::fs::read(path) {
        Ok(bytes) => Base::parse(&bytes).map_err(|e| e.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Base::empty()),
        Err(error) => Err(error.to_string()),
    }
}

fn write_base(path: &Path, base: &Base) -> Result<(), String> {
    crate::atomic::write_sync(path, base.to_json().map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

/// The vault for `root` and the named backend, when both still exist.
fn backend_of(
    store: &StoreFile,
    root: &Path,
    connection_id: &str,
) -> Option<(VaultState, BackendState)> {
    let (_, vault) = resolved_vault(store, root)?;
    let backend = vault.backends.get(connection_id).cloned()?;
    Some((vault, backend))
}

pub fn save_base(app: &tauri::AppHandle, root: &Path, base: &Base) -> Result<(), String> {
    save_base_at(&store_paths(app)?, root, base)
}

pub(super) fn save_base_at(paths: &StorePaths, root: &Path, base: &Base) -> Result<(), String> {
    let (store, _) = read_state(paths)?;
    let vault = resolved_vault(&store, root).map(|(_, vault)| vault);
    write_base(&paths.base_for(root, vault.as_ref()), base)
}

/// Saves the base of the backend the run started on, even if the vault's
/// active backend changed while it ran.
pub fn save_base_for(
    app: &tauri::AppHandle,
    root: &Path,
    connection_id: &str,
    base: &Base,
) -> Result<(), String> {
    save_base_for_at(&store_paths(app)?, root, connection_id, base)
}

pub(super) fn save_base_for_at(
    paths: &StorePaths,
    root: &Path,
    connection_id: &str,
    base: &Base,
) -> Result<(), String> {
    let (store, _) = read_state(paths)?;
    let Some((vault, backend)) = backend_of(&store, root, connection_id) else {
        return Ok(());
    };
    write_base(&paths.base_for_backend(root, &vault, &backend), base)
}

pub fn save_last(app: &tauri::AppHandle, root: &Path, last: &LastRun) -> Result<(), String> {
    let paths = store_paths(app)?;
    let (store, _) = read_state(&paths)?;
    let vault = resolved_vault(&store, root).map(|(_, vault)| vault);
    let path = paths.last_for(root, vault.as_ref());
    write_last(&paths, root, &path, last)
}

/// Saves the last run of the backend the run started on.
pub fn save_last_for(
    app: &tauri::AppHandle,
    root: &Path,
    connection_id: &str,
    last: &LastRun,
) -> Result<(), String> {
    let paths = store_paths(app)?;
    let (store, _) = read_state(&paths)?;
    let Some((vault, backend)) = backend_of(&store, root, connection_id) else {
        return Ok(());
    };
    let path = paths.last_for_backend(root, &vault, &backend);
    write_last(&paths, root, &path, last)
}

fn write_last(paths: &StorePaths, root: &Path, path: &Path, last: &LastRun) -> Result<(), String> {
    // A last run written before backends had their own file moves to the
    // active backend's name on the next save.
    let legacy = paths.last(root);
    if path != legacy && !path.exists() && legacy.exists() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::rename(&legacy, path);
    }
    crate::json_file::save_pretty(path, last).map_err(|e| e.to_string())
}

pub fn load_last(app: &tauri::AppHandle, root: &Path) -> Result<Option<LastRun>, String> {
    let paths = store_paths(app)?;
    let (store, _) = read_state(&paths)?;
    let vault = resolved_vault(&store, root).map(|(_, vault)| vault);
    let path = paths.last_for(root, vault.as_ref());
    if let Some(last) = crate::json_file::read_or_set_aside(&path) {
        return Ok(Some(last));
    }
    let legacy = paths.last(root);
    if path != legacy {
        return Ok(crate::json_file::read_or_set_aside(&legacy));
    }
    Ok(None)
}

/// The connections a vault may bind to, with what the settings page shows.
pub fn connection_list(
    app: &tauri::AppHandle,
    root: &Path,
) -> Result<Vec<serde_json::Value>, String> {
    connection_list_at(&store_paths(app)?, root)
}

pub(super) fn connection_list_at(
    paths: &StorePaths,
    root: &Path,
) -> Result<Vec<serde_json::Value>, String> {
    let (store, secrets) = read_state(paths)?;
    let current = resolved_vault(&store, root).map(|(_, vault)| vault.active);
    let mut list: Vec<serde_json::Value> = store
        .connections
        .values()
        .map(|connection| {
            let used_by = store
                .vaults
                .values()
                .filter(|vault| vault.backends.contains_key(&connection.id))
                .count();
            let credentials = secrets
                .connections
                .get(&connection.id)
                .cloned()
                .unwrap_or_default();
            serde_json::json!({
                "id": connection.id,
                "provider": connection.provider,
                "endpoint": connection.endpoint,
                "bucket": connection.bucket,
                "region": connection.region,
                "pathStyle": connection.path_style,
                "s3Flavor": connection.s3_flavor,
                "prefix": connection.prefix,
                "usedBy": used_by,
                "hasCredentials": credentials.has_for(&connection.provider),
                "current": current.as_deref() == Some(connection.id.as_str()),
            })
        })
        .collect();
    list.sort_by(|a, b| {
        a["provider"]
            .as_str()
            .cmp(&b["provider"].as_str())
            .then(a["endpoint"].as_str().cmp(&b["endpoint"].as_str()))
    });
    Ok(list)
}

/// This vault's backends: their connection, remote folder and whether it is
/// the one syncing now. The sync page's backend list (S15) reads this.
pub fn backend_list(app: &tauri::AppHandle, root: &Path) -> Result<Vec<serde_json::Value>, String> {
    backend_list_at(&store_paths(app)?, root)
}

pub(super) fn backend_list_at(
    paths: &StorePaths,
    root: &Path,
) -> Result<Vec<serde_json::Value>, String> {
    let (store, _) = read_state(paths)?;
    let Some((_, vault)) = resolved_vault(&store, root) else {
        return Ok(Vec::new());
    };
    let mut list: Vec<serde_json::Value> = vault
        .backends
        .iter()
        .map(|(connection_id, backend)| {
            let connection = store.connections.get(connection_id);
            serde_json::json!({
                "connectionId": connection_id,
                "provider": connection.map(|c| c.provider.clone()).unwrap_or_default(),
                "endpoint": connection.map(|c| c.endpoint.clone()).unwrap_or_default(),
                "bucket": connection.map(|c| c.bucket.clone()).unwrap_or_default(),
                "s3Flavor": connection.map(|c| c.s3_flavor.clone()).unwrap_or_default(),
                "prefix": backend.prefix,
                "encrypted": backend.encrypted,
                "active": *connection_id == vault.active,
            })
        })
        .collect();
    list.sort_by(|a, b| {
        let a_active = a["active"].as_bool().unwrap_or(false);
        let b_active = b["active"].as_bool().unwrap_or(false);
        b_active
            .cmp(&a_active)
            .then(a["provider"].as_str().cmp(&b["provider"].as_str()))
    });
    Ok(list)
}

/// Changes a connection used by one or more vaults. The bound vaults keep
/// their own prefixes; if the remote address changes, each backend's base
/// and last run are dropped so the next run plans against the new
/// repository.
pub fn update_connection(
    app: &tauri::AppHandle,
    connection_id: &str,
    config: Config,
    credentials: Credentials,
    default_prefix: Option<String>,
) -> Result<String, String> {
    let _guard = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    update_connection_at(
        &store_paths(app)?,
        connection_id,
        config,
        credentials,
        default_prefix.as_deref(),
    )
}

pub(super) fn update_connection_at(
    paths: &StorePaths,
    connection_id: &str,
    config: Config,
    credentials: Credentials,
    default_prefix: Option<&str>,
) -> Result<String, String> {
    let (mut store, mut secrets) = read_state(paths)?;
    let Some(existing) = store.connections.get(connection_id).cloned() else {
        return Err(SyncError::new("notFound").to_string());
    };
    let mut connection = existing.clone();
    connection.provider = config.provider;
    connection.endpoint = config.endpoint;
    connection.bucket = config.bucket;
    connection.region = config.region;
    connection.path_style = config.path_style;
    connection.s3_flavor = config.s3_flavor;
    normalize_connection(&mut connection)?;
    let remote_changed = connection != existing;
    if let Some(prefix) = default_prefix {
        let prefix = prefix.trim_matches('/').to_string();
        if !prefix.is_empty() && !relative_path(&prefix) {
            return Err(SyncError::new("invalidPrefix").to_string());
        }
        connection.prefix = prefix;
    }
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
    // A provider change must not carry the other provider's fields.
    let old = if existing.provider == connection.provider {
        old
    } else {
        Credentials::default()
    };
    let credentials = credentials.merge(&old);
    validate_credentials(&connection.provider, &credentials)?;
    let changed = connection != existing;
    let vaults = store
        .vaults
        .values()
        .filter(|vault| vault.backends.contains_key(connection_id))
        .count();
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
    write_state(paths, &store, &secrets)?;
    Ok(serde_json::json!({ "changed": changed, "vaults": vaults }).to_string())
}

/// Every vault and the repository string it writes to. The settings page
/// uses this to answer "which remote folder is this library?".
pub fn vault_list(app: &tauri::AppHandle) -> Result<Vec<serde_json::Value>, String> {
    let (store, _) = read_state(&store_paths(app)?)?;
    let mut list: Vec<serde_json::Value> = store
        .vaults
        .values()
        .map(|vault| {
            let backend = vault.active_backend();
            let connection = store.connections.get(&vault.active);
            serde_json::json!({
                "root": vault.root,
                "name": Path::new(&vault.root)
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| vault.root.clone()),
                "connectionId": vault.active,
                "provider": connection.map(|connection| connection.provider.clone()).unwrap_or_default(),
                "endpoint": connection.map(|connection| connection.endpoint.clone()).unwrap_or_default(),
                "bucket": connection.map(|connection| connection.bucket.clone()).unwrap_or_default(),
                "s3Flavor": connection.map(|connection| connection.s3_flavor.clone()).unwrap_or_default(),
                "prefix": backend.map(|backend| backend.prefix.clone()).unwrap_or_default(),
            })
        })
        .collect();
    list.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Ok(list)
}

pub(super) fn validate_connection(connection: &Connection) -> Result<(), String> {
    if !matches!(connection.provider.as_str(), "webdav" | "s3") {
        return Err(SyncError::new("invalidConfig").to_string());
    }
    if connection.endpoint.trim().is_empty()
        || (!connection.prefix.is_empty() && !relative_path(&connection.prefix))
        || !matches!(connection.s3_flavor.as_str(), "standard" | "oss" | "kodo")
    {
        return Err(SyncError::new("invalidConfig").to_string());
    }
    if connection.provider == "s3" && connection.s3_flavor == "kodo" {
        if connection.region.trim().is_empty() {
            return Err(SyncError::new("regionRequired").to_string());
        }
        if textus_sync::kodo::upload_host(&connection.region).is_none() {
            return Err(SyncError::new("unsupportedRegion").to_string());
        }
    }
    Ok(())
}

pub(super) fn validate_credentials(
    provider: &str,
    credentials: &Credentials,
) -> Result<(), String> {
    if !credentials.has_for(provider) {
        return Err(SyncError::new("invalidConfig").to_string());
    }
    Ok(())
}

pub fn settings_json(
    config: &Config,
    has_credentials: bool,
    has_encryption_password: bool,
    connections: &[serde_json::Value],
    backends: &[serde_json::Value],
) -> serde_json::Value {
    serde_json::json!({
        "config": config,
        "hasCredentials": has_credentials,
        "hasEncryptionPassword": has_encryption_password,
        "connections": connections,
        "backends": backends,
        "activeBackendId": config.connection_id,
    })
}
