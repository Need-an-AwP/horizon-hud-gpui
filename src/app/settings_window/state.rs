use gpui_kit::{AppContext, Context, Entity, Window, colors::DefaultAppearance};

use super::colors::Colors;
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon, Theme, ThemeMode,
    input::{InputEvent, InputState},
};

use crate::core::calibration;
use crate::core::general_config::{
    DEFAULT_CALIBRATE_MS, DEFAULT_FORWARD_HOST, DEFAULT_FORWARD_PORT, DEFAULT_LISTEN_HOST,
    DEFAULT_LISTEN_PORT,
};
use crate::core::telemetry;
use crate::session;
use crate::target::{self, GameTarget};

use super::ac_rally::AcRallySection;
use super::horizon::HorizonSection;
use super::{OpenTargetSection, Settings};

impl Settings {
    pub(super) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        initial_section: OpenTargetSection,
    ) -> Self {
        cx.observe_window_appearance(window, |this, window, cx| {
            if this.appearance_override.is_none() {
                Theme::sync_system_appearance(Some(window), cx);
                cx.notify();
            }
        })
        .detach();
        Theme::sync_system_appearance(Some(window), cx);
        cx.observe_window_activation(window, |this, window, _cx| {
            this.sync_force_hud_visible(window);
        })
        .detach();

        let (horizon_section, ac_rally_section) = match initial_section {
            OpenTargetSection::Overview => (HorizonSection::Overview, AcRallySection::Overview),
            OpenTargetSection::ShiftLights => {
                (HorizonSection::ShiftLights, AcRallySection::ShiftLights)
            }
        };

        let active_target = target::active();
        session::set_force_hud_visible(Self::should_force_hud(
            active_target,
            horizon_section,
            ac_rally_section,
            window.is_window_active(),
        ));
        cx.on_release(|_, _| {
            session::set_force_hud_visible(false);
        })
        .detach();

        let (host, port) = telemetry::listen_host_port();
        let host_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(DEFAULT_LISTEN_HOST)
                .default_value(host)
        });
        let port_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(DEFAULT_LISTEN_PORT.to_string())
                .default_value(port.to_string())
        });
        let (forward_host, forward_port) = telemetry::forward_host_port();
        let forward_host_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(DEFAULT_FORWARD_HOST)
                .default_value(forward_host)
        });
        let forward_port_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(DEFAULT_FORWARD_PORT.to_string())
                .default_value(forward_port.to_string())
        });
        let general = session::general();
        let ac_rally_cfg = session::ac_rally();
        let calibrate_ms_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(DEFAULT_CALIBRATE_MS.to_string())
                .default_value(general.calibrate_ms.to_string())
        });
        let launch_command_input = cx.new(|cx| {
            InputState::new(window, cx).default_value(active_target.steam_launch_command())
        });
        let mut subscribe_input =
            |input: &Entity<InputState>,
             on_apply: fn(&mut Self, &mut Window, &mut Context<Self>)| {
                cx.subscribe_in(
                    input,
                    window,
                    move |this, _, event: &InputEvent, window, cx| match event {
                        InputEvent::Change => cx.notify(),
                        InputEvent::PressEnter { .. } => on_apply(this, window, cx),
                        _ => {}
                    },
                )
                .detach();
            };
        subscribe_input(&host_input, |this, window, cx| {
            this.apply_listen_addr(window, cx);
        });
        subscribe_input(&port_input, |this, window, cx| {
            this.apply_listen_addr(window, cx);
        });
        subscribe_input(&forward_host_input, |this, window, cx| {
            this.apply_forward_addr(window, cx);
        });
        subscribe_input(&forward_port_input, |this, window, cx| {
            this.apply_forward_addr(window, cx);
        });
        subscribe_input(&calibrate_ms_input, |this, _, cx| {
            this.apply_calibrate_ms(cx);
        });
        let shift_lights = crate::components::shift_lights::ShiftLightsControls::new(
            &session::shift_lights(),
            window,
            cx,
        );
        let gear_display = crate::components::gear_display::GearDisplayControls::new(
            &session::gear_display(),
            window,
            cx,
        );
        let ac_rally_shift_lights = super::ac_rally::AcRallyShiftLightsControls::new(
            &ac_rally_cfg.shift_lights,
            window,
            cx,
        );
        let ac_rally_car_blink =
            super::ac_rally::AcRallyCarBlinkControls::new(&ac_rally_cfg.cars, window, cx);
        let ac_rally_gear_display =
            super::ac_rally::AcRallyGearControls::new(&ac_rally_cfg.gear_display, window, cx);
        Self {
            root_focus: cx.focus_handle().tab_stop(false),
            appearance_override: None,
            horizon_section,
            ac_rally_section,
            last_target_generation: target::generation(),
            last_session_generation: session::generation(),
            last_ac_rally_snapshot_generation: crate::games::ac_rally::snapshot_generation(),
            last_charts_visible: general.charts_visible,
            last_only_show_in_game: general.only_show_in_game,
            last_ac_rally_only_show_in_game: ac_rally_cfg.only_show_in_game,
            last_ac_rally_only_show_in_race: ac_rally_cfg.only_show_in_race,
            last_ac_rally_debug_overlay_visible: ac_rally_cfg.debug_overlay_visible,
            last_calibrate_hint_visible: general.calibrate_hint_visible,
            last_strict_calibrate_conditions: general.strict_calibrate_conditions,
            last_remember_calibrated_cars: general.remember_calibrated_cars,
            last_shift_lights_calibrated: calibration::shift_lights_calibrated(),
            last_electric_car: calibration::electric_car(),
            last_has_saved_calibration: session::current_car_has_saved_calibration(),
            config_reset_hovered: false,
            config_open_hovered: false,
            reset_config_confirming: false,
            listen_addr_warning: None,
            host_input,
            port_input,
            forward_addr_warning: None,
            forward_host_input,
            forward_port_input,
            calibrate_ms_input,
            launch_command_input,
            shift_lights,
            gear_display,
            ac_rally_shift_lights,
            ac_rally_car_blink,
            ac_rally_gear_display,
        }
    }

    pub(super) fn effective_appearance(&self, window: &Window) -> DefaultAppearance {
        self.appearance_override
            .unwrap_or_else(|| window.appearance().into())
    }

    pub(super) fn colors(&self, window: &Window) -> Colors {
        if let Some(appearance) = self.appearance_override {
            match appearance {
                DefaultAppearance::Light => Colors::light(),
                DefaultAppearance::Dark => Colors::dark(),
            }
        } else {
            Colors::for_appearance(window)
        }
    }

    pub(super) fn theme_toggle_icon(&self, window: &Window) -> Icon {
        let icon = match self.effective_appearance(window) {
            DefaultAppearance::Light => IconName::Moon,
            DefaultAppearance::Dark => IconName::Sun,
        };
        Icon::new(icon)
    }

    pub(super) fn sync_component_theme(&self, window: &mut Window, cx: &mut Context<Self>) {
        let mode = match self.effective_appearance(window) {
            DefaultAppearance::Light => ThemeMode::Light,
            DefaultAppearance::Dark => ThemeMode::Dark,
        };
        Theme::change(mode, Some(window), cx);
    }

    pub(super) fn toggle_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = match self.effective_appearance(window) {
            DefaultAppearance::Light => DefaultAppearance::Dark,
            DefaultAppearance::Dark => DefaultAppearance::Light,
        };
        self.appearance_override = Some(next);
        self.sync_component_theme(window, cx);
        cx.notify();
    }

    pub(super) fn select_target(
        &mut self,
        next: GameTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.clear_overview_hover_state();
        session::set_target(next);
        self.last_target_generation = target::generation();
        self.launch_command_input.update(cx, |input, cx| {
            input.set_value(next.steam_launch_command(), window, cx);
        });
        self.sync_force_hud_visible(window);
        cx.notify();
    }

    pub(super) fn select_open_target_section(
        &mut self,
        section: OpenTargetSection,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        match target::active() {
            GameTarget::Horizon => {
                let target_section = match section {
                    OpenTargetSection::Overview => HorizonSection::Overview,
                    OpenTargetSection::ShiftLights => HorizonSection::ShiftLights,
                };
                self.select_horizon_section(target_section, window, cx);
            }
            GameTarget::AcRally => {
                let target_section = match section {
                    OpenTargetSection::Overview => AcRallySection::Overview,
                    OpenTargetSection::ShiftLights => AcRallySection::ShiftLights,
                };
                self.select_ac_rally_section(target_section, window, cx);
            }
        }
    }

    pub(super) fn select_horizon_section(
        &mut self,
        section: HorizonSection,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.horizon_section != section {
            if self.horizon_section == HorizonSection::Overview {
                self.clear_overview_hover_state();
            }
            self.horizon_section = section;
            self.sync_force_hud_visible(window);
            cx.notify();
        }
    }

    pub(super) fn select_ac_rally_section(
        &mut self,
        section: AcRallySection,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.ac_rally_section != section {
            if self.ac_rally_section == AcRallySection::Overview {
                self.clear_overview_hover_state();
            }
            self.ac_rally_section = section;
            self.sync_force_hud_visible(window);
            cx.notify();
        }
    }

    pub(super) fn set_ac_rally_only_show_in_game(&mut self, visible: bool, cx: &mut Context<Self>) {
        session::update_ac_rally(|cfg| cfg.only_show_in_game = visible);
        self.last_ac_rally_only_show_in_game = visible;
        cx.notify();
    }

    pub(super) fn set_ac_rally_only_show_in_race(&mut self, visible: bool, cx: &mut Context<Self>) {
        session::update_ac_rally(|cfg| cfg.only_show_in_race = visible);
        self.last_ac_rally_only_show_in_race = visible;
        cx.notify();
    }

    pub(super) fn set_ac_rally_debug_overlay_visible(
        &mut self,
        visible: bool,
        cx: &mut Context<Self>,
    ) {
        session::update_ac_rally(|cfg| cfg.debug_overlay_visible = visible);
        self.last_ac_rally_debug_overlay_visible = visible;
        cx.notify();
    }

    pub(super) fn arm_reset_config(&mut self, cx: &mut Context<Self>) {
        self.reset_config_confirming = true;
        cx.notify();
    }

    pub(super) fn cancel_reset_config(&mut self, cx: &mut Context<Self>) {
        self.reset_config_confirming = false;
        cx.notify();
    }

    pub(super) fn confirm_reset_config(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reset_config_confirming = false;
        match target::active() {
            GameTarget::Horizon => self.reset_horizon_config(window, cx),
            GameTarget::AcRally => {
                session::reset_ac_rally_to_defaults();
                let cfg = session::ac_rally();
                self.last_ac_rally_only_show_in_game = cfg.only_show_in_game;
                self.last_ac_rally_only_show_in_race = cfg.only_show_in_race;
                self.last_ac_rally_debug_overlay_visible = cfg.debug_overlay_visible;
                self.ac_rally_shift_lights
                    .sync(&cfg.shift_lights, window, cx);
                self.ac_rally_gear_display
                    .sync(&cfg.gear_display, window, cx);
                cx.notify();
            }
        }
    }

    fn clear_overview_hover_state(&mut self) {
        self.config_reset_hovered = false;
        self.config_open_hovered = false;
        self.reset_config_confirming = false;
    }

    fn should_force_hud(
        active_target: GameTarget,
        horizon_section: HorizonSection,
        ac_rally_section: AcRallySection,
        window_active: bool,
    ) -> bool {
        if !window_active {
            return false;
        }
        match active_target {
            GameTarget::Horizon => horizon_section.forces_hud_visible(),
            GameTarget::AcRally => ac_rally_section.forces_hud_visible(),
        }
    }

    fn sync_force_hud_visible(&self, window: &Window) {
        session::set_force_hud_visible(Self::should_force_hud(
            target::active(),
            self.horizon_section,
            self.ac_rally_section,
            window.is_window_active(),
        ));
    }

    pub(super) fn sync_hud_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target_generation = target::generation();
        if self.last_target_generation != target_generation {
            self.last_target_generation = target_generation;
            let active = target::active();
            self.launch_command_input.update(cx, |input, cx| {
                input.set_value(active.steam_launch_command(), window, cx);
            });
            self.sync_force_hud_visible(window);
            cx.notify();
        }

        let session_generation = session::generation();
        if self.last_session_generation != session_generation {
            self.last_session_generation = session_generation;
            let cars = session::ac_rally().cars;
            self.ac_rally_car_blink.sync(&cars, window, cx);
            cx.notify();
        }

        let ac_rally_snapshot_generation = crate::games::ac_rally::snapshot_generation();
        if target::active() == GameTarget::AcRally
            && self.last_ac_rally_snapshot_generation != ac_rally_snapshot_generation
        {
            self.last_ac_rally_snapshot_generation = ac_rally_snapshot_generation;
            cx.notify();
        }

        let general = session::general();
        let ac_rally_cfg = session::ac_rally();
        let calibrated = calibration::shift_lights_calibrated();
        let electric = calibration::electric_car();
        let has_saved_calibration = session::current_car_has_saved_calibration();
        if self.last_charts_visible != general.charts_visible
            || self.last_only_show_in_game != general.only_show_in_game
            || self.last_ac_rally_only_show_in_game != ac_rally_cfg.only_show_in_game
            || self.last_ac_rally_only_show_in_race != ac_rally_cfg.only_show_in_race
            || self.last_ac_rally_debug_overlay_visible != ac_rally_cfg.debug_overlay_visible
            || self.last_calibrate_hint_visible != general.calibrate_hint_visible
            || self.last_strict_calibrate_conditions != general.strict_calibrate_conditions
            || self.last_remember_calibrated_cars != general.remember_calibrated_cars
            || self.last_shift_lights_calibrated != calibrated
            || self.last_electric_car != electric
            || self.last_has_saved_calibration != has_saved_calibration
        {
            self.last_charts_visible = general.charts_visible;
            self.last_only_show_in_game = general.only_show_in_game;
            self.last_ac_rally_only_show_in_game = ac_rally_cfg.only_show_in_game;
            self.last_ac_rally_only_show_in_race = ac_rally_cfg.only_show_in_race;
            self.last_ac_rally_debug_overlay_visible = ac_rally_cfg.debug_overlay_visible;
            self.last_calibrate_hint_visible = general.calibrate_hint_visible;
            self.last_strict_calibrate_conditions = general.strict_calibrate_conditions;
            self.last_remember_calibrated_cars = general.remember_calibrated_cars;
            self.last_shift_lights_calibrated = calibrated;
            self.last_electric_car = electric;
            self.last_has_saved_calibration = has_saved_calibration;
            cx.notify();
        }
    }
}
