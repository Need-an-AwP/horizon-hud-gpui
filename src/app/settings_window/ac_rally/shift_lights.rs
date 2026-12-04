use gpui_kit::component::{
    Sizable, Size,
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{AnyElement, Context, Entity, Window, div, prelude::*, px};

use crate::app::settings_window::Settings;
use crate::app::settings_window::colors::Colors;
use crate::components::shared::number_field::{
    NumberField, NumberFieldState, opacity_as_percent, opacity_from_percent,
};
use crate::components::shared::settings_ui::{
    input_apply_control, input_differs, separator, setting_row_with_reset, settings_group,
    subscribe_number_field,
};
use crate::games::ac_rally::{
    AcRallyShiftLightsConfig, DEFAULT_RALLY_1_THICKNESS_PX,
};
use crate::session;

const BLINK_MS_MIN: usize = 20;
const BLINK_MS_MAX: usize = 200;

pub(crate) struct AcRallyShiftLightsControls {
    pub(crate) y: Entity<NumberFieldState>,
    pub(crate) thickness: Entity<InputState>,
    pub(crate) width: Entity<NumberFieldState>,
    pub(crate) lit_opacity: Entity<NumberFieldState>,
    pub(crate) dim_opacity: Entity<NumberFieldState>,
    pub(crate) blink_ms: Entity<NumberFieldState>,
}

impl AcRallyShiftLightsControls {
    pub(crate) fn new(
        cfg: &AcRallyShiftLightsConfig,
        window: &mut Window,
        cx: &mut Context<Settings>,
    ) -> Self {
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
        subscribe_number_field(&y, cx, |value| {
            let y_ratio = (value / 100.0).clamp(0.0, 1.0);
            write_cfg(|cfg| cfg.y_ratio = y_ratio);
        });

        let thickness = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(DEFAULT_RALLY_1_THICKNESS_PX.to_string())
                .default_value(cfg.thickness_px.to_string())
        });
        cx.subscribe_in(
            &thickness,
            window,
            |this, _, event: &InputEvent, _, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => this.ac_rally_shift_lights.apply_thickness(cx),
                _ => {}
            },
        )
        .detach();

        let width = cx.new(|cx| {
            NumberFieldState::builder()
                .min(1.0)
                .max(100.0)
                .step(1.0)
                .default_value(cfg.width_percent as f32)
                .unit("%")
                .decimals(0)
                .build(window, cx)
        });
        subscribe_number_field(&width, cx, |value| {
            let width = (value as usize).clamp(1, 100);
            write_cfg(|cfg| cfg.width_percent = width);
        });

        let lit_opacity = cx.new(|cx| {
            NumberFieldState::builder()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(opacity_as_percent(cfg.lit_opacity))
                .unit("%")
                .decimals(0)
                .build(window, cx)
        });
        let dim_opacity = cx.new(|cx| {
            NumberFieldState::builder()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(opacity_as_percent(cfg.dim_opacity))
                .unit("%")
                .decimals(0)
                .build(window, cx)
        });
        subscribe_number_field(&lit_opacity, cx, |value| {
            write_cfg(|cfg| cfg.lit_opacity = opacity_from_percent(value));
        });
        subscribe_number_field(&dim_opacity, cx, |value| {
            write_cfg(|cfg| cfg.dim_opacity = opacity_from_percent(value));
        });

        let blink_ms = cx.new(|cx| {
            NumberFieldState::builder()
                .min(BLINK_MS_MIN as f32)
                .max(BLINK_MS_MAX as f32)
                .step(5.0)
                .default_value(cfg.blink_ms as f32)
                .unit("ms")
                .decimals(0)
                .build(window, cx)
        });
        subscribe_number_field(&blink_ms, cx, |value| {
            let blink_ms = (value as usize).clamp(BLINK_MS_MIN, BLINK_MS_MAX);
            write_cfg(|cfg| cfg.blink_ms = blink_ms);
        });

        Self {
            y,
            thickness,
            width,
            lit_opacity,
            dim_opacity,
            blink_ms,
        }
    }

    pub(crate) fn sync(
        &self,
        cfg: &AcRallyShiftLightsConfig,
        window: &mut Window,
        cx: &mut Context<Settings>,
    ) {
        self.y.update(cx, |field, cx| {
            field.set_value(cfg.y_ratio * 100.0, window, cx);
        });
        self.thickness.update(cx, |input, cx| {
            input.set_value(cfg.thickness_px.to_string(), window, cx);
        });
        self.width.update(cx, |field, cx| {
            field.set_value(cfg.width_percent as f32, window, cx);
        });
        self.lit_opacity.update(cx, |field, cx| {
            field.set_value(opacity_as_percent(cfg.lit_opacity), window, cx);
        });
        self.dim_opacity.update(cx, |field, cx| {
            field.set_value(opacity_as_percent(cfg.dim_opacity), window, cx);
        });
        self.blink_ms.update(cx, |field, cx| {
            field.set_value(cfg.blink_ms as f32, window, cx);
        });
    }

    pub(crate) fn apply_thickness(&self, cx: &mut Context<Settings>) {
        let value = self.thickness.read(cx).value().to_string();
        if let Ok(thickness) = value.trim().parse::<usize>()
            && thickness > 0
        {
            write_cfg(|cfg| cfg.thickness_px = thickness);
        }
        cx.notify();
    }
}

pub(super) fn render_settings(
    view: &Settings,
    colors: &Colors,
    cx: &mut Context<Settings>,
) -> AnyElement {
    let cfg = session::ac_rally().shift_lights;
    let defaults = AcRallyShiftLightsConfig::default();
    let controls = &view.ac_rally_shift_lights;
    let thickness_control = input_apply_control(
        Input::new(&controls.thickness)
            .w(px(96.))
            .with_size(Size::Medium),
        Some("px"),
        "acr-rally-thickness-apply",
        input_differs(&controls.thickness, cfg.thickness_px, cx),
        colors,
        cx,
        |this, _, cx| this.ac_rally_shift_lights.apply_thickness(cx),
    );

    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(
            div().text_xs().text_color(colors.warning).child(
                "此窗口拥有焦点时会暂时覆盖「仅游戏时显示」，强制显示 HUD，便于预览。失焦、离开此页或关闭设置后恢复。",
            ),
        )
        .child(
            settings_group(colors, "样式与位置", "Rally 1 横向五段灯条。")
                .child(setting_row_with_reset(
                    colors,
                    "垂直位置",
                    "百分比，范围 0–100，步进 0.5，默认 0。",
                    "acr-rally-y-reset",
                    NumberField::new(&controls.y).unit_color(colors.disabled),
                    cfg.y_ratio != defaults.y_ratio,
                    None,
                    cx,
                    reset_y,
                )),
        )
        .child(separator(colors))
        .child(
            settings_group(colors, "尺寸与布局", "宽度与厚度。")
                .child(setting_row_with_reset(
                    colors,
                    "宽度比例",
                    "百分比，范围 1–100，步进 1，默认 100。",
                    "acr-rally-width-reset",
                    NumberField::new(&controls.width).unit_color(colors.disabled),
                    cfg.width_percent != defaults.width_percent,
                    None,
                    cx,
                    reset_width,
                ))
                .child(setting_row_with_reset(
                    colors,
                    "厚度",
                    "正整数，单位 px，默认 90。",
                    "acr-rally-thickness-reset",
                    thickness_control,
                    cfg.thickness_px != defaults.thickness_px,
                    None,
                    cx,
                    reset_thickness,
                )),
        )
        .child(separator(colors))
        .child(
            settings_group(
                colors,
                "显示效果",
                "闪烁速度与透明度（各车型闪烁转速可在「车辆闪烁转速」页单独设置）。",
            )
            .child(setting_row_with_reset(
                colors,
                "闪烁速度",
                    "整数毫秒，范围 20–200，步进 5，默认 80。越小越快。",
                    "acr-rally-blink-ms-reset",
                    NumberField::new(&controls.blink_ms).unit_color(colors.disabled),
                    cfg.blink_ms != defaults.blink_ms,
                    None,
                    cx,
                    reset_blink_ms,
                ))
                .child(setting_row_with_reset(
                    colors,
                    "亮起透明度",
                    "百分比，范围 0–100，步进 1，默认 70。",
                    "acr-rally-lit-opacity-reset",
                    NumberField::new(&controls.lit_opacity).unit_color(colors.disabled),
                    cfg.lit_opacity != defaults.lit_opacity,
                    None,
                    cx,
                    reset_lit_opacity,
                ))
                .child(setting_row_with_reset(
                    colors,
                    "熄灭透明度",
                    "百分比，范围 0–100，步进 1，默认 50。",
                    "acr-rally-dim-opacity-reset",
                    NumberField::new(&controls.dim_opacity).unit_color(colors.disabled),
                    cfg.dim_opacity != defaults.dim_opacity,
                    None,
                    cx,
                    reset_dim_opacity,
                )),
        )
        .into_any_element()
}

fn write_cfg(f: impl FnOnce(&mut AcRallyShiftLightsConfig)) {
    session::update_ac_rally(|cfg| f(&mut cfg.shift_lights));
}

fn reset_y(this: &mut Settings, window: &mut Window, cx: &mut Context<Settings>) {
    let value = AcRallyShiftLightsConfig::default().y_ratio;
    write_cfg(|cfg| cfg.y_ratio = value);
    this.ac_rally_shift_lights.y.update(cx, |field, cx| {
        field.set_value(value * 100.0, window, cx);
    });
    cx.notify();
}

fn reset_width(this: &mut Settings, window: &mut Window, cx: &mut Context<Settings>) {
    let value = AcRallyShiftLightsConfig::default().width_percent;
    write_cfg(|cfg| cfg.width_percent = value);
    this.ac_rally_shift_lights.width.update(cx, |field, cx| {
        field.set_value(value as f32, window, cx);
    });
    cx.notify();
}

fn reset_thickness(this: &mut Settings, window: &mut Window, cx: &mut Context<Settings>) {
    let value = AcRallyShiftLightsConfig::default().thickness_px;
    write_cfg(|cfg| cfg.thickness_px = value);
    this.ac_rally_shift_lights
        .thickness
        .update(cx, |input, cx| {
            input.set_value(value.to_string(), window, cx);
        });
    cx.notify();
}

fn reset_blink_ms(this: &mut Settings, window: &mut Window, cx: &mut Context<Settings>) {
    let value = AcRallyShiftLightsConfig::default().blink_ms;
    write_cfg(|cfg| cfg.blink_ms = value);
    this.ac_rally_shift_lights.blink_ms.update(cx, |field, cx| {
        field.set_value(value as f32, window, cx);
    });
    cx.notify();
}

fn reset_lit_opacity(this: &mut Settings, window: &mut Window, cx: &mut Context<Settings>) {
    let value = AcRallyShiftLightsConfig::default().lit_opacity;
    write_cfg(|cfg| cfg.lit_opacity = value);
    this.ac_rally_shift_lights
        .lit_opacity
        .update(cx, |field, cx| {
            field.set_value(opacity_as_percent(value), window, cx);
        });
    cx.notify();
}

fn reset_dim_opacity(this: &mut Settings, window: &mut Window, cx: &mut Context<Settings>) {
    let value = AcRallyShiftLightsConfig::default().dim_opacity;
    write_cfg(|cfg| cfg.dim_opacity = value);
    this.ac_rally_shift_lights
        .dim_opacity
        .update(cx, |field, cx| {
            field.set_value(opacity_as_percent(value), window, cx);
        });
    cx.notify();
}
