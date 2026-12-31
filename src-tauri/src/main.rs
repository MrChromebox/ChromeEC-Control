#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity_light;
mod cbmem;
mod custom_fan;
mod ec;
mod execute;
mod keyboard_remap;
mod save_to_files;
mod store;
mod timestamps;

use crate::ec::client::{board_name, Capabilities, CbiEntry, StatusSnapshot, UsbPortStatus};
use crate::ec::service::EcService;
use std::sync::Arc;
use tauri::image::Image;
use tauri::menu::{IconMenuItemBuilder, MenuBuilder, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_shell::ShellExt;

struct AppState {
    ec: Arc<EcService>,
}

#[tauri::command(async)]
fn get_capabilities(state: State<AppState>) -> Capabilities {
    state.ec.capabilities()
}

#[tauri::command(async)]
fn reconnect_ec(state: State<AppState>) -> Capabilities {
    state.ec.reconnect();
    state.ec.capabilities()
}

#[tauri::command(async)]
fn get_status(state: State<AppState>) -> StatusSnapshot {
    state.ec.status()
}

#[tauri::command(async)]
fn set_fan_mode(
    state: State<AppState>,
    mode: String,
    curve: Option<Vec<u8>>,
    custom_kind: Option<String>,
    rpm: Option<u32>,
    duty: Option<u8>,
) -> Result<(), String> {
    store::set("fan_mode", &mode);
    if let Some(ref values) = curve {
        store::set(
            "fan_curve",
            &serde_json::to_string(values).unwrap_or_else(|_| "[]".into()),
        );
    }
    if let Some(ref kind) = custom_kind {
        store::set("fan_custom_kind", kind);
    }
    if let Some(rpm) = rpm {
        if rpm > 0 {
            store::set("fan_rpm", &rpm.to_string());
        }
    }
    if let Some(duty) = duty {
        if duty > 0 {
            store::set("fan_duty", &duty.to_string());
        }
    }
    state.ec.set_fan_mode(&mode, curve, custom_kind, rpm, duty)
}

#[tauri::command(async)]
fn set_kblight(state: State<AppState>, percent: u8) -> Result<(), String> {
    state.ec.with_client(|c| c.set_keyboard_backlight(percent))
}

#[tauri::command(async)]
fn set_top_row(state: State<AppState>, mode: String) -> Result<(), String> {
    state.ec.with_client(|c| c.set_top_row_mode(&mode))
}

#[tauri::command(async)]
fn set_rgb(
    state: State<AppState>,
    mode: String,
    color: Option<String>,
    brightness: Option<u8>,
) -> Result<(), String> {
    state.ec.with_client(|c| {
        if let Some(level) = brightness {
            let _ = c.set_rgb_brightness(level);
        }
        match mode.as_str() {
            "off" => c.set_rgb_demo(0),
            "flow" => c.set_rgb_demo(1),
            "dot" => c.set_rgb_demo(2),
            "static" => {
                let hex = color.unwrap_or_else(|| "ffffff".into());
                let rgb = u32::from_str_radix(hex.trim_start_matches('#'), 16)
                    .map_err(|_| "Invalid RGB color".to_string())?;
                c.set_rgb_clear(rgb)
            }
            other => Err(format!("Unknown RGB mode {other}")),
        }
    })
}

#[tauri::command(async)]
fn get_charge_control(state: State<AppState>) -> crate::ec::client::ChargeControl {
    state
        .ec
        .with_client(|c| Ok(c.charge_control()))
        .unwrap_or_default()
}

#[tauri::command(async)]
fn set_charge_mode(state: State<AppState>, mode: String) -> Result<(), String> {
    state.ec.with_client(|c| c.set_charge_mode(&mode))
}

#[tauri::command(async)]
fn set_charge_limits(state: State<AppState>, lower: i8, upper: i8) -> Result<(), String> {
    state
        .ec
        .with_client(|c| c.set_charge_limits(lower, upper))?;
    store::set("charge_override", "true");
    store::set("charge_lower", &lower.to_string());
    store::set("charge_upper", &upper.to_string());
    state.ec.persist_charge();
    Ok(())
}

#[tauri::command(async)]
fn clear_charge_limits(state: State<AppState>) -> Result<(), String> {
    state.ec.with_client(|c| c.clear_charge_limits())?;
    store::set("charge_override", "false");
    Ok(())
}

#[tauri::command(async)]
fn set_charge_current(state: State<AppState>, milliamps: u32) -> Result<(), String> {
    state.ec.with_client(|c| c.set_charge_current(milliamps))?;
    store::save_charge_current(milliamps);
    Ok(())
}

#[tauri::command]
fn get_saved_charge_current() -> Option<u32> {
    store::saved_charge_current()
}

#[tauri::command]
fn get_git_describe() -> String {
    env!("GIT_DESCRIBE").to_string()
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    const ALLOWED: [&str; 4] = [
        "https://github.com/MrChromebox/ChromeEC-Control/releases",
        "https://github.com/MrChromebox/ChromeEC-Control/issues",
        "https://forum.chrultrabook.com/",
        "https://github.com/death7654/Chrultrabook-Tools",
    ];
    if !ALLOWED.contains(&url.as_str()) {
        return Err("URL is not allowed".into());
    }
    #[allow(deprecated)]
    app.shell()
        .open(url, None)
        .map_err(|err| format!("Unable to open link: {err}"))
}

#[tauri::command(async)]
fn get_usb_ports(state: State<AppState>) -> Vec<UsbPortStatus> {
    state
        .ec
        .with_client(|c| Ok(c.usb_ports()))
        .unwrap_or_default()
}

#[tauri::command(async)]
fn get_cbi(state: State<AppState>) -> Vec<CbiEntry> {
    state.ec.with_client(|c| Ok(c.cbi())).unwrap_or_default()
}

#[tauri::command(async)]
fn get_tablet_mode(state: State<AppState>) -> Option<bool> {
    state.ec.with_client(|c| Ok(c.tablet_mode())).ok().flatten()
}

#[tauri::command(async)]
fn set_usb_charge_mode(state: State<AppState>, port: u8, mode: u8) -> Result<(), String> {
    state.ec.with_client(|c| c.set_usb_charge_mode(port, mode))
}

#[tauri::command(async)]
fn set_power_led(state: State<AppState>, on: bool) -> Result<(), String> {
    state.ec.with_client(|c| c.set_power_led(on))
}

#[tauri::command(async)]
fn set_lightbar(state: State<AppState>, on: bool) -> Result<(), String> {
    state.ec.with_client(|c| c.set_lightbar(on))
}

#[tauri::command(async)]
fn diagnostics(state: State<AppState>, selected: String) -> Result<String, String> {
    match selected.as_str() {
        "Boot Timestraps" | "Boot Timestamps" => {
            execute::run_cbmem(&["-t"]).map(|text| timestamps::fill_descriptions(&text))
        }
        "coreboot log" | "Coreboot Log" => execute::run_cbmem(&["-c1"]),
        "coreboot extended log" | "Coreboot Extended Log" => execute::run_cbmem(&["-c"]),
        "EC Console Log" => state.ec.with_client(|c| c.console()),
        "Battery Information" => state
            .ec
            .with_client(|c| Ok(serde_json::to_string_pretty(&c.battery()).unwrap_or_default())),
        "EC Chip Information" => state.ec.with_client(|c| c.chipinfo_text()),
        "SPI Information" => execute::run_ectool(&["flashspiinfo"]),
        "EC Protocol Information" => state.ec.with_client(|c| c.protocol_text()),
        "Panic Information" => state.ec.with_client(|c| c.panic_text()),
        "Temperature Sensor Information" => {
            let status = state.ec.status();
            Ok(status
                .temps
                .iter()
                .map(|t| format!("{}: {:?} ({})", t.name, t.celsius, t.status))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        "Power Delivery Information" => state.ec.with_client(|c| {
            Ok(c.usb_ports()
                .into_iter()
                .map(|port| {
                    format!(
                        "Port {}: connected={} power={} data={} state={} {} mV {} mA {} mW",
                        port.port,
                        port.connected,
                        port.power_role,
                        port.data_role,
                        port.tc_state,
                        port.voltage_mv,
                        port.current_ma,
                        port.max_power_mw
                    )
                })
                .collect::<Vec<_>>()
                .join("\n"))
        }),
        "CBI" => Ok(state
            .ec
            .with_client(|c| Ok(c.cbi()))
            .unwrap_or_default()
            .into_iter()
            .map(|e| format!("{}: {}", e.name, e.value))
            .collect::<Vec<_>>()
            .join("\n")),
        other if other.starts_with("cbi") => {
            let tag = other.trim_start_matches("cbi");
            let tag_num = tag.parse::<u32>().unwrap_or(u32::MAX);
            state.ec.with_client(|c| {
                c.cbi()
                    .into_iter()
                    .find(|entry| {
                        entry.name.eq_ignore_ascii_case(tag)
                            || crate::ec::proto::CBI_TAGS
                                .iter()
                                .any(|(id, name)| *id == tag_num && *name == entry.name)
                    })
                    .map(|entry| entry.value)
                    .ok_or_else(|| format!("CBI tag {tag} is not available"))
            })
        }
        _ => Err("Select an option".into()),
    }
}

#[tauri::command(async)]
fn support_bundle(state: State<AppState>) -> String {
    let caps = state.ec.capabilities();
    let status = state.ec.status();
    let cbi = state.ec.with_client(|c| Ok(c.cbi())).unwrap_or_default();
    let usb = state
        .ec
        .with_client(|c| Ok(c.usb_ports()))
        .unwrap_or_default();
    let console = state.ec.with_client(|c| c.console()).unwrap_or_default();
    serde_json::to_string_pretty(&serde_json::json!({
        "capabilities": caps,
        "status": status,
        "cbi": cbi,
        "usb": usb,
        "console": console,
        "board": board_name(),
        "os": std::env::consts::OS,
    }))
    .unwrap_or_else(|_| "{}".into())
}

#[tauri::command]
fn copy(handle: tauri::AppHandle, text: String) -> Result<(), String> {
    handle
        .clipboard()
        .write_text(text)
        .map_err(|e| e.to_string())
}

#[tauri::command(async)]
async fn save(app: tauri::AppHandle, filename: String, content: String) -> Result<(), String> {
    save_to_files::select_path(app, filename, content).await
}

#[tauri::command]
fn local_storage(function: &str, option: &str, value: &str) -> String {
    store::local_storage(function, option, value)
}

#[tauri::command]
fn boardname() -> String {
    board_name()
}

#[tauri::command]
fn os() -> String {
    std::env::consts::OS.to_string()
}

#[tauri::command(async)]
fn change_activity_light(selected: String) -> Result<(), String> {
    activity_light::set_color(selected)
}

#[tauri::command]
fn autostart(app: AppHandle, value: bool) -> Result<(), String> {
    let autolaunch = app.autolaunch();
    if value {
        autolaunch.enable().map_err(|e| e.to_string())
    } else {
        autolaunch.disable().map_err(|e| e.to_string())
    }
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_fan_json() -> String {
    let output = store::get("profiles");
    let default_array = String::from("[{\"id\":0,\"name\":\"Default\",\"array\":[0,10,25,40,60,80,95,100,100,100,100,100],\"selected\":true},{\"id\":1,\"name\":\"Aggressive\",\"array\":[0,10,40,50,60,90,100,100,100,100,100,100],\"selected\":false},{\"id\":2,\"name\":\"Quiet\",\"array\":[0,15,20,30,40,55,90,100,100,100,100,100],\"selected\":false}]");
    if output.contains('[') {
        output
    } else {
        default_array
    }
}

#[tauri::command(async)]
fn reset(handle: tauri::AppHandle) {
    store::clear();
    let _ = autostart(handle.clone(), false);
    handle.restart();
}

#[tauri::command]
fn get_remap_json(hard_reset: bool) -> String {
    keyboard_remap::read_config(hard_reset)
}

#[tauri::command(async)]
fn set_remap(params: String) -> Result<(), String> {
    let created_backup = store::get("keyboard_backup");
    if created_backup.is_empty() {
        keyboard_remap::create_backup().map_err(|e| e.to_string())?;
        store::set("keyboard_backup", "true");
    }
    let buffer = keyboard_remap::generate_config_from_json(&params).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    {
        std::fs::write(r"C:\Windows\System32\drivers\croskbsettings.bin", buffer)
            .map_err(|e| format!("Unable to write remap config (run as administrator): {e}"))?;
        execute::run(execute::croskbreload_path(), &[])?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = buffer;
        Err("Windows CrosKB remap is not used on this OS".into())
    }
}

#[tauri::command(async)]
fn reset_remap() -> Result<(), String> {
    #[cfg(windows)]
    {
        std::fs::copy(
            r"C:\kbremapbackups\croskbsettings.bin",
            r"C:\Windows\System32\drivers\croskbsettings.bin",
        )
        .map_err(|e| e.to_string())?;
        execute::run(execute::croskbreload_path(), &[])?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("Remap reset is only available on Windows".into())
    }
}

#[tauri::command]
fn linux_keymap_help() -> String {
    "On Linux, remap Search, Fn, and top-row keys with your desktop keyboard settings, a user hwdb file under /etc/udev/hwdb.d, or keyd. ChromeEC Control does not install a Windows CrosKB filter on Linux.".into()
}

fn restore_and_exit(app: &AppHandle) {
    app.exit(0);
}

fn run_cbmem_helper(flag: Option<&str>) -> i32 {
    let Some(flag) = flag else {
        eprintln!("cbmem helper needs -t, -c, or -c1");
        return 1;
    };
    match cbmem::dump(&[flag]) {
        Ok(text) => {
            print!("{text}");
            0
        }
        Err(err) => {
            eprintln!("{err}");
            1
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--cbmem") {
        std::process::exit(run_cbmem_helper(args.get(2).map(String::as_str)));
    }

    let ec = EcService::new();
    tauri::Builder::default()
        .manage(AppState { ec: ec.clone() })
        .plugin(tauri_plugin_process::init())
        .setup(move |app| {
            if let Some(window) = app.get_webview_window("main") {
                if store::start_maximized() {
                    let _ = window.maximize();
                } else {
                    let _ = window.unmaximize();
                }
                if store::get("start_app_tray") == "true" {
                    let _ = window.hide();
                }
            }
            if store::get("fan_boot") == "true" {
                let curve = serde_json::from_str::<Vec<u8>>(&store::get("fan_curve")).ok();
                let _ = ec.set_fan_mode("custom", curve, None, None, None);
            }
            ec.reapply_after_resume();

            let img = IconMenuItemBuilder::new("ChromeEC Control")
                .id("app")
                .enabled(false)
                .icon(Image::from_bytes(include_bytes!("../icons/icon.png")).unwrap())
                .build(app)
                .unwrap();
            let show = MenuItemBuilder::new("Show").id("show").build(app).unwrap();
            let hide = MenuItemBuilder::new("Hide").id("hide").build(app).unwrap();
            let auto = MenuItemBuilder::new("Fan: Auto")
                .id("fan_auto")
                .build(app)
                .unwrap();
            let charge = MenuItemBuilder::new("Charge limit 80%")
                .id("charge_80")
                .build(app)
                .unwrap();
            let quit = MenuItemBuilder::new("Quit").id("quit").build(app).unwrap();

            let menu = MenuBuilder::new(app)
                .item(&img)
                .separator()
                .items(&[&show, &hide, &auto, &charge, &quit])
                .build()
                .unwrap();

            let ec_tray = ec.clone();
            let _ = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "quit" => restore_and_exit(app),
                    "hide" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.hide();
                        }
                    }
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "fan_auto" => {
                        let _ = ec_tray.set_fan_mode("auto", None, None, None, None);
                    }
                    "charge_80" => {
                        let _ = ec_tray.with_client(|c| c.set_charge_limits(60, 80));
                        store::set("charge_override", "true");
                        store::set("charge_lower", "60");
                        store::set("charge_upper", "80");
                    }
                    _ => {}
                })
                .tooltip("ChromeEC Control")
                .build(app);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let close_app_to_tray = store::get("app_tray");
                if close_app_to_tray == "true" {
                    let _ = window.hide();
                    api.prevent_close();
                }
            }
        })
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .app_name("chrome-ec-control")
                .args(["--auto"])
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            get_capabilities,
            reconnect_ec,
            get_status,
            set_fan_mode,
            set_kblight,
            set_top_row,
            set_rgb,
            get_charge_control,
            set_charge_mode,
            set_charge_limits,
            clear_charge_limits,
            set_charge_current,
            get_saved_charge_current,
            open_url,
            get_git_describe,
            get_usb_ports,
            get_cbi,
            get_tablet_mode,
            set_usb_charge_mode,
            set_power_led,
            set_lightbar,
            diagnostics,
            support_bundle,
            copy,
            save,
            local_storage,
            boardname,
            os,
            change_activity_light,
            autostart,
            get_autostart,
            get_fan_json,
            reset,
            get_remap_json,
            set_remap,
            reset_remap,
            linux_keymap_help,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
