use gpui_kit::{Context, IntoElement, div, prelude::*, px, rgb};
use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable, StyledExt, scroll::ScrollableElement, tooltip::Tooltip};

use crate::games::ac_rally::{self, ConnectionStatus};
use crate::session;

use super::AcRallySection;
use super::super::{Settings, colors::Colors};

impl Settings {
    pub(super) fn ac_rally_overview(
        &self,
        colors: &Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let state = ac_rally::collector_state();
        let (shm_state, shm_detail, shm_color) = match &state.status {
            ConnectionStatus::Connected => {
                let pkt = state
                    .snapshot
                    .as_ref()
                    .map(|s| s.physics.packet_id)
                    .unwrap_or(0);
                (
                    "已连接",
                    format!("Local\\acpmf_* · physics packet #{pkt}"),
                    colors.success,
                )
            }
            ConnectionStatus::WaitingForGame => (
                "等待游戏",
                "等待 Assetto Corsa Rally 创建共享内存页面。".to_string(),
                colors.warning,
            ),
            ConnectionStatus::Stopped => (
                "未激活",
                "当前未处于 AC Rally 目标。".to_string(),
                colors.disabled,
            ),
            ConnectionStatus::Error(err) => ("读取异常", err.clone(), rgb(0xff3333)),
        };

        let (session_state, session_detail, session_color) = match &state.snapshot {
            Some(snap) => {
                let car = if snap.static_page.car_model.is_empty() {
                    "未知车型"
                } else {
                    snap.static_page.car_model.as_str()
                };
                let track = if snap.static_page.track.is_empty() {
                    "-"
                } else {
                    snap.static_page.track.as_str()
                };
                (
                    car.to_string(),
                    format!(
                        "赛段：{track} · RPM {}/{}",
                        snap.physics.rpms, snap.physics.current_max_rpm
                    ),
                    colors.success,
                )
            }
            None => (
                "无数据".to_string(),
                "进入赛段后将显示实时车型、赛段与转速上限。".to_string(),
                colors.disabled,
            ),
        };
        let config_path = session::active_path();

        div()
            .flex()
            .flex_col()
            .size_full()
            .overflow_y_scrollbar()
            .p_6()
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w_full()
                            .max_w(px(660.))
                            .flex()
                            .flex_col()
                            .gap_5()
                            .child(self.overview_header(colors))
                            .child(
                                div()
                                    .flex()
                                    .gap_5()
                                    .child(self.ac_rally_status_card(
                                        "ac-rally-shm-status",
                                        "共享内存通道",
                                        shm_state,
                                        &shm_detail,
                                        shm_color,
                                        IconName::Braces,
                                        AcRallySection::SharedMemory,
                                        colors,
                                        cx,
                                    ))
                                    .child(self.ac_rally_status_card(
                                        "ac-rally-session-status",
                                        "车辆与赛段",
                                        &session_state,
                                        &session_detail,
                                        session_color,
                                        IconName::Gauge,
                                        AcRallySection::CarBlinkRpm,
                                        colors,
                                        cx,
                                    )),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .grid()
                                    .grid_cols(5)
                                    .gap_5()
                                    .child(self.ac_rally_placeholder_info_card(colors))
                                    .child(self.overview_config_card(
                                        colors,
                                        config_path.is_some(),
                                        "重置 AC Rally 配置",
                                        cx,
                                    )),
                            )
                            .child(self.overview_launch_card(colors, cx)),
                    ),
            )
    }

    fn ac_rally_placeholder_info_card(&self, colors: &Colors) -> impl IntoElement {
        div()
            .col_span(3)
            .flex()
            .items_center()
            .gap_4()
            .p_5()
            .rounded_lg()
            .bg(colors.container)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(38.))
                    .rounded_md()
                    .bg(colors.background)
                    .child(
                        Icon::new(IconName::Info)
                            .with_size(px(20.))
                            .text_color(colors.selected),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_sm().font_medium().child("独立框架已就绪"))
                    .child(
                        div()
                            .text_xs()
                            .text_color(colors.disabled)
                            .child("AC Rally 配置独立保存在 [ac_rally] 节中，与 Horizon 完全隔离。"),
                    ),
            )
    }

    fn ac_rally_status_card(
        &self,
        id: &'static str,
        label: &'static str,
        value: &str,
        detail: &str,
        value_color: gpui_kit::Rgba,
        icon: IconName,
        section: AcRallySection,
        colors: &Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tooltip = format!("前往{}", section.label());
        div()
            .id(id)
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded_lg()
            .bg(colors.container)
            .border_1()
            .border_color(colors.border)
            .cursor_pointer()
            .hover(|style| style.bg(colors.background))
            .active(|style| style.opacity(0.85))
            .tooltip({
                let tooltip = tooltip.clone();
                move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx)
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.select_ac_rally_section(section, window, cx);
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_sm().text_color(colors.disabled).child(label))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(28.))
                            .rounded_md()
                            .bg(colors.background)
                            .child(
                                Icon::new(icon)
                                    .with_size(px(15.))
                                    .text_color(colors.selected),
                            ),
                    ),
            )
            .child(
                div()
                    .text_lg()
                    .font_medium()
                    .text_color(value_color)
                    .child(value.to_string()),
            )
            .child(
                div()
                    .min_h(px(32.))
                    .text_xs()
                    .text_color(colors.disabled)
                    .child(detail.to_string()),
            )
    }
}
