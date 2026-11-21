#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use almanac_core::{
    config::Config,
    runtime::{self, BoardSnapshot, Runtime},
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, Window};

struct Shared(Arc<Mutex<Runtime>>);
fn require(window: &Window, label: &str) -> Result<(), String> {
    if window.label() == label {
        Ok(())
    } else {
        Err("Command is not available to this window".into())
    }
}
fn emit(app: &tauri::AppHandle, snapshot: &BoardSnapshot) {
    if let Err(error) = app.emit("board-snapshot", snapshot) {
        eprintln!("Could not deliver board state: {error}");
    }
}
#[tauri::command]
fn display_ready(window: Window, state: State<Shared>) -> Result<BoardSnapshot, String> {
    require(&window, "board")?;
    Ok(state.0.lock().map_err(|_| "Playback lock failed")?.ready())
}
#[tauri::command]
fn transition_complete(
    window: Window,
    state: State<Shared>,
    sequence: u64,
) -> Result<bool, String> {
    require(&window, "board")?;
    Ok(state
        .0
        .lock()
        .map_err(|_| "Playback lock failed")?
        .acknowledge(sequence))
}
#[tauri::command]
fn control_state(window: Window, state: State<Shared>) -> Result<serde_json::Value, String> {
    require(&window, "controls")?;
    Ok(state
        .0
        .lock()
        .map_err(|_| "Playback lock failed")?
        .control_state())
}
#[tauri::command]
async fn aircraft_history(
    window: Window,
    state: State<'_, Shared>,
    date: String,
) -> Result<almanac_core::aircraft_history::DailyAircraftHistory, String> {
    require(&window, "controls")?;
    let runtime = state.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        runtime
            .lock()
            .map_err(|_| "Playback lock failed")?
            .aircraft_history(&date)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn export_aircraft_history(
    window: Window,
    state: State<'_, Shared>,
    date: String,
) -> Result<String, String> {
    require(&window, "controls")?;
    let runtime = state.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        runtime
            .lock()
            .map_err(|_| "Playback lock failed")?
            .export_aircraft_history(&date)
            .map(|path| path.display().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn control(
    app: tauri::AppHandle,
    window: Window,
    state: State<Shared>,
    action: String,
    channel_id: Option<String>,
    enabled: Option<bool>,
) -> Result<(), String> {
    require(&window, "controls")?;
    let snapshot = {
        let mut runtime = state.0.lock().map_err(|_| "Playback lock failed")?;
        runtime.control(&action, channel_id.as_deref(), enabled)?;
        runtime.snapshot()
    };
    emit(&app, &snapshot);
    Ok(())
}
#[tauri::command]
fn playback(
    app: tauri::AppHandle,
    window: Window,
    state: State<Shared>,
    action: String,
) -> Result<BoardSnapshot, String> {
    require(&window, "board")?;
    if !matches!(action.as_str(), "previous" | "pause" | "resume" | "next") {
        return Err("Unsupported playback action".into());
    }
    let snapshot = {
        let mut runtime = state.0.lock().map_err(|_| "Playback lock failed")?;
        runtime.control(&action, None, None)?;
        runtime.snapshot()
    };
    emit(&app, &snapshot);
    Ok(snapshot)
}
#[tauri::command]
async fn open_controls(app: tauri::AppHandle, window: Window) -> Result<(), String> {
    require(&window, "board")?;
    if let Some(controls) = app.get_webview_window("controls") {
        controls.show().map_err(|e| e.to_string())?;
        controls.set_focus().map_err(|e| e.to_string())?;
    } else {
        WebviewWindowBuilder::new(&app, "controls", WebviewUrl::App("controls.html".into()))
            .title("Flappy Board · Channels")
            .inner_size(640., 800.)
            .build()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[tauri::command]
fn enter_fullscreen(window: Window) -> Result<(), String> {
    require(&window, "board")?;
    window.set_fullscreen(true).map_err(|e| e.to_string())
}
#[tauri::command]
fn leave_fullscreen(window: Window) -> Result<(), String> {
    require(&window, "board")?;
    window.set_fullscreen(false).map_err(|e| e.to_string())
}
#[tauri::command]
fn quit_app(app: tauri::AppHandle, window: Window) -> Result<(), String> {
    require(&window, "board")?;
    app.exit(0);
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            display_ready,
            transition_complete,
            control_state,
            aircraft_history,
            export_aircraft_history,
            control,
            playback,
            open_controls,
            enter_fullscreen,
            leave_fullscreen,
            quit_app
        ])
        .setup(|app| {
            let path = match std::env::var_os("FLAPPY_CONFIG") {
                Some(path) => PathBuf::from(path),
                None => app.path().app_config_dir()?.join("config.json"),
            };
            if !path.exists() {
                return Err(std::io::Error::other(format!(
                    "Create {} from almanac.example.json and choose display.rows and display.columns before starting",
                    path.display()
                )).into());
            }
            let config = Config::load(&path).map_err(std::io::Error::other)?;
            let runtime = Arc::new(Mutex::new(
                Runtime::open(config).map_err(std::io::Error::other)?,
            ));
            app.manage(Shared(runtime.clone()));
            let app_handle = app.handle().clone();
            let client = runtime::http_client().map_err(std::io::Error::other)?;
            tauri::async_runtime::spawn(async move {
                let mut ticker = tokio::time::interval(Duration::from_millis(250));
                ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                loop {
                    ticker.tick().await;
                    let (snapshot, refresh, aircraft_location, route_request) = {
                        let mut runtime = runtime.lock().expect("playback state");
                        let snapshot = if runtime.tick() {
                            Some(runtime.snapshot())
                        } else {
                            None
                        };
                        (
                            snapshot,
                            runtime.begin_refresh(),
                            runtime.begin_aircraft_refresh(),
                            runtime.begin_route_refresh(),
                        )
                    };
                    if let Some(snapshot) = snapshot {
                        emit(&app_handle, &snapshot);
                    }
                    if let Some(request) = refresh {
                        let runtime = runtime.clone();
                        let client = client.clone();
                        tauri::async_runtime::spawn(async move {
                            let result = request.run(&client).await;
                            runtime
                                .lock()
                                .expect("playback state")
                                .finish_refresh(result);
                        });
                    }
                    if let Some(location) = aircraft_location {
                        let runtime = runtime.clone();
                        let client = client.clone();
                        tauri::async_runtime::spawn(async move {
                            let result =
                                almanac_core::aircraft::fetch_aircraft(&client, &location).await;
                            runtime
                                .lock()
                                .expect("playback state")
                                .finish_aircraft_refresh(result);
                        });
                    }
                    if let Some(request) = route_request {
                        let runtime = runtime.clone();
                        let client = client.clone();
                        tauri::async_runtime::spawn(async move {
                            let result = request.run(&client).await;
                            runtime.lock().expect("playback state").finish_route_refresh(result);
                        });
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "board" && matches!(event, tauri::WindowEvent::Destroyed) {
                window.app_handle().exit(0);
            }
        })
        .run(tauri::generate_context!())
        .expect("Flappy Board could not start");
}
