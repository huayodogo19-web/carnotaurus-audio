use std::path::PathBuf;
use std::process::{Child};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, State};
use crate::state::{AppState};

#[allow(dead_code)]
pub(crate) fn cava_config_path() -> PathBuf {
    if let Ok(runtime) = std::env::var("XDG_RUNTIME_DIR") {
        if !runtime.is_empty() {
            return PathBuf::from(runtime).join("trex-cava.conf");
        }
    }
    PathBuf::from("/tmp/trex-cava.conf")
}

pub(crate) fn stop_visualizer_inner(running: &Arc<AtomicBool>, child_slot: &Arc<Mutex<Option<Child>>>) {
    running.store(false, Ordering::SeqCst);
    if let Ok(mut guard) = child_slot.lock() {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[tauri::command]
pub fn set_visualizer_active(app: AppHandle, state: State<AppState>, active: bool) { let _ = (app, state, active); }
