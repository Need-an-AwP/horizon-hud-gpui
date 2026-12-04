use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::{Context, Render, Window, div, hsla, prelude::*, rgb};

use crate::components::{charts, gear_display, shift_lights};
use crate::core::calibration::{self, CalibrationParams, TelemetryEngine};
use crate::core::general_config::{SAMPLE_HZ, calibrate_frames};
use crate::core::props::CalibrationState;
use crate::core::telemetry;
use crate::games::ac_rally;
use crate::session::{self, SessionMemory};
use crate::target::{self, GameTarget};

pub(crate) struct HudWindow {
    engine: TelemetryEngine,
}

impl HudWindow {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        start_sample_pump(cx);
        Self {
            engine: TelemetryEngine::new(),
        }
    }
}

fn activate_collector(active: GameTarget) {
    match active {
        GameTarget::Horizon => {
            ac_rally::stop_collector();
            telemetry::start_udp_listener();
        }
        GameTarget::AcRally => {
            telemetry::stop_udp_listener();
            ac_rally::start_collector();
        }
    }
}

fn start_sample_pump(cx: &mut Context<HudWindow>) {
    let queue = telemetry::sample_queue();
    let initial_target = target::active();
    activate_collector(initial_target);

    cx.spawn(async move |this, cx| {
        let mut active_target = initial_target;
        let mut last_target_generation = target::generation();
        let mut last_generation = session::generation();
        let mut last_listen_generation = telemetry::listen_generation();
        let mut last_ac_rally_generation = ac_rally::snapshot_generation();
        let mut last_remember = session::general().remember_calibrated_cars;
        loop {
            let target_generation = target::generation();
            let target_changed = target_generation != last_target_generation;
            if target_changed {
                last_target_generation = target_generation;
                let next_target = target::active();
                if next_target != active_target {
                    active_target = next_target;
                    activate_collector(active_target);
                }
            }

            let samples = if active_target == GameTarget::Horizon {
                let mut queue = queue.lock().unwrap();
                std::mem::take(&mut *queue)
            } else {
                Vec::new()
            };

            let reset = active_target == GameTarget::Horizon && calibration::take_reset_request();
            let remember = session::general().remember_calibrated_cars;
            let generation = session::generation();
            let listen_generation = telemetry::listen_generation();
            let ac_rally_generation = ac_rally::snapshot_generation();
            let ac_rally_updated = active_target == GameTarget::AcRally
                && ac_rally_generation != last_ac_rally_generation;
            let remember_just_enabled =
                active_target == GameTarget::Horizon && remember && !last_remember;

            if target_changed
                || ac_rally_updated
                || !samples.is_empty()
                || reset
                || generation != last_generation
                || listen_generation != last_listen_generation
                || remember != last_remember
            {
                last_generation = generation;
                last_listen_generation = listen_generation;
                last_ac_rally_generation = ac_rally_generation;
                last_remember = remember;
                this.update(cx, |this, cx| {
                    if active_target == GameTarget::Horizon {
                        if reset {
                            this.engine.clear_runtime_calibration();
                        }
                        if remember_just_enabled {
                            this.engine.restore_if_remembered(&SessionMemory);
                        }
                        let general = session::general();
                        let params = CalibrationParams {
                            strict: general.strict_calibrate_conditions,
                            calibrate_frames: calibrate_frames(general.calibrate_ms),
                        };
                        let memory = SessionMemory;
                        for sample in samples {
                            this.engine.apply_sample(sample, &params, &memory);
                        }
                    }
                    cx.notify();
                })
                .ok();
            }
            cx.background_executor()
                .timer(std::time::Duration::from_secs_f64(1.0 / SAMPLE_HZ as f64))
                .await;
        }
    })
    .detach();
}

impl HudWindow {
    fn render_horizon(&mut self) -> impl IntoElement {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis())
            .unwrap_or(0);
        let general = session::general();
        let props = self.engine.props(
            now_ms,
            general.strict_calibrate_conditions,
            general.calibrate_hint_visible,
            telemetry::listen_addr_display(),
            calibrate_frames(general.calibrate_ms),
        );
        let calibrate_hint = if general.calibrate_hint_visible {
            if !props.has_data {
                Some(format!("等待数据  UDP {}", props.listen_addr))
            } else {
                match props.calibration {
                    CalibrationState::Uncalibrated {
                        elapsed_s,
                        duration_s,
                        ..
                    } if elapsed_s > 0.0 => {
                        Some(format!("校准中 {elapsed_s:.1}/{duration_s:.1}s"))
                    }
                    CalibrationState::Uncalibrated { .. } => Some(
                        if general.strict_calibrate_conditions {
                            "手刹+油门原地拉转校准"
                        } else {
                            "按住油门拉到断油转速校准"
                        }
                        .into(),
                    ),
                    CalibrationState::Ready { .. } => None,
                }
            }
        } else {
            None
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(hsla(0.0, 0.0, 0.0, 0.0))
            .size_full()
            .text_xl()
            .when(general.charts_visible, |el| {
                el.child(charts::render(&self.engine.charts()))
            })
            .child(shift_lights::render_hud(&props, &session::shift_lights()))
            .child(gear_display::render_hud(&props, &session::gear_display()))
            .when_some(calibrate_hint, |el, hint| {
                el.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(rgb(0xffffff))
                        .child(hint),
                )
            })
    }
}

impl Render for HudWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        match target::active() {
            GameTarget::Horizon => self.render_horizon().into_any_element(),
            GameTarget::AcRally => ac_rally::render_hud().into_any_element(),
        }
    }
}
