use std::collections::{HashMap, HashSet};

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{AnyElement, Context, Entity, Window, div, prelude::*, px, relative};

use crate::app::settings_window::Settings;
use crate::app::settings_window::colors::Colors;
use crate::games::ac_rally::{self, AcRallyCarProfile, default_car_blink_rpm};
use crate::session;

pub(crate) struct AcRallyCarBlinkControls {
    inputs: HashMap<String, Entity<InputState>>,
}

impl AcRallyCarBlinkControls {
    pub(crate) fn new(
        cars: &[AcRallyCarProfile],
        window: &mut Window,
        cx: &mut Context<Settings>,
    ) -> Self {
        let mut controls = Self {
            inputs: HashMap::new(),
        };
        controls.sync(cars, window, cx);
        controls
    }

    pub(crate) fn sync(
        &mut self,
        cars: &[AcRallyCarProfile],
        window: &mut Window,
        cx: &mut Context<Settings>,
    ) {
        let valid: HashSet<&str> = cars.iter().map(|car| car.car_model.as_str()).collect();
        self.inputs.retain(|model, _| valid.contains(model.as_str()));

        for car in cars {
            if self.inputs.contains_key(&car.car_model) {
                continue;
            }
            let model = car.car_model.clone();
            let input = cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(car.blink_rpm.to_string())
                    .min(0.0)
                    .max(car.max_rpm as f64)
                    .step(1.0)
            });
            cx.subscribe_in(&input, window, {
                let model = model.clone();
                move |this, _, event: &InputEvent, window, cx| match event {
                    InputEvent::Change => cx.notify(),
                    InputEvent::PressEnter { .. } | InputEvent::Blur => {
                        this.ac_rally_car_blink.apply_car(&model, window, cx);
                    }
                    _ => {}
                }
            })
            .detach();
            self.inputs.insert(model, input);
        }
    }

    pub(crate) fn apply_car(
        &self,
        car_model: &str,
        window: &mut Window,
        cx: &mut Context<Settings>,
    ) {
        let Some(input) = self.inputs.get(car_model) else {
            return;
        };
        let Some(car) = session::ac_rally()
            .cars
            .into_iter()
            .find(|c| c.car_model == car_model)
        else {
            return;
        };

        let raw = input.read(cx).value().trim().to_string();
        let next = match raw.parse::<i64>() {
            Ok(value) => value.clamp(0, car.max_rpm as i64) as u32,
            Err(_) => car.blink_rpm,
        };
        session::set_ac_rally_car_blink_rpm(car_model, next);
        let text = next.to_string();
        if input.read(cx).value().as_ref() != text {
            input.update(cx, |state, cx| {
                state.set_value(text, window, cx);
            });
        }
        cx.notify();
    }

    pub(crate) fn reset_car(
        &self,
        car_model: &str,
        window: &mut Window,
        cx: &mut Context<Settings>,
    ) {
        let Some(car) = session::ac_rally()
            .cars
            .into_iter()
            .find(|c| c.car_model == car_model)
        else {
            return;
        };
        let default_rpm = default_car_blink_rpm(car.max_rpm);
        session::set_ac_rally_car_blink_rpm(car_model, default_rpm);
        if let Some(input) = self.inputs.get(car_model) {
            input.update(cx, |state, cx| {
                state.set_value(default_rpm.to_string(), window, cx);
            });
        }
        cx.notify();
    }
}

pub(super) fn render_settings(
    view: &Settings,
    colors: &Colors,
    cx: &mut Context<Settings>,
) -> AnyElement {
    let mut cars = session::ac_rally().cars;
    if cars.is_empty() {
        return div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .p_6()
            .rounded_lg()
            .border_1()
            .border_color(colors.border)
            .bg(colors.background)
            .child(div().text_sm().font_medium().child("暂未记录车辆"))
            .child(
                div()
                    .text_xs()
                    .text_color(colors.disabled)
                    .child("进入赛段后将自动记录车型与最大转速，并按 90% 初始化闪烁阈值。"),
            )
            .into_any_element();
    }

    let current_car = ac_rally::current_car_model();
    if let Some(current) = current_car.as_deref()
        && let Some(pos) = cars.iter().position(|car| car.car_model == current)
        && pos > 0
    {
        let active_car = cars.remove(pos);
        cars.insert(0, active_car);
    }

    let mut list = div().flex().flex_col().gap_3();
    for (idx, car) in cars.into_iter().enumerate() {
        let is_current = current_car.as_deref() == Some(car.car_model.as_str());
        let default_rpm = default_car_blink_rpm(car.max_rpm);
        let show_reset = car.blink_rpm != default_rpm;
        let model_for_reset = car.car_model.clone();
        let model_for_apply = car.car_model.clone();

        let Some(input) = view.ac_rally_car_blink.inputs.get(&car.car_model) else {
            continue;
        };
        let dirty = input.read(cx).value().trim() != car.blink_rpm.to_string();

        list = list.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_4()
                .p_4()
                .rounded_lg()
                .border_1()
                .border_color(if is_current {
                    colors.selected
                } else {
                    colors.border
                })
                .bg(colors.background)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .gap_1()
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .h(px(20.))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_medium()
                                        .line_height(relative(1.))
                                        .child(car.car_model.clone()),
                                )
                                .when(is_current, |el| {
                                    el.child(
                                        div()
                                            .px_2()
                                            .py_0p5()
                                            .rounded_full()
                                            .bg(colors.selected)
                                            .text_xs()
                                            .line_height(relative(1.))
                                            .text_color(colors.selected_text)
                                            .child("当前车辆"),
                                    )
                                })
                                .when(show_reset, |el| {
                                    el.child(
                                        Button::new(("acr-car-blink-reset", idx as u64))
                                            .ghost()
                                            .compact()
                                            .with_size(Size::XSmall)
                                            .flex_none()
                                            .cursor_pointer()
                                            .tooltip("恢复默认 90%")
                                            .icon(Icon::new(IconName::Undo2))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.ac_rally_car_blink.reset_car(
                                                    &model_for_reset,
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors.disabled)
                                .child(format!(
                                    "整数范围 0–{} RPM · 默认 90%（{} RPM）",
                                    car.max_rpm, default_rpm
                                )),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap_2()
                        .when(dirty, |el| {
                            el.child(
                                Button::new(("acr-car-blink-apply", idx as u64))
                                    .primary()
                                    .with_size(Size::Small)
                                    .cursor_pointer()
                                    .icon(Icon::new(IconName::CornerDownLeft))
                                    .child(div().text_sm().child("确认"))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.ac_rally_car_blink.apply_car(
                                            &model_for_apply,
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                        })
                        .child(Input::new(input).w(px(108.)).with_size(Size::Medium))
                        .child(div().text_xs().text_color(colors.disabled).child("RPM")),
                ),
        );
    }

    list.into_any_element()
}
