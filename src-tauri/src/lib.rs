use tauri::{Emitter, Manager, menu::{Menu, MenuItem}, tray::TrayIconBuilder};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use std::io::Write;
use std::path::PathBuf;

fn default_config() -> serde_json::Value {
    serde_json::json!({
        "showScore": true,
        "activeGame": "dino",
        "activeDifficulty": "normal",
        "background": { "opacity": 0, "color": "0, 0, 0" },
        "themes": {
            "dino": {
                "player": "#68BA7F",
                "obstacle": "#ff4b2b",
                "score": "rgba(104, 186, 127, 0.8)"
            },
            "flappy": {
                "player": "#FFC107",
                "obstacle": "#4CAF50",
                "score": "rgba(255, 193, 7, 0.8)"
            },
            "gravity": {
                "player": "#00E5FF",
                "obstacle": "#FF00FF",
                "score": "rgba(0, 229, 255, 0.8)"
            },
            "snake": {
                "player": "#39FF14",
                "obstacle": "#FF2D55",
                "score": "rgba(57, 255, 20, 0.8)"
            },
            "breakout": {
                "player": "#7C4DFF",
                "obstacle": "#00E5FF",
                "score": "rgba(124, 77, 255, 0.85)"
            },
            "defender": {
                "player": "#00F5FF",
                "obstacle": "#FF3B81",
                "score": "rgba(0, 245, 255, 0.85)"
            }
        },
        "difficulty": {
            "dino": { "initialSpeed": 8, "gravity": 0.7, "jumpForce": 15, "obstacleGap": 160 },
            "flappy": { "initialSpeed": 4, "gravity": 0.3, "jumpForce": 10, "obstacleGap": 250 },
            "gravity": { "initialSpeed": 10, "gravity": 1.2, "jumpForce": 0, "obstacleGap": 300 },
            "snake": { "initialSpeed": 7, "gravity": 0.1, "jumpForce": 1, "obstacleGap": 260 },
            "breakout": { "initialSpeed": 7, "gravity": 0.1, "jumpForce": 1, "obstacleGap": 8 },
            "defender": { "initialSpeed": 6, "gravity": 0.14, "jumpForce": 8, "obstacleGap": 54 }
        },
        "difficultyModes": {
            "easy": {
                "dino": { "initialSpeed": 5, "gravity": 0.5, "jumpForce": 12, "obstacleGap": 200 },
                "flappy": { "initialSpeed": 3, "gravity": 0.2, "jumpForce": 8, "obstacleGap": 300 },
                "gravity": { "initialSpeed": 7, "gravity": 0.8, "jumpForce": 0, "obstacleGap": 400 },
                "snake": { "initialSpeed": 5, "gravity": 0.1, "jumpForce": 1, "obstacleGap": 320 },
                "breakout": { "initialSpeed": 5, "gravity": 0.1, "jumpForce": 1, "obstacleGap": 7 },
                "defender": { "initialSpeed": 4, "gravity": 0.1, "jumpForce": 7, "obstacleGap": 70 }
            },
            "normal": {
                "dino": { "initialSpeed": 8, "gravity": 0.7, "jumpForce": 15, "obstacleGap": 160 },
                "flappy": { "initialSpeed": 4, "gravity": 0.3, "jumpForce": 10, "obstacleGap": 250 },
                "gravity": { "initialSpeed": 10, "gravity": 1.2, "jumpForce": 0, "obstacleGap": 300 },
                "snake": { "initialSpeed": 7, "gravity": 0.1, "jumpForce": 1, "obstacleGap": 260 },
                "breakout": { "initialSpeed": 7, "gravity": 0.1, "jumpForce": 1, "obstacleGap": 8 },
                "defender": { "initialSpeed": 6, "gravity": 0.14, "jumpForce": 8, "obstacleGap": 54 }
            },
            "hard": {
                "dino": { "initialSpeed": 12, "gravity": 1.0, "jumpForce": 18, "obstacleGap": 120 },
                "flappy": { "initialSpeed": 6, "gravity": 0.5, "jumpForce": 12, "obstacleGap": 180 },
                "gravity": { "initialSpeed": 15, "gravity": 1.8, "jumpForce": 0, "obstacleGap": 200 },
                "snake": { "initialSpeed": 10, "gravity": 0.1, "jumpForce": 1, "obstacleGap": 210 },
                "breakout": { "initialSpeed": 9, "gravity": 0.1, "jumpForce": 1, "obstacleGap": 9 },
                "defender": { "initialSpeed": 8, "gravity": 0.18, "jumpForce": 10, "obstacleGap": 42 }
            }
        },
        "games": [
            { "id": "dino", "name": "Dino Runner", "enabled": true },
            { "id": "flappy", "name": "Flappy Bird", "enabled": true },
            { "id": "gravity", "name": "Gravity Runner", "enabled": true },
            { "id": "snake", "name": "Cyber Snake", "enabled": true },
            { "id": "breakout", "name": "Neon Breakout", "enabled": true },
            { "id": "defender", "name": "Defender", "enabled": true }
        ]
    })
}

// Strict validation to prevent crashes
fn validate_config(config: &mut serde_json::Value) {
    if let Some(diff) = config.get_mut("difficulty").and_then(|v| v.as_object_mut()) {
        for game in ["dino", "flappy", "gravity", "snake", "breakout", "defender"] {
            if let Some(game_diff) = diff.get_mut(game).and_then(|v| v.as_object_mut()) {
                if let Some(speed) = game_diff.get("initialSpeed").and_then(|v| v.as_f64()) {
                    game_diff.insert("initialSpeed".to_string(), serde_json::json!(speed.clamp(1.0, 50.0)));
                }
                if let Some(gravity) = game_diff.get("gravity").and_then(|v| v.as_f64()) {
                    game_diff.insert("gravity".to_string(), serde_json::json!(gravity.clamp(0.1, 5.0)));
                }
                if let Some(jump) = game_diff.get("jumpForce").and_then(|v| v.as_f64()) {
                    let min_jump = if game == "gravity" { 0.0 } else { 1.0 };
                    game_diff.insert("jumpForce".to_string(), serde_json::json!(jump.clamp(min_jump, 50.0)));
                }
                if let Some(gap) = game_diff.get("obstacleGap").and_then(|v| v.as_f64()) {
                    game_diff.insert("obstacleGap".to_string(), serde_json::json!(gap.clamp(50.0, 500.0)));
                }
            }
        }
    }

    let allowed_games = ["dino", "flappy", "gravity", "snake", "breakout", "defender"];
    if !config
        .get("activeGame")
        .and_then(|v| v.as_str())
        .map(|game| allowed_games.contains(&game))
        .unwrap_or(false)
    {
        config["activeGame"] = serde_json::json!("dino");
    }

    let allowed_difficulties = ["easy", "normal", "hard"];
    if !config
        .get("activeDifficulty")
        .and_then(|v| v.as_str())
        .map(|difficulty| allowed_difficulties.contains(&difficulty))
        .unwrap_or(false)
    {
        config["activeDifficulty"] = serde_json::json!("normal");
    }

    let builtin_games = [
        serde_json::json!({ "id": "dino", "name": "Dino Runner", "enabled": true }),
        serde_json::json!({ "id": "flappy", "name": "Flappy Bird", "enabled": true }),
        serde_json::json!({ "id": "gravity", "name": "Gravity Runner", "enabled": true }),
        serde_json::json!({ "id": "snake", "name": "Cyber Snake", "enabled": true }),
        serde_json::json!({ "id": "breakout", "name": "Neon Breakout", "enabled": true }),
        serde_json::json!({ "id": "defender", "name": "Defender", "enabled": true }),
    ];

    if !config.get("games").map(|v| v.is_array()).unwrap_or(false) {
        config["games"] = serde_json::json!([]);
    }

    if let Some(games) = config.get_mut("games").and_then(|v| v.as_array_mut()) {
        for game in builtin_games {
            let id = game.get("id").and_then(|v| v.as_str()).unwrap_or_default();
            let exists = games
                .iter()
                .any(|existing| existing.get("id").and_then(|v| v.as_str()) == Some(id));
            if !exists {
                games.push(game);
            }
        }
    }
}

fn merge_json(defaults: &mut serde_json::Value, user: &serde_json::Value) {
    match (defaults, user) {
        (serde_json::Value::Object(default_obj), serde_json::Value::Object(user_obj)) => {
            for (k, v) in user_obj {
                if let Some(existing) = default_obj.get_mut(k) {
                    merge_json(existing, v);
                } else {
                    default_obj.insert(k.clone(), v.clone());
                }
            }
        }
        (default_slot, user_value) => {
            *default_slot = user_value.clone();
        }
    }
}

fn config_file_path() -> Option<PathBuf> {
    dirs::config_dir().map(|p| p.join("waiting-game/config.json"))
}

#[tauri::command]
fn hide_window(window: tauri::Window) {
    let _ = window.hide();
}

fn load_effective_config() -> serde_json::Value {
    let mut merged = default_config();

    if let Some(path) = config_file_path() {
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(path) {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                    merge_json(&mut merged, &json);
                }
            }
        }
    }

    validate_config(&mut merged);
    merged
}

#[tauri::command]
fn get_config() -> serde_json::Value {
    load_effective_config()
}

#[tauri::command]
fn reload_config(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    let config = load_effective_config();
    app.emit("config-updated", &config).map_err(|e| e.to_string())?;
    Ok(config)
}

#[tauri::command]
fn save_preferences(active_game: String, active_difficulty: String) -> Result<(), String> {
    const ALLOWED_GAMES: [&str; 6] = ["dino", "flappy", "gravity", "snake", "breakout", "defender"];
    const ALLOWED_DIFFICULTIES: [&str; 3] = ["easy", "normal", "hard"];

    if !ALLOWED_GAMES.contains(&active_game.as_str()) {
        return Err(format!("Unsupported game: {}", active_game));
    }

    if !ALLOWED_DIFFICULTIES.contains(&active_difficulty.as_str()) {
        return Err(format!("Unsupported difficulty: {}", active_difficulty));
    }

    let mut merged = default_config();

    if let Some(path) = config_file_path() {
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                    merge_json(&mut merged, &json);
                }
            }
        }

        merged["activeGame"] = serde_json::json!(active_game);
        merged["activeDifficulty"] = serde_json::json!(active_difficulty);
        validate_config(&mut merged);

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }

        let content = serde_json::to_string_pretty(&merged).map_err(|e| e.to_string())?;
        std::fs::write(path, content).map_err(|e| e.to_string())?;
    }

    Ok(())
}

// OS-Aware Teleportation Logic
fn teleport_window(app: &tauri::AppHandle, action: &str) {
    let window = match app.get_webview_window("main") {
        Some(w) => w,
        None => return,
    };

    let is_visible = window.is_visible().unwrap_or(false);
    match action {
        "toggle" => {
            if is_visible {
                let _ = window.hide();
            } else {
                let _ = window.show();
                let _ = window.set_focus();
            }
        },
        "pin" => {
            // Pin functionality can just ensure it's visible for now
            if !is_visible {
                let _ = window.show();
                let _ = window.set_focus();
            }
        },
        _ => {}
    }
}

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    
    // Command-line signal handling
    if args.len() > 1 {
        let action = &args[1];
        if action == "toggle" || action == "pin" || action == "reload" {
            let temp_dir = std::env::temp_dir();
            let mut file = std::fs::File::create(temp_dir.join(format!("waiting-game-{}", action))).unwrap();
            let _ = file.write_all(b"1");
            return;
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--minimized"])))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        teleport_window(app, "toggle");
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![hide_window, get_config, save_preferences, reload_config])
        .setup(move |app| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_always_on_top(true);
                if let Ok(Some(monitor)) = window.current_monitor() {
                    let size = monitor.size();
                    let pos = monitor.position();
                    let _ = window.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(pos.x, pos.y)));
                    let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize::new(
                        size.width,
                        size.height.saturating_sub(1),
                    )));
                }
            }

            // Register global shortcuts natively
            let _ = app.global_shortcut().register("Super+Shift+G");
            let _ = app.global_shortcut().register("Ctrl+Shift+G");

            // Ensure config directory exists
            if let Some(config_dir) = dirs::config_dir().map(|p| p.join("waiting-game")) {
                let _ = std::fs::create_dir_all(&config_dir);
                let config_file = config_dir.join("config.json");
                if !config_file.exists() {
                    let default_config = default_config();
                    if let Ok(content) = serde_json::to_string_pretty(&default_config) {
                        let _ = std::fs::write(config_file, content);
                    }
                }
            }

            let app_handle = app.handle().clone();
            
            // Background control loop and config watcher
            std::thread::spawn(move || {
                let temp_dir = std::env::temp_dir();
                let config_path = config_file_path();
                let mut last_mtime: Option<std::time::SystemTime> = config_path
                    .as_ref()
                    .and_then(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());

                let mut tick = 0u32;
                loop {
                    for action in &["toggle", "pin", "reload"] {
                        let path = temp_dir.join(format!("waiting-game-{}", action));
                        if path.exists() {
                            let _ = std::fs::remove_file(&path);
                            if *action == "reload" {
                                let config = load_effective_config();
                                let _ = app_handle.emit("config-updated", &config);
                            } else {
                                teleport_window(&app_handle, action);
                            }
                        }
                    }

                    // Check config mtime every ~500ms (10 * 50ms)
                    tick = tick.wrapping_add(1);
                    if tick.is_multiple_of(10) {
                        if let Some(ref p) = config_path {
                            if let Ok(metadata) = std::fs::metadata(p) {
                                if let Ok(mtime) = metadata.modified() {
                                    if Some(mtime) != last_mtime {
                                        last_mtime = Some(mtime);
                                        if let Ok(content) = std::fs::read_to_string(p) {
                                            if serde_json::from_str::<serde_json::Value>(&content).is_ok() {
                                                let config = load_effective_config();
                                                let _ = app_handle.emit("config-updated", &config);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            });

            let _ = app.handle().autolaunch().enable();
            let reload_i = MenuItem::with_id(app, "reload", "Reload Configuration", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit Waiting Game", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&reload_i, &quit_i])?;
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app_handle, event| {
                    match event.id.as_ref() {
                        "quit" => app_handle.exit(0),
                        "reload" => {
                            let config = load_effective_config();
                            let _ = app_handle.emit("config-updated", &config);
                        }
                        _ => {}
                    }
                })
                .build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_completeness() {
        let config = default_config();
        assert_eq!(config.get("showScore").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(config.get("activeGame").and_then(|v| v.as_str()), Some("dino"));
        assert_eq!(config.get("activeDifficulty").and_then(|v| v.as_str()), Some("normal"));

        let bg = config.get("background").expect("background key missing");
        assert_eq!(bg.get("opacity").and_then(|v| v.as_i64()), Some(0));
        assert_eq!(bg.get("color").and_then(|v| v.as_str()), Some("0, 0, 0"));

        let games = config.get("games").and_then(|v| v.as_array()).expect("games array missing");
        assert_eq!(games.len(), 6);
        let expected_games = ["dino", "flappy", "gravity", "snake", "breakout", "defender"];
        for game_id in expected_games {
            assert!(games.iter().any(|g| g.get("id").and_then(|v| v.as_str()) == Some(game_id)));
        }

        let themes = config.get("themes").and_then(|v| v.as_object()).expect("themes object missing");
        for game_id in expected_games {
            let theme = themes.get(game_id).expect("theme missing for game");
            assert!(theme.get("player").is_some());
            assert!(theme.get("obstacle").is_some());
            assert!(theme.get("score").is_some());
        }

        let modes = config.get("difficultyModes").and_then(|v| v.as_object()).expect("difficultyModes missing");
        for mode in ["easy", "normal", "hard"] {
            let mode_obj = modes.get(mode).expect("mode missing");
            for game_id in expected_games {
                let game_diff = mode_obj.get(game_id).expect("game diff missing in mode");
                assert!(game_diff.get("initialSpeed").is_some());
                assert!(game_diff.get("gravity").is_some());
                assert!(game_diff.get("jumpForce").is_some());
                assert!(game_diff.get("obstacleGap").is_some());
            }
        }
    }

    #[test]
    fn test_merge_json_basic_and_nested() {
        let mut defaults = serde_json::json!({
            "a": 1,
            "nested": {
                "x": 10,
                "y": 20
            },
            "untouched": "hello"
        });
        let user = serde_json::json!({
            "a": 42,
            "nested": {
                "y": 99,
                "z": 100
            },
            "added": true
        });
        merge_json(&mut defaults, &user);

        assert_eq!(defaults["a"], 42);
        assert_eq!(defaults["nested"]["x"], 10);
        assert_eq!(defaults["nested"]["y"], 99);
        assert_eq!(defaults["nested"]["z"], 100);
        assert_eq!(defaults["untouched"], "hello");
        assert_eq!(defaults["added"], true);
    }

    #[test]
    fn test_validate_config_speed_clamping() {
        let mut config = default_config();
        config["difficulty"]["dino"]["initialSpeed"] = serde_json::json!(-10.0);
        config["difficulty"]["flappy"]["initialSpeed"] = serde_json::json!(100.0);
        config["difficulty"]["snake"]["initialSpeed"] = serde_json::json!(15.5);
        validate_config(&mut config);

        assert_eq!(config["difficulty"]["dino"]["initialSpeed"], 1.0);
        assert_eq!(config["difficulty"]["flappy"]["initialSpeed"], 50.0);
        assert_eq!(config["difficulty"]["snake"]["initialSpeed"], 15.5);
    }

    #[test]
    fn test_validate_config_gravity_clamping() {
        let mut config = default_config();
        config["difficulty"]["dino"]["gravity"] = serde_json::json!(0.01);
        config["difficulty"]["flappy"]["gravity"] = serde_json::json!(10.0);
        config["difficulty"]["gravity"]["gravity"] = serde_json::json!(2.5);
        validate_config(&mut config);

        assert_eq!(config["difficulty"]["dino"]["gravity"], 0.1);
        assert_eq!(config["difficulty"]["flappy"]["gravity"], 5.0);
        assert_eq!(config["difficulty"]["gravity"]["gravity"], 2.5);
    }

    #[test]
    fn test_validate_config_jump_force_clamping() {
        let mut config = default_config();
        config["difficulty"]["gravity"]["jumpForce"] = serde_json::json!(-5.0);
        config["difficulty"]["dino"]["jumpForce"] = serde_json::json!(0.5);
        config["difficulty"]["flappy"]["jumpForce"] = serde_json::json!(99.0);
        validate_config(&mut config);

        // For gravity runner, min jumpForce is 0.0
        assert_eq!(config["difficulty"]["gravity"]["jumpForce"], 0.0);
        // For other games, min jumpForce is 1.0 and max is 50.0
        assert_eq!(config["difficulty"]["dino"]["jumpForce"], 1.0);
        assert_eq!(config["difficulty"]["flappy"]["jumpForce"], 50.0);
    }

    #[test]
    fn test_validate_config_obstacle_gap_clamping() {
        let mut config = default_config();
        config["difficulty"]["dino"]["obstacleGap"] = serde_json::json!(10.0);
        config["difficulty"]["flappy"]["obstacleGap"] = serde_json::json!(999.0);
        config["difficulty"]["snake"]["obstacleGap"] = serde_json::json!(250.0);
        validate_config(&mut config);

        assert_eq!(config["difficulty"]["dino"]["obstacleGap"], 50.0);
        assert_eq!(config["difficulty"]["flappy"]["obstacleGap"], 500.0);
        assert_eq!(config["difficulty"]["snake"]["obstacleGap"], 250.0);
    }

    #[test]
    fn test_validate_config_sanitization() {
        let mut config = default_config();
        config["activeGame"] = serde_json::json!("invalid_game_name");
        config["activeDifficulty"] = serde_json::json!("impossible");
        validate_config(&mut config);

        assert_eq!(config["activeGame"], "dino");
        assert_eq!(config["activeDifficulty"], "normal");
    }

    #[test]
    fn test_validate_config_builtin_games_preserved() {
        let mut config = default_config();
        // Remove games entirely or give an incomplete array
        config["games"] = serde_json::json!([
            { "id": "custom_game", "name": "Custom Game", "enabled": true }
        ]);
        validate_config(&mut config);

        let games = config["games"].as_array().expect("games should be an array");
        // Custom game is kept
        assert!(games.iter().any(|g| g["id"] == "custom_game"));
        // All 6 built-ins are restored
        for builtin in ["dino", "flappy", "gravity", "snake", "breakout", "defender"] {
            assert!(games.iter().any(|g| g["id"] == builtin));
        }
    }

    #[test]
    fn test_save_preferences_validation() {
        let res_invalid_game = save_preferences("nonexistent_game".to_string(), "normal".to_string());
        assert!(res_invalid_game.is_err());
        assert!(res_invalid_game.unwrap_err().contains("Unsupported game"));

        let res_invalid_diff = save_preferences("dino".to_string(), "nightmare".to_string());
        assert!(res_invalid_diff.is_err());
        assert!(res_invalid_diff.unwrap_err().contains("Unsupported difficulty"));
    }
}
