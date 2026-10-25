mod aggregate;
mod jira;

use aggregate::{Dashboard, Sprint};
use jira::{Board, Credentials, Jira, SprintInfo};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;

const KEYRING_SERVICE: &str = "jilog";
const KEYRING_USER: &str = "jira";

#[derive(Default)]
struct AppState {
    jira: Mutex<Option<Jira>>,
    /// Outer None = not detected yet; inner None = no story points field on this site.
    sp_field: Mutex<Option<Option<String>>>,
    sprints: Mutex<HashMap<u64, Sprint>>,
}

type Res<T> = Result<T, String>;

fn entry() -> Res<keyring::Entry> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER).map_err(|e| format!("Trousseau indisponible : {e}"))
}

fn client(state: &AppState) -> Res<Jira> {
    state.jira.lock().unwrap().clone().ok_or_else(|| "AUTH: pas encore configuré".into())
}

fn reset(state: &AppState, jira: Option<Jira>) {
    *state.jira.lock().unwrap() = jira;
    *state.sp_field.lock().unwrap() = None;
    state.sprints.lock().unwrap().clear();
}

/// Loads saved credentials from the OS keyring; returns the Jira site URL if any.
#[tauri::command]
fn saved_site(state: State<'_, AppState>) -> Option<String> {
    if let Ok(j) = client(&state) {
        return Some(j.credentials().base_url.clone());
    }
    let creds: Credentials = serde_json::from_str(&entry().ok()?.get_password().ok()?).ok()?;
    let jira = Jira::new(creds);
    let site = jira.credentials().base_url.clone();
    reset(&state, Some(jira));
    Some(site)
}

#[tauri::command]
async fn save_credentials(state: State<'_, AppState>, base_url: String, email: String, token: String) -> Res<String> {
    let jira = Jira::new(Credentials { base_url, email: email.trim().into(), token: token.trim().into() });
    let me = jira.myself().await?;
    let json = serde_json::to_string(jira.credentials()).unwrap();
    entry()?.set_password(&json).map_err(|e| format!("Impossible d'enregistrer dans le trousseau : {e}"))?;
    reset(&state, Some(jira));
    Ok(me)
}

#[tauri::command]
fn forget_credentials(state: State<'_, AppState>) {
    if let Ok(e) = entry() {
        let _ = e.delete_credential();
    }
    reset(&state, None);
}

#[tauri::command]
async fn list_boards(state: State<'_, AppState>) -> Res<Vec<Board>> {
    client(&state)?.boards().await
}

#[tauri::command]
async fn list_sprints(state: State<'_, AppState>, board_id: u64) -> Res<Vec<SprintInfo>> {
    client(&state)?.sprints(board_id).await
}

#[tauri::command]
async fn load_dashboard(state: State<'_, AppState>, sprint_ids: Vec<u64>, dates_only: bool, person: Option<String>) -> Res<Dashboard> {
    let jira = client(&state)?;
    let cached = state.sp_field.lock().unwrap().clone();
    let sp_field = match cached {
        Some(f) => f,
        None => {
            let f = jira.story_points_field().await?;
            *state.sp_field.lock().unwrap() = Some(f.clone());
            f
        }
    };

    let missing: Vec<u64> = {
        let cache = state.sprints.lock().unwrap();
        sprint_ids.iter().copied().filter(|id| !cache.contains_key(id)).collect()
    };
    for id in missing {
        let s = jira.sprint(id, sp_field.as_deref()).await?;
        state.sprints.lock().unwrap().insert(id, s);
    }

    let cache = state.sprints.lock().unwrap();
    let mut sprints: Vec<Sprint> = sprint_ids.iter().filter_map(|id| cache.get(id).cloned()).collect();
    sprints.sort_by_key(|s| s.start);
    Ok(aggregate::build(&sprints, dates_only, person.as_deref()))
}

#[tauri::command]
fn refresh(state: State<'_, AppState>) {
    state.sprints.lock().unwrap().clear();
}

#[cfg(test)]
mod live {
    /// Hits the real Jira saved in the keyring: `cargo test -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn whole_flow_against_saved_jira() {
        let creds: super::Credentials = serde_json::from_str(&super::entry().unwrap().get_password().unwrap()).unwrap();
        let jira = super::Jira::new(creds);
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
            println!("boards={} sprints={} sp_field={sp:?}\n{:#?}", boards.len(), sprints.len(), d.kpi);
            for p in &d.people {
                println!("{}: {:.1} h, {} pts", p.person.name, p.hours, p.points);
            }
        });
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![saved_site, save_credentials, forget_credentials, list_boards, list_sprints, load_dashboard, refresh])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
