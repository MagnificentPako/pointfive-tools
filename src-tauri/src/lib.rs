mod auth;
mod config;
mod error;
mod http;
mod jobs;
mod tools;

use auth::Auth;
use config::{CredentialStatus, Credentials};
use error::CredentialKind;
use jobs::{Jobs, RunMode, Tool};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

// Credential values only ever flow into the backend. The webview can see
// whether a value is set, but never reads it back.
#[tauri::command]
fn credential_status(credentials: State<Credentials>) -> CredentialStatus {
    credentials.status()
}

#[tauri::command]
fn save_credential(
    credentials: State<Credentials>,
    kind: CredentialKind,
    value: String,
) -> Result<(), String> {
    credentials.save(kind, &value)
}

/// Signs in with Discord in the browser; resolves once the person is back.
#[tauri::command]
async fn sign_in(
    app: AppHandle,
    auth: State<'_, Auth>,
    credentials: State<'_, Credentials>,
) -> Result<(), String> {
    let http = http::client().map_err(|error| error.to_string())?;
    auth.sign_in(&http, &credentials, |url| {
        app.opener()
            .open_url(url, None::<&str>)
            .map_err(|error| error.to_string())
    })
    .await
}

#[tauri::command]
fn start_tool(
    app: AppHandle,
    jobs: State<Jobs>,
    tool: Tool,
    mode: RunMode,
) -> Result<(), String> {
    jobs.start(&app, tool, mode)
}

#[tauri::command]
fn stop_tool(app: AppHandle, jobs: State<Jobs>, tool: Tool) {
    jobs.stop(&app, tool)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Jobs::default())
        .manage(Auth::default())
        .setup(|app| {
            let config_dir = app.path().app_config_dir()?;
            app.manage(Credentials::load(config_dir)?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            credential_status,
            save_credential,
            sign_in,
            start_tool,
            stop_tool
        ])
        .run(tauri::generate_context!())
        .expect("error while running BPL Tools");
}
