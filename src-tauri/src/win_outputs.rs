use serde::Serialize;
use tauri::AppHandle;

use crate::state::AppState;

#[derive(Serialize, Clone)]
pub struct AudioOutputDevice {
    name: String,
    description: String,
}

#[derive(Serialize, Clone)]
pub struct AudioOutputsState {
    outputs: Vec<AudioOutputDevice>,
    active: String,
}

fn query_audio_outputs() -> AudioOutputsState {
    let (items, active) = crate::pw_node::list_windows_outputs();
    let outputs = items
        .into_iter()
        .map(|(name, description)| AudioOutputDevice { name, description })
        .collect();
    AudioOutputsState { outputs, active }
}

#[tauri::command]
pub fn list_audio_outputs() -> AudioOutputsState {
    query_audio_outputs()
}

#[tauri::command]
pub fn set_audio_output(sink_name: String) -> AudioOutputsState {
    crate::pw_node::select_windows_output(sink_name);
    query_audio_outputs()
}

pub(crate) fn sync_call_bypass(_state: &AppState) {}

pub(crate) fn start_call_bypass_monitor(_app: AppHandle) {}
