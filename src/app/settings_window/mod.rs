use std::sync::atomic::{AtomicU8, Ordering};

use gpui_kit::{App, Entity, FocusHandle, colors::DefaultAppearance};
use gpui_kit::component::input::InputState;

use ac_rally::AcRallySection;
use horizon::HorizonSection;

const OPEN_IDLE: u8 = 0;
const OPEN_DEFAULT: u8 = 1;
const OPEN_SHIFT_LIGHTS: u8 = 2;

static OPEN_REQUEST: AtomicU8 = AtomicU8::new(OPEN_IDLE);

mod about;
mod ac_rally;
pub(crate) mod colors;
mod controls;
mod horizon;
mod layout;
mod settings_window;
mod state;
mod target_bar;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OpenTargetSection {
    Overview,
    ShiftLights,
}

pub(crate) struct Settings {
    /// 铺满窗口的根容器；点击空白处时接收焦点，使 Input 失焦。
    root_focus: FocusHandle,
    appearance_override: Option<DefaultAppearance>,
    horizon_section: HorizonSection,
    ac_rally_section: AcRallySection,
    last_target_generation: u64,
    last_session_generation: u64,
    last_ac_rally_snapshot_generation: u64,
    last_charts_visible: bool,
    last_only_show_in_game: bool,
    last_ac_rally_only_show_in_game: bool,
    last_ac_rally_only_show_in_race: bool,
    last_ac_rally_debug_overlay_visible: bool,
    last_calibrate_hint_visible: bool,
    last_strict_calibrate_conditions: bool,
    last_remember_calibrated_cars: bool,
    last_shift_lights_calibrated: bool,
    last_electric_car: bool,
    last_has_saved_calibration: bool,
    config_reset_hovered: bool,
    config_open_hovered: bool,
    reset_config_confirming: bool,
    listen_addr_warning: Option<&'static str>,
    host_input: Entity<InputState>,
    port_input: Entity<InputState>,
    forward_addr_warning: Option<&'static str>,
    forward_host_input: Entity<InputState>,
    forward_port_input: Entity<InputState>,
    calibrate_ms_input: Entity<InputState>,
    launch_command_input: Entity<InputState>,
    pub(crate) shift_lights: crate::components::shift_lights::ShiftLightsControls,
    pub(crate) gear_display: crate::components::gear_display::GearDisplayControls,
    pub(crate) ac_rally_shift_lights: ac_rally::AcRallyShiftLightsControls,
    pub(crate) ac_rally_car_blink: ac_rally::AcRallyCarBlinkControls,
    pub(crate) ac_rally_gear_display: ac_rally::AcRallyGearControls,
}

pub(crate) fn request_open() {
    OPEN_REQUEST.store(OPEN_DEFAULT, Ordering::Relaxed);
}

pub(crate) fn request_open_shift_lights() {
    OPEN_REQUEST.store(OPEN_SHIFT_LIGHTS, Ordering::Relaxed);
}

pub(crate) fn poll_open(cx: &mut App) {
    match OPEN_REQUEST.swap(OPEN_IDLE, Ordering::Relaxed) {
        OPEN_SHIFT_LIGHTS => {
            settings_window::open(cx, Some(OpenTargetSection::ShiftLights));
        }
        OPEN_DEFAULT => settings_window::open(cx, Some(OpenTargetSection::Overview)),
        _ => {}
    }
}

pub(crate) fn poll_sync(cx: &mut App) {
    settings_window::sync(cx);
}
