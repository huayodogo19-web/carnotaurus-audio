pub mod dsp;

#[cfg(target_os = "linux")]
pub mod pw_node;
#[cfg(windows)]
#[path = "win_audio.rs"]
pub mod pw_node;

#[cfg(target_os = "linux")]
mod autostart;
#[cfg(windows)]
#[path = "win_autostart.rs"]
mod autostart;

mod commands;

#[cfg(target_os = "linux")]
mod ipc;

#[cfg(target_os = "linux")]
mod media;
#[cfg(windows)]
#[path = "win_media.rs"]
mod media;

#[cfg(target_os = "linux")]
mod outputs;
#[cfg(windows)]
#[path = "win_outputs.rs"]
mod outputs;

mod state;
mod updates;
mod visualizer;

pub use state::socket_path;

use std::collections::HashSet;
use std::io::Write;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tauri::{Manager, WindowEvent};

use crate::autostart::sync_autostart_file;
use crate::dsp::chain::SharedDspState;
use crate::pw_node::AudioEngineHandle;
use crate::state::{load_config, AppState};
use crate::visualizer::stop_visualizer_inner;

#[cfg(target_os = "linux")]
use std::os::unix::net::UnixStream;
#[cfg(target_os = "linux")]
use crate::ipc::start_ipc_server;

#[cfg(windows)]
const WIN_INSTANCE_ADDR: &str = "127.0.0.1:47391";

#[cfg(windows)]
fn start_windows_instance_listener(app: tauri::AppHandle) {
    use std::io::BufRead;
    std::thread::spawn(move || {
        let Ok(listener) = std::net::TcpListener::bind(WIN_INSTANCE_ADDR) else {
            return;
        };
        for stream in listener.incoming().flatten() {
            let mut reader = std::io::BufReader::new(stream);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok() && line.trim() == "show" {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.unminimize();
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
        }
    });
}

#[cfg(windows)]
fn setup_windows_tray(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let show_i = MenuItem::with_id(app, "show", "Abrir Carnotaurus Audio", true, None::<&str>)?;
    let toggle_i = MenuItem::with_id(app, "toggle", "Encender / Apagar DSP", true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_i, &toggle_i, &quit_i])?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("CARNOTAURUS AUDIO")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.unminimize();
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
            "toggle" => {
                let st = app.state::<AppState>();
                st.shared.update(|s| s.master_enabled = !s.master_enabled);
                let _ = crate::state::snapshot_save_emit(app, &st);
            }
            "quit" => {
                if let Some(st) = app.try_state::<AppState>() {
                    stop_visualizer_inner(&st.vis_running, &st.vis_child);
                    if let Ok(mut eng) = st._engine.lock() {
                        eng.stop();
                    }
                }
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.unminimize();
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    let _ = builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    {
        let sock = socket_path();
        if let Ok(mut stream) = UnixStream::connect(&sock) {
            let _ = stream.write_all(b"show
");
            let _ = stream.flush();
            return;
        }
    }

    #[cfg(windows)]
    {
        if let Ok(mut stream) = std::net::TcpStream::connect(WIN_INSTANCE_ADDR) {
            let _ = stream.write_all(b"show
");
            let _ = stream.flush();
            return;
        }
    }

    let initial = load_config();
    if initial.autostart {
        sync_autostart_file(true);
    }
    let shared = Arc::new(SharedDspState::new(initial.active));
    let engine = AudioEngineHandle::start_with_quantum(shared.clone(), initial.quantum_frames);

    tauri::Builder::default()
        .manage(AppState {
            shared,
            saved_profiles: Mutex::new(initial.saved_profiles),
            theme: Mutex::new(initial.theme),
            language: Mutex::new(initial.language),
            autostart: Mutex::new(initial.autostart),
            quantum_frames: Mutex::new(initial.quantum_frames),
            call_auto_bypass: Mutex::new(initial.call_auto_bypass),
            bypassed_call_inputs: Mutex::new(HashSet::new()),
            vis_running: Arc::new(AtomicBool::new(false)),
            vis_child: Arc::new(Mutex::new(None)),
            selected_player: Mutex::new(String::new()),
            art_cache: Mutex::new((String::new(), String::new())),
            _engine: Mutex::new(engine),
        })
        .setup(|app| {
            #[cfg(target_os = "linux")]
            {
                start_ipc_server(app.handle().clone());
                outputs::start_call_bypass_monitor(app.handle().clone());
            }
            #[cfg(windows)]
            {
                start_windows_instance_listener(app.handle().clone());
                let _ = setup_windows_tray(app);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if let Some(state) = window.try_state::<AppState>() {
                    stop_visualizer_inner(&state.vis_running, &state.vis_child);
                }
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::set_profile,
            commands::set_master,
            commands::set_master_volume,
            commands::set_balance_db,
            commands::set_night_mode,
            commands::set_spatial,
            commands::set_headphone,
            commands::set_intensity,
            commands::set_loudness,
            commands::set_dialogue,
            commands::set_leveler,
            commands::set_eq_enabled,
            commands::set_auto_preamp,
            commands::set_eq_mode,
            commands::set_eq_band,
            commands::reset_eq,
            commands::set_parametric_bands,
            commands::reset_parametric_eq,
            commands::set_room_size,
            commands::set_speaker_gain,
            commands::set_speaker_angle,
            commands::reset_speakers,
            commands::set_sofa_path,
            commands::set_test_config,
            commands::stop_test,
            commands::save_profile,
            commands::load_profile,
            commands::delete_profile,
            commands::set_theme,
            commands::reset_theme,
            commands::set_language,
            autostart::set_autostart,
            commands::set_quantum_frames,
            commands::set_call_auto_bypass,
            updates::check_for_updates,
            updates::open_release_url,
            media::get_media_state,
            media::media_control,
            media::media_seek,
            media::set_system_volume,
            media::toggle_system_mute,
            visualizer::set_visualizer_active,
            media::set_media_player,
            outputs::list_audio_outputs,
            outputs::set_audio_output,
            commands::get_audio_meter,
            commands::open_main_window,
            commands::hide_mini_window,
            commands::quit_app,
            commands::open_project_link,
        ])
        .run(tauri::generate_context!())
        .expect("Error al ejecutar CARNOTAURUS AUDIO");
}
