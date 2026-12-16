use std::os::windows::process::CommandExt;
use std::process::Command;
use tauri::{AppHandle, State};

use crate::dsp::chain::PersistedConfig;
use crate::state::{AppState, snapshot_save_emit};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "CarnotaurusAudio";

pub(crate) fn sync_autostart_file(enabled: bool) {
    if enabled {
        let exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        if exe.is_empty() {
            return;
        }
        let quoted = format!("{}", exe);
        let _ = Command::new("reg")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["add", RUN_KEY, "/v", VALUE_NAME, "/t", "REG_SZ", "/d", &quoted, "/f"])
            .output();
    } else {
        let _ = Command::new("reg")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["delete", RUN_KEY, "/v", VALUE_NAME, "/f"])
            .output();
    }
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, state: State<AppState>, enabled: bool) -> PersistedConfig {
    *state.autostart.lock().unwrap() = enabled;
    sync_autostart_file(enabled);
    snapshot_save_emit(&app, &state)
}
