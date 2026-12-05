mod accounts;
mod aggregate;
mod jira;

use accounts::{AccountManager, AccountsState, OsKeyringStore};
use aggregate::{Dashboard, Sprint};
use futures::{StreamExt, stream};
use jira::{Board, Credentials, Jira, SprintInfo};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Manager, State};

struct AppState {
    accounts: Mutex<Option<AccountManager<OsKeyringStore>>>,
    jira: Mutex<Option<Jira>>,
    /// Incremented on every account switch/logout so in-flight requests can never pollute the new account's cache.
    generation: AtomicU64,
    /// Outer None = not detected yet; inner None = no story points field on this site.
    sp_field: Mutex<Option<Option<String>>>,
    sprints: Mutex<HashMap<u64, Sprint>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            accounts: Mutex::new(None),
            jira: Mutex::new(None),
            generation: AtomicU64::new(0),
            sp_field: Mutex::new(None),
            sprints: Mutex::new(HashMap::new()),
        }
    }
}

type Res<T> = Result<T, String>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn with_manager<T>(
    app: &AppHandle,
    state: &AppState,
    f: impl FnOnce(&mut AccountManager<OsKeyringStore>) -> Res<T>,
) -> Res<T> {
    let mut guard = lock(&state.accounts);
    if guard.is_none() {
        let dir = app
            .path()
            .app_data_dir()
            .map_err(|e| format!("Dossier de configuration introuvable : {e}"))?;
        *guard = Some(AccountManager::load(dir, OsKeyringStore));
    }
    f(guard.as_mut().expect("manager initialized"))
}

fn client(state: &AppState) -> Res<(Jira, u64)> {
    let epoch = state.generation.load(Ordering::Acquire);
    let jira = lock(&state.jira)
        .clone()
        .ok_or_else(|| "AUTH: pas encore configuré".to_string())?;
    Ok((jira, epoch))
}

fn reset(state: &AppState, jira: Option<Jira>) {
    state.generation.fetch_add(1, Ordering::AcqRel);
    *lock(&state.jira) = jira;
    *lock(&state.sp_field) = None;
    lock(&state.sprints).clear();
}

/// Returns all saved accounts and hydrates the active account's Jira client from the OS keyring.
#[tauri::command]
fn list_accounts(app: AppHandle, state: State<'_, AppState>) -> Res<AccountsState> {
    let (accounts_state, active_creds) = with_manager(&app, &state, |mgr| {
        let creds = mgr.active_credentials().ok().flatten();
        Ok((mgr.state(), creds))
    })?;

    if lock(&state.jira).is_none()
        && let Some(creds) = active_creds
        && let Ok(jira) = Jira::new(creds)
    {
        reset(&state, Some(jira));
    }
    Ok(accounts_state)
}

#[tauri::command]
async fn add_account(
    app: AppHandle,
    state: State<'_, AppState>,
    base_url: String,
    email: String,
    token: String,
    label: Option<String>,
) -> Res<AccountsState> {
    let jira = Jira::new(Credentials {
        base_url,
        email,
        token,
    })?;
    let identity = jira.myself().await?;
    let creds = jira.credentials().clone();

    let accounts_state = with_manager(&app, &state, |mgr| {
        mgr.upsert(
            creds.base_url,
            creds.email,
            creds.token,
            identity.display_name,
            identity.avatar_url,
            label,
        )?;
        Ok(mgr.state())
    })?;

    reset(&state, Some(jira));
    Ok(accounts_state)
}

#[tauri::command]
fn switch_account(app: AppHandle, state: State<'_, AppState>, id: String) -> Res<AccountsState> {
    let (accounts_state, creds) = with_manager(&app, &state, |mgr| {
        let creds = mgr.switch(&id)?;
        Ok((mgr.state(), creds))
    })?;
    let jira = Jira::new(creds)?;
    reset(&state, Some(jira));
    Ok(accounts_state)
}

#[tauri::command]
fn rename_account(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    label: Option<String>,
) -> Res<AccountsState> {
    with_manager(&app, &state, |mgr| mgr.rename(&id, label))
}

#[tauri::command]
fn remove_account(app: AppHandle, state: State<'_, AppState>, id: String) -> Res<AccountsState> {
    let (accounts_state, next_creds) = with_manager(&app, &state, |mgr| mgr.remove(&id))?;
    let next_jira = next_creds.and_then(|c| Jira::new(c).ok());
    reset(&state, next_jira);
    Ok(accounts_state)
}

#[tauri::command]
async fn list_boards(state: State<'_, AppState>) -> Res<Vec<Board>> {
    let (jira, _) = client(&state)?;
    jira.boards().await
}

#[tauri::command]
async fn list_sprints(state: State<'_, AppState>, board_id: u64) -> Res<Vec<SprintInfo>> {
    let (jira, _) = client(&state)?;
    jira.sprints(board_id).await
}

#[tauri::command]
async fn load_dashboard(
    state: State<'_, AppState>,
    sprint_ids: Vec<u64>,
    dates_only: bool,
    person: Option<String>,
) -> Res<Dashboard> {
    let (jira, epoch) = client(&state)?;
    let cached = lock(&state.sp_field).clone();
    let sp_field = match cached {
        Some(f) => f,
        None => {
            let f = jira.story_points_field().await?;
            if state.generation.load(Ordering::Acquire) != epoch {
                return Err("Compte modifié pendant le chargement".into());
            }
            *lock(&state.sp_field) = Some(f.clone());
            f
        }
    };

    let missing: Vec<u64> = {
        let cache = lock(&state.sprints);
        sprint_ids
            .iter()
            .copied()
            .filter(|id| !cache.contains_key(id))
            .collect()
    };

    if !missing.is_empty() {
        let fetched: Vec<Res<(u64, Sprint)>> = stream::iter(missing)
            .map(|id| {
                let j = jira.clone();
                let sp = sp_field.clone();
                async move { j.sprint(id, sp.as_deref()).await.map(|s| (id, s)) }
            })
            .buffer_unordered(4)
            .collect()
            .await;

        if state.generation.load(Ordering::Acquire) != epoch {
            return Err("Compte modifié pendant le chargement".into());
        }

        let mut cache = lock(&state.sprints);
        for item in fetched {
            let (id, sprint) = item?;
            cache.insert(id, sprint);
        }
    }

    if state.generation.load(Ordering::Acquire) != epoch {
        return Err("Compte modifié pendant le chargement".into());
    }

    let cache = lock(&state.sprints);
    let mut sprints: Vec<Sprint> = sprint_ids
        .iter()
        .filter_map(|id| cache.get(id).cloned())
        .collect();
    sprints.sort_by_key(|s| s.start);
    Ok(aggregate::build(&sprints, dates_only, person.as_deref()))
}

#[tauri::command]
fn refresh(state: State<'_, AppState>) {
    lock(&state.sprints).clear();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            list_accounts,
            add_account,
            switch_account,
            rename_account,
            remove_account,
            list_boards,
            list_sprints,
            load_dashboard,
            refresh
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod live {
    /// Hits the real Jira saved in the keyring: `cargo test -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn whole_flow_against_saved_jira() {
        let dir = dirs_fallback();
        let mgr = super::AccountManager::load(dir, super::OsKeyringStore);
        let creds = mgr
            .active_credentials()
            .unwrap()
            .expect("no active account saved");
        let jira = super::Jira::new(creds).unwrap();
        tauri::async_runtime::block_on(async {
            let boards = jira.boards().await.unwrap();
            assert!(!boards.is_empty(), "no board with sprints");
            let sprints = jira.sprints(boards[0].id).await.unwrap();
            let sp = jira.story_points_field().await.unwrap();
            let mut loaded = vec![];
            for s in &sprints {
                loaded.push(jira.sprint(s.id, sp.as_deref()).await.unwrap());
            }
            let d = crate::aggregate::build(&loaded, false, None);
            println!(
                "boards={} sprints={} sp_field={sp:?}\n{:#?}",
                boards.len(),
                sprints.len(),
                d.kpi
            );
            for p in &d.people {
                println!("{}: {:.1} h, {} pts", p.person.name, p.hours, p.points);
            }
        });
    }

    fn dirs_fallback() -> std::path::PathBuf {
        std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(std::env::temp_dir)
            .join("dev.jilog.app")
    }
}
