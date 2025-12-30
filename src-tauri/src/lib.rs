// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

use tauri::{AppHandle, Manager, Emitter, WebviewWindowBuilder, WebviewUrl};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState, Shortcut};
use tauri_plugin_store::StoreExt;
use serde_json::json;
use std::collections::HashMap;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn get_shortcuts(app: AppHandle) -> HashMap<String, String> {
    let store = app.store("store.bin").expect("failed to get store");
    let shortcuts = store.get("shortcuts").cloned();

    if let Some(val) = shortcuts {
        serde_json::from_value(val).unwrap_or_default()
    } else {
        // Defaults
        let mut map = HashMap::new();
        map.insert("next".to_string(), "CommandOrControl+Right".to_string());
        map.insert("previous".to_string(), "CommandOrControl+Left".to_string());
        map.insert("playPause".to_string(), "".to_string());
        map.insert("volumeUp".to_string(), "".to_string());
        map.insert("volumeDown".to_string(), "".to_string());
        map
    }
}

#[tauri::command]
fn save_shortcuts(app: AppHandle, shortcuts: HashMap<String, String>) -> Result<(), String> {
    let store = app.store("store.bin").map_err(|e| e.to_string())?;
    store.set("shortcuts", json!(shortcuts));
    store.save(); // Check if save is needed or auto-saved. v2 usually auto-saves or needs explicit save.

    // Re-register shortcuts
    app.global_shortcut().unregister_all().map_err(|e| e.to_string())?;

    for (action, accelerator) in &shortcuts {
        if !accelerator.is_empty() {
            // Need to parse accelerator string to Shortcut struct or string ref?
            // The register method takes a string.
            if let Err(e) = app.global_shortcut().register(accelerator) {
                println!("Failed to register {}: {}", action, e);
            }
        }
    }

    Ok(())
}

#[tauri::command]
fn reset_shortcuts(app: AppHandle) -> HashMap<String, String> {
    let mut map = HashMap::new();
    map.insert("next".to_string(), "CommandOrControl+Right".to_string());
    map.insert("previous".to_string(), "CommandOrControl+Left".to_string());
    map.insert("playPause".to_string(), "".to_string());
    map.insert("volumeUp".to_string(), "".to_string());
    map.insert("volumeDown".to_string(), "".to_string());

    let store = app.store("store.bin").expect("failed to get store");
    store.set("shortcuts", json!(map));
    store.save();

    // Re-register defaults
    let _ = app.global_shortcut().unregister_all();
    let _ = app.global_shortcut().register("CommandOrControl+Right");
    let _ = app.global_shortcut().register("CommandOrControl+Left");

    map
}

#[tauri::command]
fn validate_accelerator(accelerator: String) -> serde_json::Value {
    // Basic validation logic
    // For now assume valid if not empty
    json!({ "valid": true })
}

#[tauri::command]
fn check_accelerator_conflict(app: AppHandle, accelerator: String, exclude_action: Option<String>) -> serde_json::Value {
    let shortcuts = get_shortcuts(app);
    for (action, acc) in shortcuts {
        if acc == accelerator {
            if let Some(ref excl) = exclude_action {
                if &action == excl {
                    continue;
                }
            }
            return json!({ "inUse": true, "action": action });
        }
    }
    json!({ "inUse": false })
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.set_focus();
        return;
    }

    let _ = WebviewWindowBuilder::new(
        &app,
        "settings",
        WebviewUrl::App("settings.html".into())
    )
    .title("快捷键设置")
    .inner_size(600.0, 500.0)
    .resizable(false)
    .build();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().build())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new()
            .with_handler(|app, shortcut, event| {
                if event.state() == ShortcutState::Pressed {
                     let shortcut_str = shortcut.to_string();
                     // Look up action
                     let store = app.store("store.bin").expect("store access failed");

                     let shortcuts_val = store.get("shortcuts");
                     let shortcuts: HashMap<String, String> = if let Some(val) = shortcuts_val {
                         serde_json::from_value(val.clone()).unwrap_or_default()
                     } else {
                         // Default fallback check
                         let mut map = HashMap::new();
                         map.insert("next".to_string(), "CommandOrControl+Right".to_string());
                         map.insert("previous".to_string(), "CommandOrControl+Left".to_string());
                         map
                     };

                     let mut action_found = None;
                     for (act, acc) in shortcuts {
                         if acc == shortcut_str {
                             action_found = Some(act);
                             break;
                         }
                     }

                     if let Some(act) = action_found {
                         if let Some(window) = app.get_webview_window("main") {
                             let _ = window.emit("music-control", json!({ "action": act }));
                         }
                     }
                }
            })
            .build())
        .setup(|app| {
            // Register initial shortcuts
            let handle = app.handle();
            let store = handle.store("store.bin")?;

            // Ensure defaults if empty
            if !store.has("shortcuts") {
                 let mut map = HashMap::new();
                map.insert("next".to_string(), "CommandOrControl+Right".to_string());
                map.insert("previous".to_string(), "CommandOrControl+Left".to_string());
                map.insert("playPause".to_string(), "".to_string());
                map.insert("volumeUp".to_string(), "".to_string());
                map.insert("volumeDown".to_string(), "".to_string());
                store.set("shortcuts", json!(map));
                store.save();
            }

            let shortcuts_val = store.get("shortcuts").expect("failed to get shortcuts");
            let shortcuts: HashMap<String, String> = serde_json::from_value(shortcuts_val.clone()).unwrap_or_default();

            for (_action, accelerator) in shortcuts {
                if !accelerator.is_empty() {
                    let _ = handle.global_shortcut().register(accelerator);
                }
            }

            // Create main window programmatically with injection
            let renderer_script = include_str!("../../src/renderer.js");

            // We need to wrap the renderer script to ensure it executes properly
            let init_script = format!("
                (function() {{
                    // Wait for Tauri API to be ready if needed, though initialization scripts run early.
                    // renderer.js waits for DOMContentLoaded.
                    {}
                }})();
            ", renderer_script);

            WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External("https://music.163.com/st/webplayer".parse().unwrap())
            )
            .title("网易云音乐")
            .inner_size(1200.0, 800.0)
            .min_inner_size(1000.0, 670.0)
            .resizable(true)
            .fullscreen(false)
            .initialization_script(&init_script)
            .build()?;

            // Add a menu
            use tauri::menu::{Menu, MenuItem, Submenu};
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let settings_i = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let file_menu = Submenu::with_items(app, "File", true, &[&settings_i, &quit_i])?;
            let menu = Menu::with_items(app, &[&file_menu])?;
            app.set_menu(menu)?;

            app.on_menu_event(move |app, event| {
                if event.id() == quit_i.id() {
                    app.exit(0);
                } else if event.id() == settings_i.id() {
                    if let Some(window) = app.get_webview_window("settings") {
                        let _ = window.set_focus();
                    } else {
                        let _ = WebviewWindowBuilder::new(
                            app,
                            "settings",
                            WebviewUrl::App("settings.html".into())
                        )
                        .title("快捷键设置")
                        .inner_size(600.0, 500.0)
                        .resizable(false)
                        .build();
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            get_shortcuts,
            save_shortcuts,
            reset_shortcuts,
            validate_accelerator,
            check_accelerator_conflict,
            open_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
