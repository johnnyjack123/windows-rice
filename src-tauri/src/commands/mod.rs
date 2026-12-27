//! Every command of `web/src/backend/contract.ts`. Commands with input take
//! one parameter named `args`; all are async so they never block the UI thread.

mod actions;
mod agents;
mod app;
mod calendar;
mod clipboard;
mod connectivity;
mod devices;
mod files;
mod island;
mod notifications;
mod smart;
mod system;

/// Registers commands and records their names for the contract test.
macro_rules! commands {
    ($($module:ident :: $name:ident),* $(,)?) => {
        /// Names of all registered commands.
        #[cfg_attr(not(test), allow(dead_code))]
        pub const NAMES: &[&str] = &[$(stringify!($name)),*];

        /// The invoke handler for `tauri::Builder::invoke_handler`.
        pub fn handler() -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
            tauri::generate_handler![$($module::$name),*]
        }
    };
}

commands![
    app::app_info,
    app::app_autostart_get,
    app::app_autostart_set,
    app::app_quit,
    app::app_tray_labels,
    app::config_get,
    app::config_set,
    app::hotkey_status,
    app::hotkey_retry,
    app::theme_list_user,
    app::theme_save_user,
    app::theme_delete_user,
    app::window_open_settings,
    app::break_show,
    app::break_hide,
    app::break_state,
    app::break_finish,
    app::shell_open,
    system::system_appearance,
    system::system_wallpaper,
    system::system_fonts,
    system::system_monitors,
    island::island_configure,
    island::island_set_hit_regions,
    island::island_set_expanded,
    island::island_occlusion,
    island::island_track_cursor,
    island::launcher_apps,
    island::launcher_icon,
    island::launcher_launch,
    smart::smart_status,
    smart::smart_search,
    smart::smart_open,
    smart::smart_thumbnail,
    smart::smart_add_folder,
    smart::smart_remove_folder,
    files::files_search,
    files::files_open,
    devices::media_get,
    devices::media_control,
    devices::media_seek,
    devices::audio_get,
    devices::audio_set_volume,
    devices::audio_set_muted,
    devices::audio_set_device,
    devices::audio_set_mic_muted,
    devices::display_get,
    devices::display_set_brightness,
    devices::display_set_night_light,
    devices::power_get,
    devices::power_set_energy_saver,
    devices::power_action,
    connectivity::network_get,
    connectivity::network_scan,
    connectivity::network_set_wifi,
    connectivity::network_connect,
    connectivity::network_disconnect,
    connectivity::network_set_airplane,
    connectivity::network_set_hotspot,
    connectivity::bluetooth_get,
    connectivity::bluetooth_set_enabled,
    connectivity::bluetooth_connect,
    connectivity::bluetooth_disconnect,
    notifications::notifications_get,
    notifications::notifications_request_access,
    notifications::notifications_dismiss,
    notifications::notifications_open,
    notifications::notifications_clear,
    agents::agents_pending,
    agents::agents_respond,
    agents::agents_list,
    agents::agents_connect,
    agents::agents_disconnect,
    actions::actions_done,
    calendar::calendar_accounts,
    calendar::calendar_add_account,
    calendar::calendar_remove_account,
    calendar::calendar_set_enabled,
    calendar::calendar_sync,
    calendar::calendar_events,
    calendar::tasks_list,
    calendar::tasks_create,
    calendar::tasks_update,
    calendar::tasks_delete,
    clipboard::clipboard_list,
    clipboard::clipboard_preview,
    clipboard::clipboard_copy,
    clipboard::clipboard_remove,
    clipboard::clipboard_clear,
    clipboard::clipboard_drag,
    clipboard::screenshots_list,
    clipboard::screenshots_preview,
    clipboard::screenshots_copy,
    clipboard::screenshots_open,
    clipboard::screenshots_open_folder,
    clipboard::screenshots_drag,
    system::system_subscribe,
    system::system_unsubscribe,
    system::system_processes,
    system::system_kill,
];

#[cfg(test)]
mod tests {
    use super::NAMES;
    use rice_core::contract::events;
    use std::collections::BTreeSet;

    fn contract() -> String {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../web/src/backend/contract.ts");
        std::fs::read_to_string(path).expect("contract.ts is readable")
    }

    /// Keys of a top-level `export interface <name> { … }` block in contract.ts.
    fn interface_keys(source: &str, name: &str) -> BTreeSet<String> {
        let start = source.find(&format!("export interface {name} {{")).expect("interface exists");
        let body = &source[start..];
        let end = body.find("\n}").expect("interface ends");
        body[..end]
            .lines()
            .skip(1)
            .filter_map(|line| {
                let line = line.trim();
                // Event names are quoted and contain "://" themselves.
                let key = match line.strip_prefix('\'') {
                    Some(quoted) => quoted.split('\'').next()?,
                    None => line.split(':').next()?.trim(),
                };
                let is_member = !line.starts_with('/') && !line.starts_with('*') && line.contains(':');
                (is_member && !key.is_empty() && !key.contains(' ')).then(|| key.to_owned())
            })
            .collect()
    }

    #[test]
    fn registers_exactly_the_contract_commands() {
        let expected = interface_keys(&contract(), "Commands");
        let registered: BTreeSet<String> = NAMES.iter().map(|n| (*n).to_owned()).collect();
        assert_eq!(registered.len(), NAMES.len(), "duplicate command");
        assert_eq!(registered, expected);
    }

    #[test]
    fn event_names_exist_in_the_contract() {
        let declared = interface_keys(&contract(), "Events");
        let used = [
            events::CONFIG_CHANGED,
            events::THEMES_CHANGED,
            events::APPEARANCE,
            events::WALLPAPER,
            events::PRESENCE,
            events::WATCHING,
            events::ISLAND_OCCLUSION,
            events::ISLAND_EDGE,
            events::ISLAND_CURSOR,
            events::ISLAND_FOCUS_LOST,
            events::ISLAND_TOGGLE,
            events::HOTKEYS_STATUS,
            events::BREAK_STATE,
            events::BREAK_FINISHED,
            events::MEDIA_STATE,
            events::AUDIO_STATE,
            events::DISPLAY_STATE,
            events::POWER_STATE,
            events::SYSTEM_SAMPLE,
            events::NETWORK_STATE,
            events::NETWORK_SCAN,
            events::BLUETOOTH_STATE,
            events::NOTIFICATIONS_POSTED,
            events::NOTIFICATIONS_REMOVED,
            events::NOTIFICATIONS_STATE,
            events::AGENTS_REQUEST,
            events::AGENTS_RESOLVED,
            events::AGENTS_STATUS,
            events::ACTIONS_RUN,
            events::CALENDAR_ACCOUNTS,
            events::CALENDAR_CHANGED,
            events::TASKS_CHANGED,
        ];
        for name in used {
            assert!(declared.contains(name), "{name} is not in contract.ts");
        }
    }

    #[test]
    fn action_names_match_the_contract() {
        let source = contract();
        let start = source.find("export type RiceAction =").expect("RiceAction exists");
        let union = &source[start..start + source[start..].find(';').expect("RiceAction ends")];
        let declared: BTreeSet<&str> = union.split('\'').skip(1).step_by(2).collect();
        let known: BTreeSet<&str> = rice_core::contract::RiceAction::ALL.iter().map(|action| action.name()).collect();
        assert_eq!(declared, known);
    }
}
