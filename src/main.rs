mod app;
mod components;
mod core;
mod platform;
mod session;
mod tray;

use std::time::Duration;

use gpui_kit::{
    App, AppContext, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions,
};

use app::hud_window::HudWindow;
use platform::{configure_hud_window, register_hud_window};

fn main() {
    if !platform::try_become_singleton() {
        return;
    }
    follow_launch_command();
    session::load_and_apply();
    tray::spawn();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            cx.init_colors();

            let display = cx
                .primary_display()
                .or_else(|| cx.displays().into_iter().next());
            let display_id = display.as_ref().map(|d| d.id());
            let bounds = display.map(|d| d.bounds()).unwrap_or_default();

            cx.spawn(async move |cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(50))
                        .await;
                    let _ = cx.update(|cx| {
                        if platform::take_activate_request() {
                            app::settings_window::request_open();
                        }
                        app::settings_window::poll_open(cx);
                        app::settings_window::poll_sync(cx);
                        platform::poll_quit(cx);
                    });
                }
            })
            .detach();

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Fullscreen(bounds)),
                    titlebar: None,
                    kind: WindowKind::PopUp,
                    display_id,
                    focus: false,
                    is_movable: false,
                    is_resizable: false,
                    window_background: WindowBackgroundAppearance::Transparent,
                    ..Default::default()
                },
                |window, cx| {
                    register_hud_window(window);
                    configure_hud_window(window);
                    cx.new(HudWindow::new)
                },
            )
            .unwrap();
            cx.activate(true);
        });
}

fn follow_launch_command() {
    let mut args = std::env::args_os().skip(1);
    match args.next() {
        Some(flag) if flag == "--launch" => {}
        _ => return,
    }
    let Some(exe) = args.next() else {
        return;
    };
    if let Ok(mut game) = std::process::Command::new(exe).args(args).spawn() {
        std::thread::spawn(move || {
            let _ = game.wait();
            platform::quit_app();
        });
    }
}
