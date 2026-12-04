mod app;
mod components;
mod core;
mod games;
mod platform;
mod session;
mod target;
mod tray;

use std::ffi::OsString;
use std::time::Duration;

use gpui_kit::{
    App, AppContext, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions,
};

use app::hud_window::HudWindow;
use platform::{configure_hud_window, register_hud_window};
use target::GameTarget;

fn main() {
    if !platform::try_become_singleton() {
        return;
    }
    let launch = parse_launch_args();
    session::load_and_apply();
    if let Some(launch_target) = launch.target {
        target::apply_launch_target(launch_target);
    }
    if let Some(command) = launch.command {
        spawn_followed_game(command);
    }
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

struct LaunchCommand {
    exe: OsString,
    args: Vec<OsString>,
}

struct LaunchArgs {
    target: Option<GameTarget>,
    command: Option<LaunchCommand>,
}

fn parse_launch_args() -> LaunchArgs {
    let mut args = std::env::args_os().skip(1);
    let mut explicit_target = None;
    let mut command = None;

    while let Some(arg) = args.next() {
        if arg == "--target" {
            if let Some(value) = args.next() {
                explicit_target = GameTarget::from_cli_arg(&value.to_string_lossy());
            }
            continue;
        }
        if let Some(value) = arg.to_string_lossy().strip_prefix("--target=") {
            explicit_target = GameTarget::from_cli_arg(value);
            continue;
        }
        if arg == "--launch" {
            if let Some(exe) = args.next() {
                let rest: Vec<OsString> = args.collect();
                command = Some(LaunchCommand { exe, args: rest });
            }
            break;
        }
    }

    let inferred_target = command
        .as_ref()
        .and_then(|cmd| GameTarget::infer_from_exe(&cmd.exe));

    LaunchArgs {
        target: explicit_target.or(inferred_target),
        command,
    }
}

fn spawn_followed_game(command: LaunchCommand) {
    if let Ok(mut game) = std::process::Command::new(command.exe)
        .args(command.args)
        .spawn()
    {
        std::thread::spawn(move || {
            let _ = game.wait();
            platform::quit_app();
        });
    }
}
