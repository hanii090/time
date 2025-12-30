use tauri::{
    CustomMenuItem, Manager, SystemTray, SystemTrayEvent, SystemTrayMenu,
    SystemTrayMenuItem, Window,
};

mod tray;
mod timezone;
mod commands;
mod tray_format;
mod tray_config;
mod settings;
mod calendar;
mod oauth;
mod calendar_provider;
mod oauth_callback;
mod background;
mod notifications;
mod license;
mod updater;
mod error_handling;
mod performance;
mod config;

fn main() {
    let tray_menu = SystemTrayMenu::new()
        .add_item(CustomMenuItem::new("open", "Open Time"))
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(CustomMenuItem::new("preferences", "Preferences"))
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(CustomMenuItem::new("quit", "Quit"));

    let system_tray = SystemTray::new().with_menu(tray_menu);

    tauri::Builder::default()
        .system_tray(system_tray)
        .on_system_tray_event(handle_tray_event)
        .invoke_handler(tauri::generate_handler![
            commands::get_zones,
            commands::add_zone,
            commands::remove_zone,
            commands::rename_zone,
            commands::reorder_zones,
            commands::get_zone_time,
            commands::get_local_time,
            commands::get_tray_config,
            commands::set_tray_config,
            commands::get_app_settings,
            commands::set_app_settings,
            commands::set_use_12_hour,
            commands::set_show_seconds,
            commands::get_calendar_settings,
            commands::set_calendar_enabled,
            commands::add_calendar_source,
            commands::remove_calendar_source,
            commands::toggle_calendar_source,
            commands::get_microsoft_auth_url,
            commands::get_google_auth_url,
            commands::get_local_ics_calendars,
            commands::exchange_oauth_code,
            commands::refresh_oauth_token,
            commands::check_token_saved,
            commands::disconnect_calendar,
            commands::manual_refresh_calendars,
            commands::get_notification_settings,
            commands::set_notification_settings,
            commands::check_and_notify_events,
            commands::get_calendar_events,
            commands::activate_license,
            commands::get_license_state,
            commands::revalidate_license,
            commands::delete_license,
            updater::check_updates,
            updater::install_update,
            updater::get_update_status,
            performance::get_performance_metrics,
            performance::log_render_performance,
        ])
        .setup(|app| {
            // Initialize performance monitoring
            performance::init_performance_monitoring();
            
            // Initialize error recovery system
            error_handling::init_recovery_system();
            error_handling::verify_data_integrity().ok();
            
            // Start tray text updater on app startup
            tray::start_tray_updater(app.handle());
            
            // Start background calendar refresh
            background::start_background_refresh();
            
            // Initialize auto-updater (silent background checks)
            updater::init_updater(app.handle());
            
            // Run initial performance audit
            if let Err(issues) = performance::run_performance_audit() {
                eprintln!("[Startup] Performance issues detected: {:?}", issues);
            }
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn handle_tray_event(app: &tauri::AppHandle, event: SystemTrayEvent) {
    match event {
        SystemTrayEvent::LeftClick { .. } => {
            tray::show_popover(app);
        }
        SystemTrayEvent::RightClick { .. } => {
            // Menu is shown automatically
        }
        SystemTrayEvent::MenuItemClick { id, .. } => {
            match id.as_str() {
                "open" => {
                    tray::show_popover(app);
                }
                "preferences" => {
                    // Open the main window - preferences are in the PopoverWindow via right-click or menu
                    tray::show_popover(app);
                }
                "quit" => {
                    std::process::exit(0);
                }
                _ => {}
            }
        }
        _ => {}
    }
}
