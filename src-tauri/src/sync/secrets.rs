//! Where a connection's credentials live: the OS keychain (Windows
//! Credential Manager, the macOS login keychain, the Secret Service on Linux)
//! when one answers, and the secrets file otherwise. The file stays the source
//! of truth for anything the keychain refused, so a machine with no keychain
//! behaves as before.
//!
//! Mobile has no keychain here: the app's own storage is the platform's
//! sandbox, and `keyring` supports neither platform.

use super::store::{Credentials, VaultSecret};
use std::sync::OnceLock;

pub trait SecretBackend: Send + Sync {
    /// Stores one JSON value. False when there is no keychain to store it in.
    fn put(&self, key: &str, value: &str) -> bool;
    fn get(&self, key: &str) -> Option<String>;
    fn delete(&self, key: &str);
}

/// No keychain: every value stays in the file.
struct NoKeychain;

impl SecretBackend for NoKeychain {
    fn put(&self, _key: &str, _value: &str) -> bool {
        false
    }
    fn get(&self, _key: &str) -> Option<String> {
        None
    }
    fn delete(&self, _key: &str) {}
}

#[cfg(desktop)]
struct EntryKeychain;

#[cfg(desktop)]
impl SecretBackend for EntryKeychain {
    fn put(&self, key: &str, value: &str) -> bool {
        match keyring::Entry::new(SERVICE, key) {
            Ok(entry) => entry.set_password(value).is_ok(),
            Err(_) => false,
        }
    }

    fn get(&self, key: &str) -> Option<String> {
        keyring::Entry::new(SERVICE, key).ok()?.get_password().ok()
    }

    fn delete(&self, key: &str) {
        if let Ok(entry) = keyring::Entry::new(SERVICE, key) {
            let _ = entry.delete_credential();
        }
    }
}

const SERVICE: &str = "Textus sync";
static BACKEND: OnceLock<Box<dyn SecretBackend>> = OnceLock::new();

/// Called once at startup: the keychain on desktop, nothing elsewhere. Tests
/// never call it, so the file path is what they exercise.
pub fn init() {
    #[cfg(desktop)]
    let backend: Box<dyn SecretBackend> = Box::new(EntryKeychain);
    #[cfg(not(desktop))]
    let backend: Box<dyn SecretBackend> = Box::new(NoKeychain);
    let _ = BACKEND.set(backend);
}

fn backend() -> &'static dyn SecretBackend {
    BACKEND
        .get()
        .map(|backend| backend.as_ref())
        .unwrap_or(&NoKeychain)
}

fn connection_key(id: &str) -> String {
    format!("connection:{id}")
}

fn vault_key(id: &str) -> String {
    format!("vault:{id}")
}

fn save_connection_on(backend: &dyn SecretBackend, id: &str, credentials: &Credentials) -> bool {
    let Ok(json) = serde_json::to_string(credentials) else {
        return false;
    };
    let key = connection_key(id);
    if backend.get(&key).as_deref() == Some(json.as_str()) {
        return true;
    }
    backend.put(&key, &json)
}

fn load_connection_on(backend: &dyn SecretBackend, id: &str) -> Option<Credentials> {
    let json = backend.get(&connection_key(id))?;
    serde_json::from_str(&json).ok()
}

fn save_vault_on(backend: &dyn SecretBackend, id: &str, secret: &VaultSecret) -> bool {
    let Ok(json) = serde_json::to_string(secret) else {
        return false;
    };
    let key = vault_key(id);
    if backend.get(&key).as_deref() == Some(json.as_str()) {
        return true;
    }
    backend.put(&key, &json)
}

fn load_vault_on(backend: &dyn SecretBackend, id: &str) -> Option<VaultSecret> {
    let json = backend.get(&vault_key(id))?;
    serde_json::from_str(&json).ok()
}

/// True when the keychain took the value, so the caller can leave it out of
/// the file.
pub fn save_connection(id: &str, credentials: &Credentials) -> bool {
    save_connection_on(backend(), id, credentials)
}

pub fn load_connection(id: &str) -> Option<Credentials> {
    load_connection_on(backend(), id)
}

pub fn save_vault(id: &str, secret: &VaultSecret) -> bool {
    save_vault_on(backend(), id, secret)
}

pub fn load_vault(id: &str) -> Option<VaultSecret> {
    load_vault_on(backend(), id)
}

pub fn forget_connection(id: &str) {
    backend().delete(&connection_key(id));
}

pub fn forget_vault(id: &str) {
    backend().delete(&vault_key(id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    struct Memory(Mutex<HashMap<String, String>>);

    impl SecretBackend for Memory {
        fn put(&self, key: &str, value: &str) -> bool {
            self.0
                .lock()
                .unwrap()
                .insert(key.to_string(), value.to_string());
            true
        }
        fn get(&self, key: &str) -> Option<String> {
            self.0.lock().unwrap().get(key).cloned()
        }
        fn delete(&self, key: &str) {
            self.0.lock().unwrap().remove(key);
        }
    }

    #[test]
    fn connection_credentials_round_trip_and_forget() {
        let memory = Memory(Mutex::new(HashMap::new()));
        let credentials = Credentials {
            username: "user".to_string(),
            password: "pass".to_string(),
            ..Credentials::default()
        };
        assert!(save_connection_on(&memory, "c1", &credentials));
        let loaded = load_connection_on(&memory, "c1").unwrap();
        assert_eq!(loaded.username, "user");
        assert_eq!(loaded.password, "pass");
        memory.delete(&connection_key("c1"));
        assert!(load_connection_on(&memory, "c1").is_none());
    }

    #[test]
    fn vault_secret_round_trips() {
        let memory = Memory(Mutex::new(HashMap::new()));
        let secret = VaultSecret {
            sync_password: "correct horse".to_string(),
            pin: "abc".to_string(),
        };
        assert!(save_vault_on(&memory, "v1", &secret));
        assert_eq!(
            load_vault_on(&memory, "v1").unwrap().sync_password,
            "correct horse"
        );
    }

    #[test]
    fn without_a_keychain_nothing_is_stored() {
        let none = NoKeychain;
        let credentials = Credentials {
            username: "user".to_string(),
            ..Credentials::default()
        };
        assert!(!save_connection_on(&none, "c1", &credentials));
        assert!(load_connection_on(&none, "c1").is_none());
    }
}

#[cfg(test)]
mod keychain_tests {
    use super::*;

    #[test]
    #[ignore = "talks to the OS keychain; run by hand on a desktop"]
    fn the_os_keychain_round_trips() {
        #[cfg(desktop)]
        {
            let backend = EntryKeychain;
            let credentials = Credentials {
                username: "textus-test".to_string(),
                password: "secret".to_string(),
                ..Credentials::default()
            };
            assert!(save_connection_on(
                &backend,
                "textus-keychain-test",
                &credentials
            ));
            assert_eq!(
                load_connection_on(&backend, "textus-keychain-test")
                    .unwrap()
                    .password,
                "secret"
            );
            backend.delete(&connection_key("textus-keychain-test"));
            assert!(load_connection_on(&backend, "textus-keychain-test").is_none());
        }
    }
}
