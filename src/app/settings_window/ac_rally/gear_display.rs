use gpui_kit::component::{
    Sizable, Size,
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{AnyElement, Context, Entity, Window, div, prelude::*, px};

use crate::app::settings_window::Settings;
use crate::app::settings_window::colors::Colors;
use crate::components::gear_display::numeric::NumericConfig;
use crate::components::shared::number_field::{
    NumberField, NumberFieldState, opacity_as_percent, opacity_from_percent,
};
use crate::components::shared::settings_ui::{
    input_apply_control, input_differs, setting_row_with_reset, subscribe_number_field,
};
use crate::session;

const WEIGHT_MIN: f32 = 300.0;
const WEIGHT_MAX: f32 = 700.0;

pub(crate) struct AcRallyGearControls {
    pub(crate) x: Entity<NumberFieldState>,
    pub(crate) y: Entity<NumberFieldState>,
    pub(crate) size: Entity<InputState>,
    pub(crate) opacity: Entity<NumberFieldState>,
    pub(crate) weight: Entity<NumberFieldState>,
}

impl AcRallyGearControls {
    pub(crate) fn new(
        cfg: &NumericConfig,
        window: &mut Window,
        cx: &mut Context<Settings>,
    ) -> Self {
        let x = cx.new(|cx| {
            NumberFieldState::builder()
                .min(0.0)
                .max(100.0)
                .step(0.5)
                .default_value(cfg.x_ratio * 100.0)
                .unit("%")
                .decimals(1)
                .build(window, cx)
        });
        let y = cx.new(|cx| {
            NumberFieldState::builder()
                .min(0.0)
                .max(100.0)
                .step(0.5)
                .default_value(cfg.y_ratio * 100.0)
                .unit("%")
                .decimals(1)
                .build(window, cx)
        });
        let size = cx.new(|cx| InputState::new(window, cx).default_value(cfg.size_px.to_string()));
        let opacity = cx.new(|cx| {
            NumberFieldState::builder()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(opacity_as_percent(cfg.opacity))
                .unit("%")
                .decimals(0)
                .build(window, cx)
        });
        let weight = cx.new(|cx| {
            NumberFieldState::builder()
                .min(WEIGHT_MIN)
                .max(WEIGHT_MAX)
                .step(10.0)
                .default_value(cfg.weight)
                .decimals(0)
                .build(window, cx)
        });

        subscribe_number_field(&x, cx, |value| {
            session::update_ac_rally(|cfg| {
                cfg.gear_display.x_ratio = (value / 100.0).clamp(0.0, 1.0);
            });
        });
        subscribe_number_field(&y, cx, |value| {
            session::update_ac_rally(|cfg| {
                cfg.gear_display.y_ratio = (value / 100.0).clamp(0.0, 1.0);
            });
        });
        subscribe_number_field(&weight, cx, |value| {
            session::update_ac_rally(|cfg| {
                cfg.gear_display.weight = value.clamp(WEIGHT_MIN, WEIGHT_MAX);
            });
        });
        subscribe_number_field(&opacity, cx, |value| {
            session::update_ac_rally(|cfg| {
                cfg.gear_display.opacity = opacity_from_percent(value);
            });
        });
        cx.subscribe_in(
            &size,
            window,
            |this, _, event: &InputEvent, _window, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => this.ac_rally_gear_display.apply_size(cx),
                _ => {}
            },
        )
        .detach();

        Self {
            x,
            y,
            size,
            opacity,
            weight,
        }
    }

    pub(crate) fn sync(
        &self,
        cfg: &NumericConfig,
        window: &mut Window,
        cx: &mut Context<Settings>,
    ) {
        self.x.update(cx, |field, cx| {
            field.set_value(cfg.x_ratio * 100.0, window, cx);
        });
        self.y.update(cx, |field, cx| {
            field.set_value(cfg.y_ratio * 100.0, window, cx);
        });
        self.size.update(cx, |input, cx| {
            input.set_value(cfg.size_px.to_string(), window, cx);
        });
        self.opacity.update(cx, |field, cx| {
            field.set_value(opacity_as_percent(cfg.opacity), window, cx);
        });
        self.weight.update(cx, |field, cx| {
            field.set_value(cfg.weight, window, cx);
        });
    }

    pub(crate) fn apply_size(&self, cx: &mut Context<Settings>) {
        let value = self.size.read(cx).value().to_string();
        if let Ok(size) = value.trim().parse::<usize>()
            && size != 0
        {
            session::update_ac_rally(|cfg| {
                cfg.gear_display.size_px = size;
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
    let cfg = session::ac_rally().gear_display;
    let defaults = NumericConfig::default();
    let controls = &view.ac_rally_gear_display;
    let size_control = input_apply_control(
        Input::new(&controls.size).w(px(96.)).with_size(Size::Medium),
        Some("px"),
        "acr-gear-size-apply",
        input_differs(&controls.size, cfg.size_px, cx),
        colors,
        cx,
        |this, _, cx| this.ac_rally_gear_display.apply_size(cx),
    );

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div().text_xs().text_color(colors.warning).child(
                "此窗口拥有焦点时会暂时覆盖「仅游戏时显示」，强制显示 HUD，便于预览。失焦、离开此页或关闭设置后恢复。",
            ),
        )
        .child(setting_row_with_reset(
            colors,
            "水平位置",
            "百分比，范围 0–100，步进 0.5，默认 50。",
            "acr-gear-x-reset",
            NumberField::new(&controls.x).unit_color(colors.disabled),
            cfg.x_ratio != defaults.x_ratio,
            None,
            cx,
            |this, window, cx| {
                reset_field(this, window, cx, |cfg| {
                    cfg.x_ratio = NumericConfig::default().x_ratio;
                });
            },
        ))
        .child(setting_row_with_reset(
            colors,
            "垂直位置",
            "百分比，范围 0–100，步进 0.5，默认 7.5。",
            "acr-gear-y-reset",
            NumberField::new(&controls.y).unit_color(colors.disabled),
            cfg.y_ratio != defaults.y_ratio,
            None,
            cx,
            |this, window, cx| {
                reset_field(this, window, cx, |cfg| {
                    cfg.y_ratio = NumericConfig::default().y_ratio;
                });
            },
        ))
        .child(setting_row_with_reset(
            colors,
            "字体大小",
            "正整数，单位 px，默认 96。",
            "acr-gear-size-reset",
            size_control,
            cfg.size_px != defaults.size_px,
            None,
            cx,
            |this, window, cx| {
                let size_px = NumericConfig::default().size_px;
                this.ac_rally_gear_display.size.update(cx, |input, cx| {
                    input.set_value(size_px.to_string(), window, cx);
                });
                session::update_ac_rally(|cfg| {
                    cfg.gear_display.size_px = size_px;
                });
                cx.notify();
            },
        ))
        .child(setting_row_with_reset(
            colors,
            "字重",
            "整数，范围 300–700，步进 10，默认 700。越大越粗。",
            "acr-gear-weight-reset",
            NumberField::new(&controls.weight).unit_color(colors.disabled),
            cfg.weight != defaults.weight,
            None,
            cx,
            |this, window, cx| {
                reset_field(this, window, cx, |cfg| {
                    cfg.weight = NumericConfig::default().weight;
                });
            },
        ))
        .child(setting_row_with_reset(
            colors,
            "透明度",
            "百分比，范围 0–100，步进 1，默认 100。",
            "acr-gear-opacity-reset",
            NumberField::new(&controls.opacity).unit_color(colors.disabled),
            cfg.opacity != defaults.opacity,
            None,
            cx,
            |this, window, cx| {
                reset_field(this, window, cx, |cfg| {
                    cfg.opacity = NumericConfig::default().opacity;
                });
            },
        ))
        .into_any_element()
}

fn reset_field(
    this: &mut Settings,
    window: &mut Window,
    cx: &mut Context<Settings>,
    update: impl FnOnce(&mut NumericConfig),
) {
    session::update_ac_rally(|cfg| update(&mut cfg.gear_display));
    let cfg = session::ac_rally().gear_display;
    this.ac_rally_gear_display.sync(&cfg, window, cx);
    cx.notify();
}
