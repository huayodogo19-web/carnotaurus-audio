use serde::Serialize;
use tauri::State;
use crate::state::AppState;

#[derive(Serialize, Clone)]
pub struct MediaState {
    status: String,
    title: String,
    artist: String,
    album: String,
    art_url: String,
    player: String,
    players: Vec<String>,
    selected_player: String,
    volume: u32,
    muted: bool,
    has_player: bool,
    position: f64,
    duration: f64,
}

fn empty_media_state() -> MediaState {
    MediaState {
        status: "Stopped".to_string(),
        title: String::new(),
        artist: String::new(),
        album: String::new(),
        art_url: String::new(),
        player: String::new(),
        players: Vec::new(),
        selected_player: String::new(),
        volume: 100,
        muted: false,
        has_player: false,
        position: 0.0,
        duration: 0.0,
    }
}

#[tauri::command]
pub fn get_media_state(_state: State<AppState>) -> MediaState {
    empty_media_state()
}

#[tauri::command]
pub fn set_media_player(_state: State<AppState>, _player: String) -> MediaState {
    empty_media_state()
}

#[tauri::command]
pub fn media_control(_state: State<AppState>, _action: String) -> MediaState {
    empty_media_state()
}

#[tauri::command]
pub fn media_seek(_state: State<AppState>, _seconds: f64) -> MediaState {
    empty_media_state()
}

#[tauri::command]
pub fn set_system_volume(_state: State<AppState>, _percent: u32) -> MediaState {
    empty_media_state()
}

#[tauri::command]
pub fn toggle_system_mute(_state: State<AppState>) -> MediaState {
    empty_media_state()
}
