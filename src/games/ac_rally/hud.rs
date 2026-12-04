use gpui_kit::component::StyledExt;
use gpui_kit::{
    Bounds, Div, FontWeight, Hsla, IntoElement, PathBuilder, Pixels, Rgba, Window, canvas, div,
    hsla, point, prelude::*, px, relative, rgb,
};

use crate::components::gear_display::numeric::NumericConfig;
use crate::components::shared::color::with_opacity;
use crate::components::shared::rpm_math::is_blink_lit;
use crate::core::props::GearValue;

use super::raw::AcRallySnapshot;
use super::shared_memory::{
    CollectorState, ConnectionStatus, RPM_HISTORY_LEN, TelemetryHistory,
};
use super::{AcRallyCarProfile, AcRallyConfig, AcRallyShiftLightsConfig, default_car_blink_rpm};

const LIGHT_STEPS: usize = 3;
const GRID_COLUMNS: u16 = 7;
/// 从左到右：绿、黄、红、黄、绿。跨列 1、1、3、1、1，对应宽度 1/7、1/7、3/7、1/7、1/7。
const ZONE_SPANS: [u16; 5] = [1, 1, 3, 1, 1];
const ZONE_COLORS: [u32; 5] = [0x22cc44, 0xffcc22, 0xff3333, 0xffcc22, 0x22cc44];
/// 点亮阶段：两侧绿为 0，两侧黄为 1，中间红为 2。
const ZONE_STEPS: [usize; 5] = [0, 1, 2, 1, 0];
const DIM_COLOR: u32 = 0x2a2a2a;
const FORWARD_GEAR_COLOR: u32 = 0xffffff;
const REVERSE_GEAR_COLOR: u32 = 0xffcc22;

pub(crate) fn render_hud(state: &CollectorState, cfg: &AcRallyConfig, now_ms: u128) -> Div {
    div()
        .relative()
        .size_full()
        .bg(hsla(0.0, 0.0, 0.0, 0.0))
        .when(cfg.debug_overlay_visible, |el| {
            el.child(render_debug_overlay(state))
        })
        .child(render_rally_1_shift_lights(
            state,
            &cfg.shift_lights,
            &cfg.cars,
            now_ms,
        ))
        .child(render_numeric_gear(state, &cfg.gear_display))
}

fn render_rally_1_shift_lights(
    state: &CollectorState,
    cfg: &AcRallyShiftLightsConfig,
    cars: &[AcRallyCarProfile],
    now_ms: u128,
) -> impl IntoElement {
    let thickness = cfg.thickness_px.max(1) as f32;
    let (on_count, flash) = if crate::session::force_hud_visible() {
        (LIGHT_STEPS, false)
    } else {
        match state.snapshot.as_ref() {
            Some(snap) if snap.physics.current_max_rpm > 0 => {
                let max_rpm = snap.physics.current_max_rpm as u32;
                let rpm = snap.physics.rpms.max(0) as f32;
                let blink_rpm = cars
                    .iter()
                    .find(|car| car.car_model == snap.static_page.car_model)
                    .map(|car| car.blink_rpm)
                    .unwrap_or_else(|| default_car_blink_rpm(max_rpm)) as f32;
                if rpm <= 0.0 {
                    (0, false)
                } else if blink_rpm <= 0.0 {
                    (LIGHT_STEPS, true)
                } else {
                    let ratio = rpm / blink_rpm;
                    if ratio >= 1.0 {
                        (LIGHT_STEPS, true)
                    } else if ratio >= 0.90 {
                        (3, false)
                    } else if ratio >= 0.75 {
                        (2, false)
                    } else if ratio >= 0.55 {
                        (1, false)
                    } else {
                        (0, false)
                    }
                }
            }
            _ => (0, false),
        }
    };

    let blinking_on = !flash || is_blink_lit(now_ms, cfg.blink_ms);
    let zone_colors: [Rgba; 5] = std::array::from_fn(|index| {
        if blinking_on && ZONE_STEPS[index] < on_count {
            with_opacity(ZONE_COLORS[index], cfg.lit_opacity)
        } else {
            with_opacity(DIM_COLOR, cfg.dim_opacity)
        }
    });

    let strip = div()
        .grid()
        .grid_cols(GRID_COLUMNS)
        .grid_rows(1)
        .w_full()
        .h(px(thickness))
        .children(
            ZONE_SPANS
                .into_iter()
                .zip(zone_colors)
                .map(|(span, color)| div().col_span(span).size_full().bg(color)),
        );

    div()
        .absolute()
        .top(relative(cfg.y_ratio.clamp(0.0, 1.0)))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(
            div()
                .w(relative(cfg.width_percent.clamp(1, 100) as f32 / 100.0))
                .child(strip),
        )
}

fn render_numeric_gear(state: &CollectorState, cfg: &NumericConfig) -> impl IntoElement {
    let gear = state
        .snapshot
        .as_ref()
        .map(|snap| ac_gear_value(snap.physics.gear))
        .unwrap_or(GearValue::Disconnected);
    let text = match gear {
        GearValue::Disconnected => "-".to_string(),
        GearValue::Reverse => "R".to_string(),
        GearValue::Neutral => "N".to_string(),
        GearValue::Forward(g) => g.to_string(),
    };
    let color_hex = match gear {
        GearValue::Reverse => REVERSE_GEAR_COLOR,
        GearValue::Disconnected | GearValue::Neutral | GearValue::Forward(_) => FORWARD_GEAR_COLOR,
    };
    let size = cfg.size_px.max(1) as f32;
    let width = text.chars().count() as f32 * size * 0.6;
    let color = with_opacity(color_hex, cfg.opacity);

    div()
        .absolute()
        .left(relative(cfg.x_ratio.clamp(0.0, 1.0)))
        .top(relative(cfg.y_ratio.clamp(0.0, 1.0)))
        .ml(px(-width / 2.0))
        .font_family("Bahnschrift")
        .font_weight(FontWeight(cfg.weight.clamp(300.0, 700.0)))
        .text_size(px(size))
        .line_height(relative(1.0))
        .text_color(color)
        .child(text)
}

fn ac_gear_value(raw: i32) -> GearValue {
    match raw {
        0 => GearValue::Reverse,
        1 => GearValue::Neutral,
        g if g >= 2 => GearValue::Forward((g - 1).min(u8::MAX as i32) as u8),
        _ => GearValue::Disconnected,
    }
}

fn render_debug_overlay(state: &CollectorState) -> Div {
    let (status_text, status_color) = match &state.status {
        ConnectionStatus::Connected => ("已连接".to_string(), rgb(0x4ade80)),
        ConnectionStatus::WaitingForGame => (
            "等待游戏共享内存 (Local\\acpmf_*)".to_string(),
            rgb(0xfacc15),
        ),
        ConnectionStatus::Stopped => ("采集通道未启动".to_string(), rgb(0x94a3b8)),
        ConnectionStatus::Error(err) => (format!("读取异常：{err}"), rgb(0xf87171)),
    };

    div()
        .flex()
        .flex_col()
        .gap_3()
        .size_full()
        .p_4()
        .child(
            div()
                .flex()
                .flex_col()
                .self_end()
                .gap_2()
                .p_3()
                .rounded_lg()
                .bg(hsla(0.0, 0.0, 0.04, 0.76))
                .border_1()
                .border_color(hsla(0.0, 0.0, 1.0, 0.14))
                .text_color(rgb(0xf1f5f9))
                .text_xs()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .pb_1()
                        .border_b_1()
                        .border_color(hsla(0.0, 0.0, 1.0, 0.12))
                        .child(
                            div()
                                .font_semibold()
                                .text_color(rgb(0x38bdf8))
                                .child("AC Rally Shared Memory · 测试覆盖层"),
                        )
                        .child(div().font_medium().text_color(status_color).child(status_text)),
                )
                .map(|el| match &state.snapshot {
                    Some(snapshot) => el.child(render_snapshot_columns(snapshot)),
                    None => el.child(
                        div()
                            .text_color(rgb(0x94a3b8))
                            .child("启动 Assetto Corsa Rally 进入赛段后将在此显示全部已验证共享内存字段。"),
                    ),
                }),
        )
        .when_some(state.snapshot.as_ref(), |el, snapshot| {
            el.child(render_transparent_charts(&state.history, snapshot))
        })
}

fn render_snapshot_columns(snap: &AcRallySnapshot) -> impl IntoElement {
    let s = &snap.static_page;
    let p = &snap.physics;
    let g = &snap.graphics;

    let rpm_ratio = if p.current_max_rpm > 0 {
        (p.rpms as f32 / p.current_max_rpm as f32) * 100.0
    } else {
        0.0
    };
    let active_coords = g
        .car_coordinates
        .iter()
        .filter(|c| c[0] != 0.0 || c[1] != 0.0 || c[2] != 0.0)
        .count();

    let col1 = div()
        .flex()
        .flex_col()
        .gap_2()
        .w(px(300.))
        .child(
            section_box("Static (acpmf_static)")
                .child(kv("car_model", empty_dash(&s.car_model)))
                .child(kv("track", empty_dash(&s.track)))
                .child(kv("player_name", empty_dash(&s.player_name)))
                .child(kv(
                    "track_spline_length",
                    format!("{:.2} m", s.track_spline_length),
                )),
        )
        .child(
            section_box("Graphics (acpmf_graphics)")
                .child(kv("packet_id", g.packet_id.to_string()))
                .child(kv("current_time", empty_dash(&g.current_time)))
                .child(kv(
                    "distance_traveled",
                    format!("{:.2} m", g.distance_traveled),
                ))
                .child(kv(
                    "car_coordinates[0]",
                    format!("{} (non-zero: {active_coords}/60)", fmt3(g.car_coordinates[0])),
                )),
        )
        .child(
            section_box("Physics · Engine & Inputs")
                .child(kv("packet_id", p.packet_id.to_string()))
                .child(kv(
                    "rpms / current_max_rpm",
                    format!("{} / {} ({rpm_ratio:.1}%)", p.rpms, p.current_max_rpm),
                ))
                .child(kv(
                    "gear",
                    format!("{} (raw: {})", format_ac_gear(p.gear), p.gear),
                ))
                .child(kv("speed_kmh", format!("{:.1} km/h", p.speed_kmh)))
                .child(kv(
                    "gas / brake / clutch",
                    format!("{:.3} / {:.3} / {:.3}", p.gas, p.brake, p.clutch),
                ))
                .child(kv("steer_angle", format!("{:.4}", p.steer_angle)))
                .child(kv("brake_bias", format!("{:.3}", p.brake_bias)))
                .child(kv(
                    "fuel / water_temp",
                    format!(
                        "{:.2} L / {:.1} °C ({:.0}K)",
                        p.fuel,
                        kelvin_to_c(p.water_temp),
                        p.water_temp
                    ),
                ))
                .child(kv(
                    "ignition / starter / running",
                    format!("{} / {} / {}", p.ignition_on, p.starter_engine_on, p.is_engine_running),
                )),
        );

    let col2 = div()
        .flex()
        .flex_col()
        .gap_2()
        .w(px(300.))
        .child(
            section_box("Physics · Motion & Attitude")
                .child(kv("velocity", fmt3(p.velocity)))
                .child(kv("local_velocity", fmt3(p.local_velocity)))
                .child(kv("local_angular_vel", fmt3(p.local_angular_vel)))
                .child(kv("acc_g", fmt3(p.acc_g)))
                .child(kv(
                    "heading / pitch / roll",
                    format!("{:.3} / {:.3} / {:.3}", p.heading, p.pitch, p.roll),
                )),
        )
        .child(
            section_box("Physics · Assists, Env & FFB")
                .child(kv("tc / abs", format!("{:.3} / {:.3}", p.tc, p.abs)))
                .child(kv(
                    "air_temp / road_temp",
                    format!(
                        "{:.1} °C / {:.1} °C ({:.0}K/{:.0}K)",
                        kelvin_to_c(p.air_temp),
                        kelvin_to_c(p.road_temp),
                        p.air_temp,
                        p.road_temp
                    ),
                ))
                .child(kv("final_ff", format!("{:.4}", p.final_ff)))
                .child(kv("slip_vibrations", format!("{:.4}", p.slip_vibrations)))
                .child(kv("road_vibrations", format!("{:.4}", p.road_vibrations)))
                .child(kv("abs_vibrations", format!("{:.4}", p.abs_vibrations))),
        );

    let col3 = div()
        .flex()
        .flex_col()
        .gap_2()
        .w(px(410.))
        .child(
            section_box("Physics · Wheels & Tyres (FL / FR / RL / RR)")
                .child(kv("wheel_slip", fmt4(p.wheel_slip)))
                .child(kv("wheel_load", fmt4_1(p.wheel_load)))
                .child(kv("wheel_pressure", fmt4(p.wheel_pressure)))
                .child(kv("wheel_angular_speed", fmt4(p.wheel_angular_speed)))
                .child(kv(
                    "tyre_core_temp (°C)",
                    fmt4_1(kelvin4_to_c(p.tyre_core_temperature)),
                ))
                .child(kv("suspension_travel", fmt4_3(p.suspension_travel)))
                .child(kv("brake_temp (°C)", fmt4_1(kelvin4_to_c(p.brake_temp))))
                .child(kv("mz", fmt4_1(p.mz)))
                .child(kv("fx", fmt4_1(p.fx)))
                .child(kv("fy", fmt4_1(p.fy)))
                .child(kv("slip_ratio", fmt4_3(p.slip_ratio)))
                .child(kv("slip_angle", fmt4_3(p.slip_angle))),
        )
        .child(
            section_box("Physics · Tyre Contact (FL / FR / RL / RR)")
                .child(kv("point[FL/FR]", format!("{} | {}", fmt3(p.tyre_contact_point[0]), fmt3(p.tyre_contact_point[1]))))
                .child(kv("point[RL/RR]", format!("{} | {}", fmt3(p.tyre_contact_point[2]), fmt3(p.tyre_contact_point[3]))))
                .child(kv("normal[FL/FR]", format!("{} | {}", fmt3(p.tyre_contact_normal[0]), fmt3(p.tyre_contact_normal[1]))))
                .child(kv("normal[RL/RR]", format!("{} | {}", fmt3(p.tyre_contact_normal[2]), fmt3(p.tyre_contact_normal[3]))))
                .child(kv("heading[FL/FR]", format!("{} | {}", fmt3(p.tyre_contact_heading[0]), fmt3(p.tyre_contact_heading[1]))))
                .child(kv("heading[RL/RR]", format!("{} | {}", fmt3(p.tyre_contact_heading[2]), fmt3(p.tyre_contact_heading[3])))),
        );

    div()
        .flex()
        .flex_row()
        .items_start()
        .gap_3()
        .child(col1)
        .child(col2)
        .child(col3)
}

const CHART_INFO_WIDTH: f32 = 240.0;
const CHART_Y_AXIS_WIDTH: f32 = 58.0;
const CHART_TIME_DIVISIONS: usize = 5;

fn render_transparent_charts(history: &TelemetryHistory, snap: &AcRallySnapshot) -> Div {
    let p = &snap.physics;
    let current_fx_sum: f32 = p.fx.iter().sum();

    div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .flex_1()
        .min_h_0()
        .child(render_rpm_chart(
            history.rpm.clone(),
            p.rpms as f32,
            p.current_max_rpm as f32,
        ))
        .child(render_four_wheel_chart(
            "Wheel Slip",
            history.wheel_slip.clone(),
            p.wheel_slip,
            false,
            2,
        ))
        .child(render_four_wheel_chart(
            "Slip Ratio 纵向滑移率",
            history.slip_ratio.clone(),
            p.slip_ratio,
            true,
            3,
        ))
        .child(render_signed_single_chart(
            "sum(fx) 纵向轮胎合力",
            history.fx_sum.clone(),
            current_fx_sum,
            "N",
            0,
            10.0,
            rgb(0x33ccff),
        ))
        .child(render_signed_single_chart(
            "acc_g[2] 纵向加速度",
            history.lon_g.clone(),
            p.acc_g[2],
            "G",
            3,
            0.02,
            rgb(0x66ff99),
        ))
        .child(render_time_axis_footer())
}

fn render_chart_lane(
    info: Div,
    y_max_label: String,
    y_min_label: String,
    plot: impl IntoElement,
) -> Div {
    div()
        .flex()
        .flex_row()
        .gap_2()
        .w_full()
        .flex_1()
        .min_h_0()
        .child(
            info.w(px(CHART_INFO_WIDTH))
                .flex_none()
                .flex()
                .flex_col()
                .justify_center()
                .gap_0p5(),
        )
        .child(
            div()
                .w(px(CHART_Y_AXIS_WIDTH))
                .flex_none()
                .h_full()
                .flex()
                .flex_col()
                .items_end()
                .justify_between()
                .text_xs()
                .text_color(hsla(0.0, 0.0, 1.0, 0.65))
                .child(y_max_label)
                .child(y_min_label),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .h_full()
                .min_h_0()
                .border_1()
                .border_color(hsla(0.0, 0.0, 1.0, 0.14))
                .child(plot),
        )
}

fn render_time_axis_footer() -> Div {
    let step = RPM_HISTORY_LEN / CHART_TIME_DIVISIONS;
    let mut ruler = div()
        .flex_1()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .text_xs()
        .text_color(hsla(0.0, 0.0, 1.0, 0.55));

    for i in 0..=CHART_TIME_DIVISIONS {
        let label = if i == CHART_TIME_DIVISIONS {
            "NOW".to_string()
        } else {
            let frames_ago = RPM_HISTORY_LEN.saturating_sub(i * step);
            format!("-{frames_ago}f")
        };
        ruler = ruler.child(label);
    }

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .w_full()
        .flex_none()
        .child(
            div()
                .w(px(CHART_INFO_WIDTH))
                .flex_none()
                .text_xs()
                .text_color(hsla(0.0, 0.0, 1.0, 0.45))
                .child(format!("时间轴对齐 · {RPM_HISTORY_LEN} samples")),
        )
        .child(div().w(px(CHART_Y_AXIS_WIDTH)).flex_none())
        .child(ruler)
}

fn render_rpm_chart(samples: Vec<f32>, current_rpm: f32, max_rpm: f32) -> Div {
    let (raw_min, raw_max) = sample_min_max(&samples, current_rpm);
    let span = (raw_max - raw_min).max(0.0);
    let (y_min, y_max) = unsigned_range(&samples, current_rpm);
    let line_color = rgb(0xffffff);

    let info = div()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(rgb(0xe2e8f0))
                        .child("RPM"),
                )
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(line_color)
                        .child(format!("{:.0} / {:.0}", current_rpm, max_rpm)),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(hsla(0.0, 0.0, 1.0, 0.68))
                .child(format!(
                    "min {:.0} · max {:.0} · Δ {:.0}",
                    raw_min, raw_max, span
                )),
        );

    let plot = canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            paint_time_grid(bounds, CHART_TIME_DIVISIONS, window);
            paint_mid_line(bounds, window);
            let plot_bounds = inset_vertical(bounds, px(3.0));
            paint_history_line(&samples, plot_bounds, y_min, y_max, line_color, window);
        },
    )
    .size_full();

    render_chart_lane(info, format!("{:.0}", y_max), format!("{:.0}", y_min), plot)
}

fn render_signed_single_chart(
    title: &'static str,
    samples: Vec<f32>,
    current: f32,
    unit: &'static str,
    decimals: usize,
    min_span: f32,
    line_color: Rgba,
) -> Div {
    let (raw_min, raw_max) = signed_sample_min_max(&samples, current);
    let span = (raw_max - raw_min).max(0.0);
    let (y_min, y_max) = dynamic_signed_range(raw_min, raw_max, min_span);
    let zero_color = hsla(35.0 / 360.0, 1.0, 0.60, 0.65);

    let info = div()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(rgb(0xe2e8f0))
                        .child(title),
                )
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .text_color(line_color)
                        .child(format!("{} {unit}", fmt_prec(current, decimals))),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(hsla(0.0, 0.0, 1.0, 0.68))
                .child(format!(
                    "min {} · max {} · Δ {}",
                    fmt_prec(raw_min, decimals),
                    fmt_prec(raw_max, decimals),
                    fmt_prec(span, decimals)
                )),
        );

    let plot = canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            paint_time_grid(bounds, CHART_TIME_DIVISIONS, window);
            let plot_bounds = inset_vertical(bounds, px(3.0));
            if y_min <= 0.0 && y_max >= 0.0 {
                paint_level_line(plot_bounds, 0.0, y_min, y_max, zero_color, window);
            }
            paint_history_line(&samples, plot_bounds, y_min, y_max, line_color, window);
        },
    )
    .size_full();

    render_chart_lane(
        info,
        fmt_prec(y_max, decimals),
        fmt_prec(y_min, decimals),
        plot,
    )
}

fn render_four_wheel_chart(
    title: &'static str,
    samples: Vec<[f32; 4]>,
    current: [f32; 4],
    signed: bool,
    decimals: usize,
) -> Div {
    let colors = [
        rgb(0x38bdf8), // FL
        rgb(0x4ade80), // FR
        rgb(0xfbbf24), // RL
        rgb(0xf472b6), // RR
    ];
    let zero_color = hsla(35.0 / 360.0, 1.0, 0.60, 0.65);
    let (y_min, y_max) = if signed {
        four_wheel_signed_range(&samples, current, 0.02)
    } else {
        wheel_slip_range(&samples, current)
    };

    let info = div()
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(rgb(0xe2e8f0))
                .child(title),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .text_xs()
                .font_medium()
                .child(
                    div()
                        .text_color(colors[0])
                        .child(format!("FL {}", fmt_prec(current[0], decimals))),
                )
                .child(
                    div()
                        .text_color(colors[1])
                        .child(format!("FR {}", fmt_prec(current[1], decimals))),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .text_xs()
                .font_medium()
                .child(
                    div()
                        .text_color(colors[2])
                        .child(format!("RL {}", fmt_prec(current[2], decimals))),
                )
                .child(
                    div()
                        .text_color(colors[3])
                        .child(format!("RR {}", fmt_prec(current[3], decimals))),
                ),
        );

    let plot = canvas(
        move |_, _, _| {},
        move |bounds, _, window, _| {
            paint_time_grid(bounds, CHART_TIME_DIVISIONS, window);
            let plot_bounds = inset_vertical(bounds, px(3.0));
            if signed && y_min <= 0.0 && y_max >= 0.0 {
                paint_level_line(plot_bounds, 0.0, y_min, y_max, zero_color, window);
            } else if !signed {
                paint_mid_line(bounds, window);
            }
            for wheel in 0..4 {
                let series: Vec<f32> = samples.iter().map(|s| s[wheel]).collect();
                paint_history_line(&series, plot_bounds, y_min, y_max, colors[wheel], window);
            }
        },
    )
    .size_full();

    render_chart_lane(
        info,
        fmt_prec(y_max, decimals),
        fmt_prec(y_min, decimals),
        plot,
    )
}

fn signed_sample_min_max(samples: &[f32], current: f32) -> (f32, f32) {
    let mut min = current;
    let mut max = current;
    for &value in samples {
        min = min.min(value);
        max = max.max(value);
    }
    (min, max)
}

fn dynamic_signed_range(raw_min: f32, raw_max: f32, min_span: f32) -> (f32, f32) {
    let range = raw_max - raw_min;
    if range < min_span {
        let mid = (raw_min + raw_max) * 0.5;
        let half = min_span * 0.5;
        (mid - half, mid + half)
    } else {
        let pad = range * 0.05;
        (raw_min - pad, raw_max + pad)
    }
}

fn four_wheel_signed_range(samples: &[[f32; 4]], current: [f32; 4], min_span: f32) -> (f32, f32) {
    let mut min = f32::MAX;
    let mut max = f32::MIN;
    for value in current {
        min = min.min(value);
        max = max.max(value);
    }
    for frame in samples {
        for &value in frame {
            min = min.min(value);
            max = max.max(value);
        }
    }
    dynamic_signed_range(min, max, min_span)
}

fn fmt_prec(value: f32, decimals: usize) -> String {
    format!("{value:.decimals$}")
}

fn wheel_slip_range(samples: &[[f32; 4]], current: [f32; 4]) -> (f32, f32) {
    let mut min = f32::MAX;
    let mut max = f32::MIN;
    for value in current {
        min = min.min(value);
        max = max.max(value);
    }
    for frame in samples {
        for &value in frame {
            min = min.min(value);
            max = max.max(value);
        }
    }
    min = min.max(0.0);
    max = max.max(0.0);
    let range = max - min;
    if range < 0.1 {
        max = min + 0.1;
    } else {
        let pad = range * 0.05;
        min = (min - pad).max(0.0);
        max += pad;
    }
    (min, max)
}

fn sample_min_max(samples: &[f32], current: f32) -> (f32, f32) {
    let mut min = current;
    let mut max = current;
    for &value in samples {
        min = min.min(value);
        max = max.max(value);
    }
    (min.max(0.0), max.max(0.0))
}

fn unsigned_range(samples: &[f32], current: f32) -> (f32, f32) {
    let (mut min, mut max) = sample_min_max(samples, current);
    let range = max - min;
    if range < 1.0 {
        max = min + 1.0;
    } else {
        let pad = range * 0.05;
        min = (min - pad).max(0.0);
        max += pad;
    }
    (min, max)
}

fn inset_vertical(mut bounds: Bounds<Pixels>, pad: Pixels) -> Bounds<Pixels> {
    if bounds.size.height > pad * 2.0 {
        bounds.origin.y += pad;
        bounds.size.height -= pad * 2.0;
    }
    bounds
}

fn value_y(value: f32, min: f32, max: f32, bounds: Bounds<Pixels>) -> Pixels {
    let range = (max - min).max(f32::EPSILON);
    bounds.origin.y + bounds.size.height * (1.0 - (value - min) / range)
}

fn paint_time_grid(bounds: Bounds<Pixels>, divisions: usize, window: &mut Window) {
    let grid_color = hsla(0.0, 0.0, 1.0, 0.10);
    for i in 1..divisions {
        let frac = i as f32 / divisions as f32;
        let x = bounds.origin.x + bounds.size.width * frac;
        let mut builder = PathBuilder::stroke(px(1.0));
        builder.move_to(point(x, bounds.origin.y));
        builder.line_to(point(x, bounds.origin.y + bounds.size.height));
        if let Ok(path) = builder.build() {
            window.paint_path(path, grid_color);
        }
    }
}

fn paint_mid_line(bounds: Bounds<Pixels>, window: &mut Window) {
    let y = bounds.origin.y + bounds.size.height * 0.5;
    let mut builder = PathBuilder::stroke(px(1.0));
    builder.move_to(point(bounds.origin.x, y));
    builder.line_to(point(bounds.origin.x + bounds.size.width, y));
    if let Ok(path) = builder.build() {
        window.paint_path(path, hsla(0.0, 0.0, 1.0, 0.07));
    }
}

fn paint_level_line(
    bounds: Bounds<Pixels>,
    value: f32,
    min: f32,
    max: f32,
    color: Hsla,
    window: &mut Window,
) {
    let y = value_y(value, min, max, bounds);
    let mut builder = PathBuilder::stroke(px(1.0));
    builder.move_to(point(bounds.origin.x, y));
    builder.line_to(point(bounds.origin.x + bounds.size.width, y));
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn paint_history_line(
    samples: &[f32],
    bounds: Bounds<Pixels>,
    min: f32,
    max: f32,
    color: Rgba,
    window: &mut Window,
) {
    if samples.len() < 2 {
        return;
    }
    let mut builder = PathBuilder::stroke(px(1.5));
    let w = bounds.size.width;
    let denom = (RPM_HISTORY_LEN - 1).max(1) as f32;
    let start_offset = RPM_HISTORY_LEN.saturating_sub(samples.len());
    for (i, value) in samples.iter().enumerate() {
        let slot = (start_offset + i) as f32;
        let x = bounds.origin.x + w * (slot / denom);
        let y = value_y(*value, min, max, bounds);
        let p = point(x, y);
        if i == 0 {
            builder.move_to(p);
        } else {
            builder.line_to(p);
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn section_box(title: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .p_2()
        .rounded_md()
        .bg(hsla(0.0, 0.0, 1.0, 0.04))
        .child(
            div()
                .pb_0p5()
                .font_semibold()
                .text_color(rgb(0x93c5fd))
                .child(title),
        )
}

fn kv(label: &'static str, value: String) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .child(div().text_color(rgb(0x94a3b8)).flex_none().child(label))
        .child(div().text_color(rgb(0xf8fafc)).child(value))
}

fn empty_dash(text: &str) -> String {
    if text.is_empty() {
        "-".to_string()
    } else {
        text.to_string()
    }
}

fn format_ac_gear(raw: i32) -> String {
    match raw {
        0 => "R".to_string(),
        1 => "N".to_string(),
        g if g >= 2 => (g - 1).to_string(),
        _ => raw.to_string(),
    }
}

fn kelvin_to_c(k: f32) -> f32 {
    k - 273.15
}

fn kelvin4_to_c(k: [f32; 4]) -> [f32; 4] {
    [
        k[0] - 273.15,
        k[1] - 273.15,
        k[2] - 273.15,
        k[3] - 273.15,
    ]
}

fn fmt3(v: [f32; 3]) -> String {
    format!("{:.2}, {:.2}, {:.2}", v[0], v[1], v[2])
}

fn fmt4(v: [f32; 4]) -> String {
    format!("{:.2} / {:.2} / {:.2} / {:.2}", v[0], v[1], v[2], v[3])
}

fn fmt4_1(v: [f32; 4]) -> String {
    format!("{:.1} / {:.1} / {:.1} / {:.1}", v[0], v[1], v[2], v[3])
}

fn fmt4_3(v: [f32; 4]) -> String {
    format!("{:.3} / {:.3} / {:.3} / {:.3}", v[0], v[1], v[2], v[3])
}
