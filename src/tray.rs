use std::thread;
use std::time::Duration;

#[cfg(target_os = "windows")]
pub(crate) fn spawn() {
    thread::spawn(run);
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn spawn() {}

#[cfg(target_os = "windows")]
const SETTINGS_ITEM_ID: &str = "settings";
#[cfg(target_os = "windows")]
const EXIT_ITEM_ID: &str = "exit";

#[cfg(target_os = "windows")]
fn run() {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    use crate::app::settings_window;
    use crate::{platform, session};

    let icon = load_icon(include_bytes!("../assets/icon.png"));
    let settings_item = MenuItem::with_id(SETTINGS_ITEM_ID, "设置", true, None);
    let exit_item = MenuItem::with_id(EXIT_ITEM_ID, "退出", true, None);
    let menu = Menu::with_items(&[&settings_item, &exit_item]).expect("tray menu");

    let _tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_menu_on_right_click(true)
        .with_tooltip("Horizon HUD")
        .with_icon(icon)
        .build()
        .expect("tray icon");

    loop {
        pump_messages();

        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                settings_window::request_open_shift_lights();
            }
        }

        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id() == SETTINGS_ITEM_ID {
                settings_window::request_open();
            } else if event.id() == EXIT_ITEM_ID {
                platform::quit_app();
                return;
            }
        }

        let game_visible = !session::active_only_show_in_game() || platform::foreground_is_game();
        let race_visible = crate::target::active() != crate::target::GameTarget::AcRally
            || !session::ac_rally().only_show_in_race
            || crate::games::ac_rally::is_in_race();
        let visible = session::force_hud_visible() || (game_visible && race_visible);
        platform::set_hud_visible(visible);

        thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(target_os = "windows")]
fn load_icon(bytes: &[u8]) -> tray_icon::Icon {
    let image = image::load_from_memory(bytes)
        .expect("decode tray icon")
        .into_rgba8();
    let (width, height) = image.dimensions();
    tray_icon::Icon::from_rgba(image.into_raw(), width, height).expect("tray icon rgba")
}

#[cfg(target_os = "windows")]
fn pump_messages() {
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage,
    };

    unsafe {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
