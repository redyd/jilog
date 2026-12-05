//! Multi-account metadata persistence and isolated OS keyring secret storage.
//!
//! Security model:
//! - API tokens are stored exclusively in the OS keyring, one entry per account (`account:<id>`).
//! - Non-sensitive metadata (`id`, `label`, `baseUrl`, `email`, `displayName`, `avatarUrl`, `activeId`)
//!   is stored in `accounts.json` inside Tauri's app data directory with owner-only permissions (`0600` on Unix).
//! - Legacy v0.1 single-account keyring entries (`jilog` / `jira`) are migrated automatically on first load.

use crate::jira::{Credentials, normalize_base_url};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const KEYRING_SERVICE: &str = "jilog";
const LEGACY_KEYRING_USER: &str = "jira";
const ACCOUNTS_FILE: &str = "accounts.json";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AccountMeta {
    pub id: String,
    pub label: Option<String>,
    pub base_url: String,
    pub email: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AccountsState {
    pub active_id: Option<String>,
    pub accounts: Vec<AccountMeta>,
}

pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, String>;
    fn set(&self, key: &str, secret: &str) -> Result<(), String>;
    fn delete(&self, key: &str) -> Result<(), String>;
}

#[derive(Default)]
pub struct OsKeyringStore;

impl OsKeyringStore {
    fn entry(key: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new(KEYRING_SERVICE, key).map_err(|e| format!("Trousseau indisponible : {e}"))
    }
}

impl SecretStore for OsKeyringStore {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        match Self::entry(key)?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(format!("Impossible de lire le trousseau : {e}")),
        }
    }

    fn set(&self, key: &str, secret: &str) -> Result<(), String> {
        Self::entry(key)?
            .set_password(secret)
            .map_err(|e| format!("Impossible d'enregistrer dans le trousseau : {e}"))
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        match Self::entry(key)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("Impossible de supprimer du trousseau : {e}")),
        }
    }
}

fn account_key(id: &str) -> String {
    format!("account:{id}")
}

fn clean_label(label: Option<String>) -> Option<String> {
    label.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

fn fallback_display_name(email: &str) -> String {
    let local = email.split('@').next().unwrap_or(email).trim();
    if local.is_empty() {
        email.to_string()
    } else {
        local.to_string()
    }
}

pub struct AccountManager<S: SecretStore = OsKeyringStore> {
    path: PathBuf,
    store: S,
    state: AccountsState,
}

impl<S: SecretStore> AccountManager<S> {
    pub fn load(data_dir: PathBuf, store: S) -> Self {
        let path = data_dir.join(ACCOUNTS_FILE);
        let state = read_state(&path).unwrap_or_default();
        let mut mgr = Self { path, store, state };
        if mgr.state.accounts.is_empty() {
            mgr.migrate_legacy();
        }
        mgr.ensure_valid_active();
        mgr
    }

    pub fn state(&self) -> AccountsState {
        self.state.clone()
    }

    pub fn active_credentials(&self) -> Result<Option<Credentials>, String> {
        let Some(id) = self.state.active_id.as_deref() else {
            return Ok(None);
        };
        let Some(meta) = self.state.accounts.iter().find(|a| a.id == id) else {
            return Ok(None);
        };
        let Some(token) = self.store.get(&account_key(id))? else {
            return Ok(None);
        };
        Ok(Some(Credentials {
            base_url: meta.base_url.clone(),
            email: meta.email.clone(),
            token,
        }))
    }

    pub fn upsert(
        &mut self,
        base_url: String,
        email: String,
        token: String,
        display_name: String,
        avatar_url: Option<String>,
        label: Option<String>,
    ) -> Result<AccountMeta, String> {
        let normalized_url = normalize_base_url(&base_url)?;
        let email = email.trim().to_string();
        let token = token.trim().to_string();
        let label = clean_label(label);

        let existing_idx = self.state.accounts.iter().position(|a| {
            a.base_url.eq_ignore_ascii_case(&normalized_url) && a.email.eq_ignore_ascii_case(&email)
        });

        let id = match existing_idx {
            Some(i) => self.state.accounts[i].id.clone(),
            None => uuid::Uuid::new_v4().to_string(),
        };

        // Store the secret first so metadata is never written without its token.
        self.store.set(&account_key(&id), &token)?;

        let meta = AccountMeta {
            id: id.clone(),
            label: match (label, existing_idx) {
                (Some(l), _) => Some(l),
                (None, Some(i)) => self.state.accounts[i].label.clone(),
                (None, None) => None,
            },
            base_url: normalized_url,
            email,
            display_name,
            avatar_url,
        };

        match existing_idx {
            Some(i) => self.state.accounts[i] = meta.clone(),
            None => self.state.accounts.push(meta.clone()),
        }
        self.state.active_id = Some(id);
        self.persist()?;
        Ok(meta)
    }

    pub fn switch(&mut self, id: &str) -> Result<Credentials, String> {
        let meta = self
            .state
            .accounts
            .iter()
            .find(|a| a.id == id)
            .cloned()
            .ok_or_else(|| "Compte introuvable".to_string())?;
        let token = self
            .store
            .get(&account_key(id))?
            .ok_or_else(|| "AUTH: token introuvable dans le trousseau pour ce compte".to_string())?;

        self.state.active_id = Some(meta.id);
        self.persist()?;
        Ok(Credentials {
            base_url: meta.base_url,
            email: meta.email,
            token,
        })
    }

    pub fn rename(&mut self, id: &str, label: Option<String>) -> Result<AccountsState, String> {
        let account = self
            .state
            .accounts
            .iter_mut()
            .find(|a| a.id == id)
            .ok_or_else(|| "Compte introuvable".to_string())?;
        account.label = clean_label(label);
        self.persist()?;
        Ok(self.state.clone())
    }

    pub fn remove(&mut self, id: &str) -> Result<(AccountsState, Option<Credentials>), String> {
        let Some(pos) = self.state.accounts.iter().position(|a| a.id == id) else {
            return Err("Compte introuvable".into());
        };
        // Delete secret from the OS keyring before updating metadata.
        self.store.delete(&account_key(id))?;
        self.state.accounts.remove(pos);

        if self.state.active_id.as_deref() == Some(id) {
            self.state.active_id = self.state.accounts.first().map(|a| a.id.clone());
        }
        self.persist()?;
        let next_creds = self.active_credentials()?;
        Ok((self.state.clone(), next_creds))
    }

    fn ensure_valid_active(&mut self) {
        let valid = self
            .state
            .active_id
            .as_deref()
            .is_some_and(|id| self.state.accounts.iter().any(|a| a.id == id));
        if !valid {
            self.state.active_id = self.state.accounts.first().map(|a| a.id.clone());
        }
    }

    fn migrate_legacy(&mut self) {
        let Ok(Some(raw)) = self.store.get(LEGACY_KEYRING_USER) else {
            return;
        };
        let Ok(creds) = serde_json::from_str::<Credentials>(&raw) else {
            return;
        };
        let Ok(base_url) = normalize_base_url(&creds.base_url) else {
            return;
        };
        let id = uuid::Uuid::new_v4().to_string();
        if self.store.set(&account_key(&id), creds.token.trim()).is_err() {
            return;
        }
        let meta = AccountMeta {
            id: id.clone(),
            label: None,
            base_url,
            display_name: fallback_display_name(&creds.email),
            email: creds.email.trim().to_string(),
            avatar_url: None,
        };
        self.state.accounts.push(meta);
        self.state.active_id = Some(id);
        if self.persist().is_ok() {
            let _ = self.store.delete(LEGACY_KEYRING_USER);
        }
    }

    fn persist(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            create_private_dir(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.state)
            .map_err(|e| format!("Sérialisation des comptes impossible : {e}"))?;
        let tmp = self.path.with_extension("json.tmp");
        write_private_file(&tmp, json.as_bytes())?;
        fs::rename(&tmp, &self.path)
            .map_err(|e| format!("Impossible d'enregistrer les comptes : {e}"))?;
        Ok(())
    }
}

fn read_state(path: &Path) -> Option<AccountsState> {
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn create_private_dir(dir: &Path) -> Result<(), String> {
    if !dir.exists() {
        fs::create_dir_all(dir)
            .map_err(|e| format!("Impossible de créer le dossier de configuration : {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
        }
    }
    Ok(())
}

fn write_private_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts
        .open(path)
        .map_err(|e| format!("Impossible d'écrire les comptes : {e}"))?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("Impossible d'écrire les comptes : {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct MemorySecretStore {
        map: Mutex<HashMap<String, String>>,
    }

    impl MemorySecretStore {
        fn with_legacy(creds: &Credentials) -> Self {
            let s = Self::default();
            s.map
                .lock()
                .unwrap()
                .insert(LEGACY_KEYRING_USER.into(), serde_json::to_string(creds).unwrap());
            s
        }

        fn len(&self) -> usize {
            self.map.lock().unwrap().len()
        }
    }

    impl SecretStore for MemorySecretStore {
        fn get(&self, key: &str) -> Result<Option<String>, String> {
            Ok(self.map.lock().unwrap().get(key).cloned())
        }
        fn set(&self, key: &str, secret: &str) -> Result<(), String> {
            self.map.lock().unwrap().insert(key.into(), secret.into());
            Ok(())
        }
        fn delete(&self, key: &str) -> Result<(), String> {
            self.map.lock().unwrap().remove(key);
            Ok(())
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("jilog-test-{name}-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn upsert_switch_rename_and_remove() {
        let dir = temp_dir("flow");
        let mut mgr = AccountManager::load(dir.clone(), MemorySecretStore::default());
        assert!(mgr.state().accounts.is_empty());

        let a1 = mgr
            .upsert(
                "team-a.atlassian.net".into(),
                "alice@a.com".into(),
                "tok-a1".into(),
                "Alice A".into(),
                None,
                Some("Client A".into()),
            )
            .unwrap();
        let a2 = mgr
            .upsert(
                "https://team-b.atlassian.net/".into(),
                "alice@b.com".into(),
                "tok-b1".into(),
                "Alice B".into(),
                Some("https://example.com/a.png".into()),
                None,
            )
            .unwrap();

        assert_eq!(mgr.state().accounts.len(), 2);
        assert_eq!(mgr.state().active_id.as_deref(), Some(a2.id.as_str()));
        assert_eq!(mgr.active_credentials().unwrap().unwrap().token, "tok-b1");

        // Re-adding same account deduplicates and updates token while preserving label.
        let a1_updated = mgr
            .upsert(
                "https://TEAM-A.atlassian.net".into(),
                "ALICE@a.com".into(),
                "tok-a2".into(),
                "Alice Updated".into(),
                None,
                None,
            )
            .unwrap();
        assert_eq!(a1_updated.id, a1.id);
        assert_eq!(a1_updated.label.as_deref(), Some("Client A"));
        assert_eq!(mgr.state().accounts.len(), 2);
        assert_eq!(mgr.active_credentials().unwrap().unwrap().token, "tok-a2");

        // Switch back to a2.
        let creds = mgr.switch(&a2.id).unwrap();
        assert_eq!(creds.token, "tok-b1");

        // Rename a2.
        let st = mgr.rename(&a2.id, Some("  Perso ".into())).unwrap();
        assert_eq!(
            st.accounts.iter().find(|a| a.id == a2.id).unwrap().label.as_deref(),
            Some("Perso")
        );

        // Remove active account (a2) -> falls back to a1 and deletes a2's secret.
        let (st, next) = mgr.remove(&a2.id).unwrap();
        assert_eq!(st.accounts.len(), 1);
        assert_eq!(st.active_id.as_deref(), Some(a1.id.as_str()));
        assert_eq!(next.unwrap().token, "tok-a2");
        assert_eq!(mgr.store.len(), 1);

        // Remove last account -> empty state & 0 secrets.
        let (st, next) = mgr.remove(&a1.id).unwrap();
        assert!(st.accounts.is_empty());
        assert!(st.active_id.is_none());
        assert!(next.is_none());
        assert_eq!(mgr.store.len(), 0);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_legacy_single_account_entry() {
        let dir = temp_dir("legacy");
        let legacy = Credentials {
            base_url: "legacy.atlassian.net".into(),
            email: "dev@legacy.io".into(),
            token: "secret-legacy-token".into(),
        };
        let mgr = AccountManager::load(dir.clone(), MemorySecretStore::with_legacy(&legacy));
        assert_eq!(mgr.state().accounts.len(), 1);
        assert_eq!(mgr.state().accounts[0].base_url, "https://legacy.atlassian.net");
        assert_eq!(mgr.state().accounts[0].display_name, "dev");
        assert_eq!(mgr.active_credentials().unwrap().unwrap().token, "secret-legacy-token");
        // Legacy key was removed after migration.
        assert!(mgr.store.get(LEGACY_KEYRING_USER).unwrap().is_none());

        let _ = fs::remove_dir_all(&dir);
    }
}
