use super::*;
use textus_sync::chunk::describe;
use textus_sync::protocol::{Manifest, HEAD_KEY};
use textus_sync::{preview, sync, LocalFiles, MemoryLocal, MemoryStore, ObjectStore, SyncOptions};

fn legacy(root: &str, prefix: &str) -> (LegacyConfigs, LegacySecrets) {
    let key = hash_hex(root.as_bytes());
    let mut configs = BTreeMap::new();
    configs.insert(
        key.clone(),
        LegacyStored {
            root: root.to_string(),
            config: Config {
                connection_id: String::new(),
                provider: "webdav".to_string(),
                endpoint: "https://dav.example.com".to_string(),
                bucket: String::new(),
                prefix: prefix.to_string(),
                region: String::new(),
                path_style: false,
                s3_flavor: "standard".to_string(),
                keep_days: 90,
                keep_chosen: false,
                encrypted: false,
                vault_id: String::new(),
            },
        },
    );
    let mut secrets = BTreeMap::new();
    secrets.insert(
        key,
        Credentials {
            username: "u".to_string(),
            password: "p".to_string(),
            ..Credentials::default()
        },
    );
    (LegacyConfigs(configs), LegacySecrets(secrets))
}

#[test]
fn an_old_folder_config_becomes_one_connection_and_binding() {
    let (legacy_configs, _) = legacy("C:/vault", "notes/work");
    let (store, secrets) = migrate(legacy_configs, LegacySecrets::default());
    assert_eq!(store.version, STORE_VERSION);
    assert_eq!(store.connections.len(), 1);
    assert_eq!(store.vaults.len(), 1);
    let vault = store.vaults.values().next().unwrap();
    let backend = vault.backends.values().next().unwrap();
    assert_eq!(backend.prefix, "notes/work");
    assert_eq!(vault.active, *store.connections.keys().next().unwrap());
    assert!(secrets.connections.is_empty());
}

#[test]
fn migration_brings_the_credentials_along() {
    let (legacy_configs, legacy_secrets) = legacy("C:/vault", "notes/work");
    let (store, secrets) = migrate(legacy_configs, legacy_secrets);
    let id = store.connections.keys().next().unwrap();
    assert_eq!(secrets.connections[id].username, "u");
}

#[test]
fn a_new_shared_vault_gets_a_sub_repository() {
    let connection = Connection {
        id: "c-1".to_string(),
        provider: "webdav".to_string(),
        endpoint: "https://dav.example.com".to_string(),
        bucket: String::new(),
        prefix: "notes".to_string(),
        region: String::new(),
        path_style: false,
        s3_flavor: "standard".to_string(),
    };
    let prefix = new_prefix(
        &connection,
        Path::new("C:/Vaults/Work Notes"),
        "0123456789abcdef",
    );
    assert_eq!(prefix, "notes/work-notes-01234567");
}

#[test]
fn the_old_file_shape_is_recognized_before_the_new_one() {
    let (configs, _) = legacy("C:/vault", "notes/work");
    let json = serde_json::to_vec(&configs).unwrap();
    assert!(matches!(
        serde_json::from_slice::<AnyStore>(&json).unwrap(),
        AnyStore::Legacy(_)
    ));
    let store = StoreFile::empty();
    let json = serde_json::to_vec(&store).unwrap();
    assert!(matches!(
        serde_json::from_slice::<AnyStore>(&json).unwrap(),
        AnyStore::Current(_)
    ));
}

#[test]
fn a_vault_under_an_empty_base_gets_its_own_folder() {
    let connection = Connection {
        id: "c-1".to_string(),
        provider: "webdav".to_string(),
        endpoint: "https://dav.example.com".to_string(),
        bucket: String::new(),
        prefix: String::new(),
        region: String::new(),
        path_style: false,
        s3_flavor: "standard".to_string(),
    };
    assert_eq!(
        new_prefix(&connection, Path::new("C:/Vault/个人"), "abcdef0123"),
        "vault-abcdef01"
    );
}

#[test]
fn webdav_may_have_an_empty_password_but_s3_may_not() {
    let webdav = Credentials {
        username: "u".to_string(),
        ..Credentials::default()
    };
    assert!(webdav.has_for("webdav"));
    assert!(!webdav.has_for("s3"));
}

fn test_paths(dir: &Path) -> StorePaths {
    let data = dir.join("data");
    std::fs::create_dir_all(&data).unwrap();
    StorePaths {
        config: dir.join("config/sync.json"),
        secrets: dir.join("config/sync_secrets.json"),
        data,
    }
}

fn vault_of(paths: &StorePaths, root: &Path) -> VaultState {
    let (store, _) = read_state(paths).unwrap();
    resolved_vault(&store, root).unwrap().1
}

fn base_of(paths: &StorePaths, root: &Path) -> PathBuf {
    paths.base_for(root, Some(&vault_of(paths, root)))
}

fn last_of(paths: &StorePaths, root: &Path) -> PathBuf {
    paths.last_for(root, Some(&vault_of(paths, root)))
}

fn webdav_config() -> Config {
    Config {
        connection_id: String::new(),
        provider: "webdav".to_string(),
        endpoint: "https://dav.example.com".to_string(),
        bucket: String::new(),
        prefix: String::new(),
        region: String::new(),
        path_style: false,
        s3_flavor: "standard".to_string(),
        keep_days: 90,
        keep_chosen: false,
        encrypted: false,
        vault_id: String::new(),
    }
}

fn webdav_credentials() -> Credentials {
    Credentials {
        username: "u".to_string(),
        password: "p".to_string(),
        ..Credentials::default()
    }
}

/// A second WebDAV connection, as the switch page would save it.
fn other_connection() -> Config {
    Config {
        endpoint: "https://other.example.com".to_string(),
        ..webdav_config()
    }
}

fn saved_last(at: &str) -> LastRun {
    LastRun {
        at: at.to_string(),
        result: None,
        error: None,
    }
}

#[test]
fn a_saved_vault_reads_back_its_connection_and_credentials() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    let (config, credentials) = load_at(&paths, &root).unwrap().unwrap();
    assert_eq!(config.provider, "webdav");
    assert!(!config.connection_id.is_empty());
    assert_eq!(credentials.username, "u");
    let list = connection_list_at(&paths, &root).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["usedBy"], 1);
    assert_eq!(list[0]["current"], true);
    assert!(root.join(".textus/sync-vault.json").exists());
}

#[test]
fn a_new_connection_binds_under_its_own_sub_repository() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();

    let (config, _) = load_at(&paths, &root).unwrap().unwrap();
    assert!(config.prefix.starts_with("vault-"));
    assert!(!config.prefix.is_empty());
}

#[test]
fn a_new_hub_connection_keeps_the_hub_repository_root() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    let mut config = webdav_config();
    config.endpoint = "http://192.168.1.10:7419/hub/abc".to_string();
    save_at(&paths, &root, config, webdav_credentials()).unwrap();

    let (saved, _) = load_at(&paths, &root).unwrap().unwrap();
    assert_eq!(saved.prefix, "");
}

#[test]
fn a_second_vault_can_share_the_connection_and_gets_a_sub_repository() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("vault");
    let second = dir.path().join("vault2");
    std::fs::create_dir_all(&first).unwrap();
    std::fs::create_dir_all(&second).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &first, webdav_config(), webdav_credentials()).unwrap();
    let (saved, _) = load_at(&paths, &first).unwrap().unwrap();
    let mut shared = webdav_config();
    shared.connection_id = saved.connection_id.clone();
    save_at(&paths, &second, shared, Credentials::default()).unwrap();

    let (bound, credentials) = load_at(&paths, &second).unwrap().unwrap();
    assert_eq!(bound.connection_id, saved.connection_id);
    assert!(bound.prefix.starts_with("vault2-"));
    assert_eq!(credentials.username, "u");
    let list = connection_list_at(&paths, &first).unwrap();
    assert_eq!(list[0]["usedBy"], 2);
}

#[test]
fn changing_the_remote_prefix_rebuilds_the_base() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    save_base_at(&paths, &root, &Base::empty()).unwrap();
    assert!(base_of(&paths, &root).exists());

    let (mut config, credentials) = load_at(&paths, &root).unwrap().unwrap();
    config.prefix = "another/repository".to_string();
    save_at(&paths, &root, config, credentials).unwrap();
    assert!(!base_of(&paths, &root).exists());
}

#[test]
fn forgetting_the_last_vault_removes_its_connection() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    forget_at(&paths, &root).unwrap();
    assert!(load_at(&paths, &root).unwrap().is_none());
    assert!(connection_list_at(&paths, &root).unwrap().is_empty());
    let (store, secrets) = read_state(&paths).unwrap();
    assert!(store.connections.is_empty());
    assert!(secrets.connections.is_empty());
}

#[test]
fn an_old_setup_loads_before_it_is_rewritten() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    std::fs::create_dir_all(paths.config.parent().unwrap()).unwrap();
    let key = root_key(&root);
    let mut configs = BTreeMap::new();
    configs.insert(
        key.clone(),
        LegacyStored {
            root: root.to_string_lossy().into_owned(),
            config: Config {
                connection_id: String::new(),
                prefix: "legacy/notes".to_string(),
                ..webdav_config()
            },
        },
    );
    let mut secrets = BTreeMap::new();
    secrets.insert(key, webdav_credentials());
    std::fs::write(
        &paths.config,
        serde_json::to_vec(&LegacyConfigs(configs)).unwrap(),
    )
    .unwrap();
    std::fs::write(
        &paths.secrets,
        serde_json::to_vec(&LegacySecrets(secrets)).unwrap(),
    )
    .unwrap();

    let (config, credentials) = load_at(&paths, &root).unwrap().unwrap();
    assert_eq!(config.prefix, "legacy/notes");
    assert_eq!(credentials.username, "u");
    save_at(&paths, &root, config, credentials).unwrap();
    let saved: AnyStore = serde_json::from_slice(&std::fs::read(&paths.config).unwrap()).unwrap();
    assert!(matches!(saved, AnyStore::Current(_)));
}

/// The single-binding file the fork shipped before backends existed reads as
/// one backend, and the next save writes the multi-backend shape back.
#[test]
fn a_single_binding_file_migrates_to_one_backend() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    std::fs::create_dir_all(paths.config.parent().unwrap()).unwrap();
    let key = root_key(&root);
    let file = serde_json::json!({
        "version": 2,
        "connections": {
            "c-1": {
                "id": "c-1",
                "provider": "webdav",
                "endpoint": "https://dav.example.com",
                "prefix": "notes",
                "s3Flavor": "standard"
            }
        },
        "vaults": {
            key.clone(): {
                "root": root.to_string_lossy(),
                "connectionId": "c-1",
                "prefix": "notes/work",
                "vaultId": "vault-1",
                "repositoryId": "repo-1",
                "keepDays": 90,
                "keepChosen": false,
                "encrypted": false
            }
        }
    });
    std::fs::write(&paths.config, serde_json::to_vec(&file).unwrap()).unwrap();
    std::fs::write(
        &paths.secrets,
        serde_json::to_vec(&serde_json::json!({
            "version": 2,
            "connections": {},
            "vaults": {}
        }))
        .unwrap(),
    )
    .unwrap();

    let (config, _) = load_at(&paths, &root).unwrap().unwrap();
    assert_eq!(config.connection_id, "c-1");
    assert_eq!(config.prefix, "notes/work");
    let (store, _) = read_state(&paths).unwrap();
    assert_eq!(store.version, STORE_VERSION);
    let vault = &store.vaults[&key];
    assert_eq!(vault.active, "c-1");
    assert_eq!(vault.backends.len(), 1);
    assert_eq!(vault.backends["c-1"].repository_id, "repo-1");

    save_at(&paths, &root, config, webdav_credentials()).unwrap();
    let raw: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&paths.config).unwrap()).unwrap();
    assert_eq!(raw["version"], 3);
    assert_eq!(raw["vaults"][&key]["active"], "c-1");
    assert_eq!(
        raw["vaults"][&key]["backends"]["c-1"]["repositoryId"],
        "repo-1"
    );
}

#[test]
fn editing_a_shared_connection_keeps_bindings_but_rebuilds_their_bases() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("vault");
    let second = dir.path().join("vault2");
    std::fs::create_dir_all(&first).unwrap();
    std::fs::create_dir_all(&second).unwrap();
    let paths = test_paths(dir.path());
    let mut base = webdav_config();
    base.prefix = "work".to_string();
    save_at(&paths, &first, base, webdav_credentials()).unwrap();
    let (saved, _) = load_at(&paths, &first).unwrap().unwrap();
    let mut shared = webdav_config();
    shared.connection_id = saved.connection_id.clone();
    save_at(&paths, &second, shared, Credentials::default()).unwrap();
    save_base_at(&paths, &first, &Base::empty()).unwrap();
    save_base_at(&paths, &second, &Base::empty()).unwrap();
    let (before, _) = load_at(&paths, &second).unwrap().unwrap();

    let mut moved = webdav_config();
    moved.endpoint = "https://other.example.com".to_string();
    let outcome = update_connection_at(
        &paths,
        &saved.connection_id,
        moved,
        Credentials::default(),
        None,
    )
    .unwrap();
    assert!(outcome.contains("\"changed\":true"), "{outcome}");
    assert!(!base_of(&paths, &first).exists());
    assert!(!base_of(&paths, &second).exists());
    let (after, credentials) = load_at(&paths, &second).unwrap().unwrap();
    assert_eq!(after.endpoint, "https://other.example.com");
    assert_eq!(after.prefix, before.prefix);
    assert_eq!(credentials.username, "u");

    save_base_at(&paths, &second, &Base::empty()).unwrap();
    let rotated = Credentials {
        username: "u".to_string(),
        password: "new".to_string(),
        ..Credentials::default()
    };
    let mut same = webdav_config();
    same.endpoint = "https://other.example.com".to_string();
    let outcome = update_connection_at(&paths, &saved.connection_id, same, rotated, None).unwrap();
    assert!(outcome.contains("\"changed\":false"), "{outcome}");
    assert!(base_of(&paths, &second).exists());
    let (_, credentials) = load_at(&paths, &second).unwrap().unwrap();
    assert_eq!(credentials.password, "new");

    let mut same = webdav_config();
    same.endpoint = "https://other.example.com".to_string();
    update_connection_at(
        &paths,
        &saved.connection_id,
        same,
        Credentials::default(),
        Some("newbase"),
    )
    .unwrap();
    assert!(base_of(&paths, &second).exists());
    let (store, _) = read_state(&paths).unwrap();
    assert_eq!(store.connections[&saved.connection_id].prefix, "newbase");
}

#[test]
fn an_old_root_keyed_base_moves_to_the_repository_name_on_save() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    let (mut store, secrets) = read_state(&paths).unwrap();
    let key = root_key(&root);
    let vault = store.vaults.get_mut(&key).unwrap();
    vault.vault_id.clear();
    vault
        .backends
        .get_mut(&vault.active)
        .unwrap()
        .repository_id
        .clear();
    write_state(&paths, &store, &secrets).unwrap();
    save_base_at(&paths, &root, &Base::empty()).unwrap();
    assert!(paths.base(&root).exists());

    let (config, credentials) = load_at(&paths, &root).unwrap().unwrap();
    save_at(&paths, &root, config, credentials).unwrap();
    assert!(!paths.base(&root).exists());
    assert!(base_of(&paths, &root).exists());
}

#[test]
fn a_moved_vault_keeps_its_base_and_rebinds_to_the_new_folder() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("vault");
    let moved = dir.path().join("vault moved");
    std::fs::create_dir_all(&first).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &first, webdav_config(), webdav_credentials()).unwrap();
    save_base_at(&paths, &first, &Base::empty()).unwrap();
    let old_key = root_key(&first);
    let (store, _) = read_state(&paths).unwrap();
    let old_repository = store.vaults[&old_key]
        .active_backend()
        .unwrap()
        .repository_id
        .clone();
    let base = base_of(&paths, &first);
    assert!(base.exists());

    std::fs::rename(&first, &moved).unwrap();
    let (config, credentials) = load_at(&paths, &moved).unwrap().unwrap();
    assert_eq!(base_of(&paths, &moved), base);
    assert!(base.exists());

    save_at(&paths, &moved, config, credentials).unwrap();
    let (store, _) = read_state(&paths).unwrap();
    assert!(!store.vaults.contains_key(&old_key));
    let vault = &store.vaults[&root_key(&moved)];
    assert_eq!(Path::new(&vault.root), moved.as_path());
    assert_eq!(
        vault.active_backend().unwrap().repository_id,
        old_repository
    );
    assert!(base.exists());
}

#[test]
fn an_encrypted_vault_keeps_its_password_out_of_the_connection() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    let mut config = webdav_config();
    config.encrypted = true;
    let credentials = Credentials {
        sync_password: "correct horse battery".to_string(),
        ..webdav_credentials()
    };
    save_at(&paths, &root, config, credentials).unwrap();
    let (saved, connection_credentials) = load_at(&paths, &root).unwrap().unwrap();
    assert!(saved.encrypted);
    assert!(connection_credentials.sync_password.is_empty());
    let (_, secrets) = read_state(&paths).unwrap();
    assert_eq!(
        secrets.vaults[&saved.vault_id].sync_password,
        "correct horse battery"
    );

    let mut again = webdav_config();
    again.encrypted = true;
    save_at(&paths, &root, again, webdav_credentials()).unwrap();
    let (_, secrets) = read_state(&paths).unwrap();
    assert_eq!(
        secrets.vaults[&saved.vault_id].sync_password,
        "correct horse battery"
    );

    forget_at(&paths, &root).unwrap();
    let (_, secrets) = read_state(&paths).unwrap();
    assert!(secrets.vaults.is_empty());
}

#[test]
fn a_copied_vault_is_asked_to_fork_before_it_binds() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("vault");
    let copy = dir.path().join("vault copy");
    std::fs::create_dir_all(&first).unwrap();
    std::fs::create_dir_all(&copy).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &first, webdav_config(), webdav_credentials()).unwrap();
    std::fs::create_dir_all(copy.join(".textus")).unwrap();
    std::fs::copy(
        first.join(".textus/sync-vault.json"),
        copy.join(".textus/sync-vault.json"),
    )
    .unwrap();

    let error = save_at(&paths, &copy, webdav_config(), webdav_credentials()).unwrap_err();
    assert!(error.contains("vaultCopied"), "{error}");
    fork_at(&paths, &copy).unwrap();
    let (first_config, _) = load_at(&paths, &first).unwrap().unwrap();
    let mut shared = webdav_config();
    shared.connection_id = first_config.connection_id.clone();
    save_at(&paths, &copy, shared, Credentials::default()).unwrap();
    let (copy_config, _) = load_at(&paths, &copy).unwrap().unwrap();
    assert_eq!(first_config.connection_id, copy_config.connection_id);
    assert_ne!(first_config.prefix, copy_config.prefix);
}

#[test]
fn two_vaults_cannot_bind_the_same_repository() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("vault");
    let second = dir.path().join("vault2");
    std::fs::create_dir_all(&first).unwrap();
    std::fs::create_dir_all(&second).unwrap();
    let paths = test_paths(dir.path());
    let mut base = webdav_config();
    base.prefix = "work".to_string();
    save_at(&paths, &first, base, webdav_credentials()).unwrap();
    let (saved, _) = load_at(&paths, &first).unwrap().unwrap();
    let mut same = webdav_config();
    same.connection_id = saved.connection_id;
    same.prefix = "work".to_string();
    let error = save_at(&paths, &second, same, Credentials::default()).unwrap_err();
    assert!(error.contains("repositoryInUse"), "{error}");
}

#[test]
fn the_new_choice_makes_a_second_connection_and_keeps_the_first_backend() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    let (first, _) = load_at(&paths, &root).unwrap().unwrap();
    save_base_at(&paths, &root, &Base::empty()).unwrap();
    let first_base = base_of(&paths, &root);
    std::fs::write(&first_base, b"first").unwrap();

    let mut next = webdav_config();
    next.connection_id = "new".to_string();
    next.endpoint = "https://other.example.com".to_string();
    save_at(&paths, &root, next, webdav_credentials()).unwrap();
    let (second, _) = load_at(&paths, &root).unwrap().unwrap();
    assert_ne!(first.connection_id, second.connection_id);
    let (store, _) = read_state(&paths).unwrap();
    // The old connection stays: its backend can still be switched to.
    assert_eq!(store.connections.len(), 2);
    let vault = &store.vaults[&root_key(&root)];
    assert_eq!(vault.backends.len(), 2);
    assert_eq!(vault.active, second.connection_id);
    assert_eq!(std::fs::read(&first_base).unwrap(), b"first");
}

#[test]
fn switching_backends_keeps_both_bases_and_last_runs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());

    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    save_base_at(&paths, &root, &Base::empty()).unwrap();
    let (hub_config, _) = load_at(&paths, &root).unwrap().unwrap();
    let hub_base = base_of(&paths, &root);
    let hub_last = last_of(&paths, &root);
    std::fs::write(&hub_base, b"hub-base").unwrap();
    crate::json_file::save_pretty(&hub_last, &saved_last("hub-run")).unwrap();

    // Switch to a second backend.
    let mut cloud = other_connection();
    cloud.connection_id = "new".to_string();
    save_at(&paths, &root, cloud, webdav_credentials()).unwrap();
    let cloud_base = base_of(&paths, &root);
    let cloud_last = last_of(&paths, &root);
    assert_ne!(hub_base, cloud_base);
    assert_ne!(hub_last, cloud_last);
    std::fs::write(&cloud_base, b"cloud-base").unwrap();
    crate::json_file::save_pretty(&cloud_last, &saved_last("cloud-run")).unwrap();

    // Both stay on disk.
    assert_eq!(std::fs::read(&hub_base).unwrap(), b"hub-base");
    assert_eq!(std::fs::read(&cloud_base).unwrap(), b"cloud-base");
    assert!(hub_last.exists());
    assert!(cloud_last.exists());

    // Switch back: the first backend keeps its own repository, base and last.
    let mut back = webdav_config();
    back.connection_id = hub_config.connection_id.clone();
    save_at(&paths, &root, back, Credentials::default()).unwrap();
    let (again, _) = load_at(&paths, &root).unwrap().unwrap();
    assert_eq!(again.connection_id, hub_config.connection_id);
    assert_eq!(again.prefix, hub_config.prefix);
    assert_eq!(base_of(&paths, &root), hub_base);
    assert_eq!(last_of(&paths, &root), hub_last);
    assert_eq!(std::fs::read(&hub_base).unwrap(), b"hub-base");
    assert_eq!(std::fs::read(&cloud_base).unwrap(), b"cloud-base");
    let last: LastRun = crate::json_file::read_or_set_aside(&hub_last).unwrap();
    assert_eq!(last.at, "hub-run");
}

#[test]
fn switching_back_keeps_the_same_repository() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    let (first, _) = load_at(&paths, &root).unwrap().unwrap();
    let first_repo = vault_of(&paths, &root)
        .backends
        .get(&first.connection_id)
        .unwrap()
        .repository_id
        .clone();

    let mut cloud = other_connection();
    cloud.connection_id = "new".to_string();
    save_at(&paths, &root, cloud, webdav_credentials()).unwrap();
    let mut back = webdav_config();
    back.connection_id = first.connection_id.clone();
    save_at(&paths, &root, back, Credentials::default()).unwrap();
    let repo = vault_of(&paths, &root)
        .backends
        .get(&first.connection_id)
        .unwrap()
        .repository_id
        .clone();
    assert_eq!(repo, first_repo);
}

#[test]
fn a_prefix_change_invalidates_only_that_backend() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());

    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    let (first, _) = load_at(&paths, &root).unwrap().unwrap();
    std::fs::write(base_of(&paths, &root), b"first").unwrap();
    let first_base = base_of(&paths, &root);

    let mut cloud = other_connection();
    cloud.connection_id = "new".to_string();
    save_at(&paths, &root, cloud, webdav_credentials()).unwrap();
    std::fs::write(base_of(&paths, &root), b"cloud").unwrap();
    let cloud_base = base_of(&paths, &root);

    // Edit the first backend's remote folder: only its base goes.
    let mut moved = webdav_config();
    moved.connection_id = first.connection_id.clone();
    moved.prefix = "moved/notes".to_string();
    save_at(&paths, &root, moved, Credentials::default()).unwrap();
    assert!(!first_base.exists());
    assert_eq!(std::fs::read(&cloud_base).unwrap(), b"cloud");
    assert_eq!(vault_of(&paths, &root).active, first.connection_id);
}

#[test]
fn a_run_keeps_writing_the_backend_it_started_on() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    let (first, _) = load_at(&paths, &root).unwrap().unwrap();
    let first_base = base_of(&paths, &root);

    let mut cloud = other_connection();
    cloud.connection_id = "new".to_string();
    save_at(&paths, &root, cloud, webdav_credentials()).unwrap();
    let cloud_base = base_of(&paths, &root);

    // The vault now syncs the cloud, but a run that began on the first
    // backend must still write to that backend's file.
    save_base_for_at(&paths, &root, &first.connection_id, &Base::empty()).unwrap();
    assert!(first_base.exists());
    assert!(!cloud_base.exists());
    load_base_for_at(&paths, &root, &first.connection_id).unwrap();
}

#[test]
fn switching_to_a_differently_encrypted_backend_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();

    let mut encrypted = other_connection();
    encrypted.connection_id = "new".to_string();
    encrypted.encrypted = true;
    let credentials = Credentials {
        sync_password: "correct horse battery".to_string(),
        ..webdav_credentials()
    };
    let error = save_at(&paths, &root, encrypted, credentials).unwrap_err();
    assert!(error.contains("encryptionChanged"), "{error}");
    // The vault stays on its one plaintext backend.
    let (config, _) = load_at(&paths, &root).unwrap().unwrap();
    assert!(!config.encrypted);
    assert_eq!(vault_of(&paths, &root).backends.len(), 1);
}

#[test]
fn forgetting_a_vault_removes_every_backends_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    std::fs::write(base_of(&paths, &root), b"first").unwrap();
    let first_base = base_of(&paths, &root);
    let first_last = last_of(&paths, &root);
    crate::json_file::save_pretty(&first_last, &saved_last("one")).unwrap();

    let mut cloud = other_connection();
    cloud.connection_id = "new".to_string();
    save_at(&paths, &root, cloud, webdav_credentials()).unwrap();
    std::fs::write(base_of(&paths, &root), b"cloud").unwrap();
    let cloud_base = base_of(&paths, &root);
    let cloud_last = last_of(&paths, &root);
    crate::json_file::save_pretty(&cloud_last, &saved_last("two")).unwrap();

    forget_at(&paths, &root).unwrap();
    assert!(!first_base.exists());
    assert!(!first_last.exists());
    assert!(!cloud_base.exists());
    assert!(!cloud_last.exists());
    assert!(read_state(&paths).unwrap().0.connections.is_empty());
}

#[test]
fn a_prefix_must_be_repository_relative() {
    let credentials = Credentials {
        username: "u".to_string(),
        password: "p".to_string(),
        ..Credentials::default()
    };
    let connection = Connection {
        id: "c-1".to_string(),
        provider: "webdav".to_string(),
        endpoint: "https://dav.example.com".to_string(),
        bucket: String::new(),
        prefix: "../notes".to_string(),
        region: String::new(),
        path_style: false,
        s3_flavor: "standard".to_string(),
    };
    assert!(validate_connection(&connection).is_err());
    assert!(validate_credentials("webdav", &credentials).is_ok());
}

#[test]
fn a_kodo_connection_needs_a_known_qiniu_region() {
    let kodo = |region: &str| Connection {
        id: "c-kodo".to_string(),
        provider: "s3".to_string(),
        endpoint: "https://s3.cn-south-1.qiniucs.com".to_string(),
        bucket: "bucket".to_string(),
        prefix: String::new(),
        region: region.to_string(),
        path_style: true,
        s3_flavor: "kodo".to_string(),
    };
    assert!(validate_connection(&kodo("cn-south-1")).is_ok());
    assert_eq!(
        validate_connection(&kodo("eu-west-1")).unwrap_err(),
        SyncError::new("unsupportedRegion").to_string()
    );
}

#[test]
fn a_kodo_vault_saves_its_flavor_region_and_credentials() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    let mut config = webdav_config();
    config.provider = "s3".to_string();
    config.endpoint = "https://s3.cn-south-1.qiniucs.com".to_string();
    config.bucket = "bucket".to_string();
    config.region = "cn-south-1".to_string();
    config.path_style = true;
    config.s3_flavor = "kodo".to_string();
    let credentials = Credentials {
        access_key: "ak".to_string(),
        secret_key: "sk".to_string(),
        ..Credentials::default()
    };
    save_at(&paths, &root, config, credentials).unwrap();

    let (saved, credentials) = load_at(&paths, &root).unwrap().unwrap();
    assert_eq!(saved.s3_flavor, "kodo");
    assert_eq!(saved.region, "cn-south-1");
    assert_eq!(credentials.access_key, "ak");
    let list = connection_list_at(&paths, &root).unwrap();
    assert_eq!(list[0]["provider"], "s3");
    assert_eq!(list[0]["s3Flavor"], "kodo");
    let backends = backend_list_at(&paths, &root).unwrap();
    assert_eq!(backends.len(), 1);
    assert_eq!(backends[0]["active"], true);
}

#[test]
fn kodo_takes_its_endpoint_from_the_region_only() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    let mut config = webdav_config();
    config.provider = "s3".to_string();
    // An address from another provider (or an old setup) is not kept.
    config.endpoint = "https://wrong.example.com".to_string();
    config.bucket = "bucket".to_string();
    config.region = "CN-SOUTH-1".to_string();
    config.path_style = false;
    config.s3_flavor = "kodo".to_string();
    let credentials = Credentials {
        access_key: "ak".to_string(),
        secret_key: "sk".to_string(),
        ..Credentials::default()
    };
    save_at(&paths, &root, config, credentials).unwrap();
    let (saved, _) = load_at(&paths, &root).unwrap().unwrap();
    assert_eq!(saved.region, "cn-south-1");
    assert_eq!(saved.endpoint, "https://s3.cn-south-1.qiniucs.com");
    assert!(saved.path_style);
}

#[test]
fn a_kodo_vault_without_a_region_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    let mut config = webdav_config();
    config.provider = "s3".to_string();
    config.endpoint = "https://s3.cn-south-1.qiniucs.com".to_string();
    config.bucket = "bucket".to_string();
    config.region = String::new();
    config.s3_flavor = "kodo".to_string();
    let credentials = Credentials {
        access_key: "ak".to_string(),
        secret_key: "sk".to_string(),
        ..Credentials::default()
    };
    assert!(save_at(&paths, &root, config, credentials)
        .unwrap_err()
        .contains("regionRequired"));
}

#[test]
fn accepting_a_remote_clears_the_active_backends_base_and_last() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    let base = base_of(&paths, &root);
    let last = last_of(&paths, &root);
    std::fs::write(&base, "{}").unwrap();
    std::fs::write(&last, "{}").unwrap();
    clear_run_state_at(&paths, &root).unwrap();
    assert!(!base.exists());
    assert!(!last.exists());
    assert!(load_at(&paths, &root).unwrap().is_some());
}

#[test]
fn accepting_a_remote_leaves_the_other_backends_state_alone() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    let first_base = base_of(&paths, &root);
    std::fs::write(&first_base, "{}").unwrap();

    let mut cloud = other_connection();
    cloud.connection_id = "new".to_string();
    save_at(&paths, &root, cloud, webdav_credentials()).unwrap();
    let cloud_base = base_of(&paths, &root);
    std::fs::write(&cloud_base, "{}").unwrap();

    clear_run_state_at(&paths, &root).unwrap();
    assert!(!cloud_base.exists());
    assert!(first_base.exists());
}

#[test]
fn accepting_a_remote_without_a_binding_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let paths = test_paths(dir.path());
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    assert!(clear_run_state_at(&paths, &root)
        .unwrap_err()
        .contains("notConfigured"));
}

fn memory(items: &[(&str, &str)]) -> MemoryLocal {
    MemoryLocal::new(
        items
            .iter()
            .map(|(path, body)| (path.to_string(), body.as_bytes().to_vec())),
    )
}

fn engine_options(base: Base, allow_first: bool) -> SyncOptions {
    SyncOptions {
        base,
        device: "app-test".to_string(),
        keep_days: 90,
        keep_chosen: false,
        allow_empty_scan: false,
        allow_bulk_delete: false,
        allow_first_reconcile: allow_first,
    }
}

/// The store and the engine together: switch to a second backend, confirm
/// its first reconcile (conflict copy, no deletes), then come back and use
/// the first backend's own baseline for an incremental run.
#[tokio::test]
async fn switching_backends_runs_a_confirmed_first_reconcile_and_returns_incrementally() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());

    // The folder is synced with its first backend.
    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    let (first, _) = load_at(&paths, &root).unwrap().unwrap();
    let hub = MemoryStore::new();
    let folder = memory(&[("shared.md", "v1"), ("only-hub.md", "h")]);
    let base = load_base_for_at(&paths, &root, &first.connection_id).unwrap();
    let out = sync(&hub, &folder, engine_options(base, true))
        .await
        .unwrap();
    assert_eq!(out.result.uploaded, 2);
    save_base_for_at(&paths, &root, &first.connection_id, &out.base).unwrap();

    // The second backend already has its own line and one file of its own.
    let cloud = MemoryStore::new();
    let other = memory(&[("shared.md", "v2"), ("only-cloud.md", "c")]);
    sync(&cloud, &other, engine_options(Base::empty(), true))
        .await
        .unwrap();

    // The person adds that backend; its first run waits for a preview.
    let mut switch = other_connection();
    switch.connection_id = "new".to_string();
    save_at(&paths, &root, switch, webdav_credentials()).unwrap();
    let (second, _) = load_at(&paths, &root).unwrap().unwrap();
    let empty = load_base_for_at(&paths, &root, &second.connection_id).unwrap();
    let error = sync(&cloud, &folder, engine_options(empty.clone(), false))
        .await
        .unwrap_err();
    assert_eq!(error.code, "firstSyncPreview");
    let shown = preview(&cloud, &folder, &engine_options(empty.clone(), false))
        .await
        .unwrap();
    assert!(shown.first_reconcile);

    // Confirmed: the shared file keeps a conflict copy, only-cloud comes
    // down, only-hub goes up, and nothing is deleted.
    let out = sync(&cloud, &folder, engine_options(empty, true))
        .await
        .unwrap();
    assert_eq!(out.result.uploaded, 2); // shared.md and only-hub.md
    assert_eq!(out.result.downloaded, 1); // only-cloud.md
    assert_eq!(out.result.conflicts.len(), 1);
    assert_eq!(out.result.removed, 0);
    assert!(folder.has("only-cloud.md"));
    assert_eq!(
        folder.read("shared.md").await.unwrap(),
        Some(b"v1".to_vec())
    );
    save_base_for_at(&paths, &root, &second.connection_id, &out.base).unwrap();

    // Switching back uses the first backend's own base: only what it lacks,
    // nothing downloaded over the local copy.
    let mut back = webdav_config();
    back.connection_id = first.connection_id.clone();
    save_at(&paths, &root, back, Credentials::default()).unwrap();
    let base = load_base_for_at(&paths, &root, &first.connection_id).unwrap();
    assert!(!base.files.is_empty());
    let out = sync(&hub, &folder, engine_options(base, false))
        .await
        .unwrap();
    assert_eq!(out.result.downloaded, 0);
    assert_eq!(out.result.removed, 0);
    // only-cloud.md and the conflict copy.
    assert_eq!(out.result.uploaded, 2);
}

fn webdav_backend() -> Config {
    Config {
        connection_id: "c-webdav".to_string(),
        ..webdav_config()
    }
}

fn s3_backend() -> Config {
    Config {
        connection_id: "c-s3".to_string(),
        provider: "s3".to_string(),
        endpoint: "https://s3.example.com".to_string(),
        bucket: "bucket".to_string(),
        region: "us-east-1".to_string(),
        s3_flavor: "standard".to_string(),
        ..webdav_config()
    }
}

fn hub_backend() -> Config {
    Config {
        connection_id: "c-hub".to_string(),
        endpoint: "http://127.0.0.1:7419/hub/repo".to_string(),
        ..webdav_config()
    }
}

fn s3_credentials() -> Credentials {
    Credentials {
        access_key: "ak".to_string(),
        secret_key: "sk".to_string(),
        ..Credentials::default()
    }
}

/// S7's switching matrix at the store+engine level: WebDAV, S3 and a LAN
/// Hub backend, every ordered pair. A first reconcile is confirmed, keeps a
/// conflict copy and deletes nothing; switching back uses the source
/// backend's own baseline and only uploads what it lacks.
#[tokio::test]
async fn three_backends_switch_pairwise_without_losing_state() {
    let backends: Vec<(&str, Config, Credentials)> = vec![
        ("c-webdav", webdav_backend(), webdav_credentials()),
        ("c-s3", s3_backend(), s3_credentials()),
        ("c-hub", hub_backend(), webdav_credentials()),
    ];
    for (from_index, (from_id, from_config, from_credentials)) in backends.iter().enumerate() {
        for (to_index, (to_id, to_config, to_credentials)) in backends.iter().enumerate() {
            if from_index == to_index {
                continue;
            }
            let pair = format!("{from_id}->{to_id}");
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().join("vault");
            std::fs::create_dir_all(&root).unwrap();
            let paths = test_paths(dir.path());
            let from_store = MemoryStore::new();
            let to_store = MemoryStore::new();
            let folder = memory(&[("shared.md", "from"), ("only-from.md", "f")]);

            // Seed the source backend.
            save_at(&paths, &root, from_config.clone(), from_credentials.clone()).unwrap();
            let base = load_base_for_at(&paths, &root, from_id).unwrap();
            let out = sync(&from_store, &folder, engine_options(base, true))
                .await
                .unwrap();
            assert_eq!(out.result.uploaded, 2, "{pair}: source seed");
            save_base_for_at(&paths, &root, from_id, &out.base).unwrap();
            let source_base = out.base.clone();

            // Another device already pushed a different line to the target.
            let other = memory(&[("shared.md", "to"), ("only-to.md", "t")]);
            sync(&to_store, &other, engine_options(Base::empty(), true))
                .await
                .unwrap();

            // Switch: no base for the target, so the run waits for a preview.
            save_at(&paths, &root, to_config.clone(), to_credentials.clone()).unwrap();
            let empty = load_base_for_at(&paths, &root, to_id).unwrap();
            assert!(empty.files.is_empty(), "{pair}: target started with a base");
            let error = sync(&to_store, &folder, engine_options(empty.clone(), false))
                .await
                .unwrap_err();
            assert_eq!(error.code, "firstSyncPreview", "{pair}");
            let shown = preview(&to_store, &folder, &engine_options(empty.clone(), false))
                .await
                .unwrap();
            assert!(shown.first_reconcile, "{pair}");
            let out = sync(&to_store, &folder, engine_options(empty, true))
                .await
                .unwrap();
            assert_eq!(out.result.uploaded, 2, "{pair}: first uploaded");
            assert_eq!(out.result.downloaded, 1, "{pair}: first downloaded");
            assert_eq!(out.result.conflicts.len(), 1, "{pair}: first conflicts");
            assert_eq!(out.result.removed, 0, "{pair}: first removed");
            assert!(folder.has("only-to.md"), "{pair}: target file missing");
            save_base_for_at(&paths, &root, to_id, &out.base).unwrap();

            // The source backend was not touched by the switch.
            let head = Manifest::parse(&from_store.get(HEAD_KEY).await.unwrap().unwrap()).unwrap();
            assert!(head.files.contains_key("only-from.md"), "{pair}");
            assert!(!head.files.contains_key("only-to.md"), "{pair}");

            // Back on the source: its own base, only what it lacks goes up.
            save_at(&paths, &root, from_config.clone(), Credentials::default()).unwrap();
            let back = load_base_for_at(&paths, &root, from_id).unwrap();
            assert_eq!(
                back.files.len(),
                source_base.files.len(),
                "{pair}: source base changed"
            );
            let out = sync(&from_store, &folder, engine_options(back, false))
                .await
                .unwrap();
            assert_eq!(out.result.downloaded, 0, "{pair}: back downloaded");
            assert_eq!(out.result.removed, 0, "{pair}: back removed");
            // only-to.md and the conflict copy.
            assert_eq!(out.result.uploaded, 2, "{pair}: back uploaded");
            let head = Manifest::parse(&from_store.get(HEAD_KEY).await.unwrap().unwrap()).unwrap();
            assert_eq!(
                head.files["shared.md"].hash,
                describe(b"from").unwrap().hash,
                "{pair}: source line changed"
            );
            assert!(
                head.files.contains_key("only-to.md"),
                "{pair}: back lacks file"
            );
        }
    }
}

#[test]
fn the_backend_list_carries_each_backends_own_last_run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("vault");
    std::fs::create_dir_all(&root).unwrap();
    let paths = test_paths(dir.path());

    save_at(&paths, &root, webdav_config(), webdav_credentials()).unwrap();
    let (first, _) = load_at(&paths, &root).unwrap().unwrap();
    let vault = vault_of(&paths, &root);
    let first_backend = vault.backends[&first.connection_id].clone();
    crate::json_file::save_pretty(
        &paths.last_for_backend(&root, &vault, &first_backend),
        &saved_last("first-run"),
    )
    .unwrap();

    let mut cloud = other_connection();
    cloud.connection_id = "new".to_string();
    save_at(&paths, &root, cloud, webdav_credentials()).unwrap();
    let (second, _) = load_at(&paths, &root).unwrap().unwrap();
    let vault = vault_of(&paths, &root);
    let second_backend = vault.backends[&second.connection_id].clone();
    crate::json_file::save_pretty(
        &paths.last_for_backend(&root, &vault, &second_backend),
        &saved_last("second-run"),
    )
    .unwrap();

    let list = backend_list_at(&paths, &root).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0]["connectionId"], second.connection_id);
    assert_eq!(list[0]["active"], true);
    assert_eq!(list[0]["last"]["at"], "second-run");
    assert_eq!(list[1]["connectionId"], first.connection_id);
    assert_eq!(list[1]["active"], false);
    assert_eq!(list[1]["last"]["at"], "first-run");
}
