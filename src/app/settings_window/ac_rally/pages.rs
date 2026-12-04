use gpui_kit::{Context, IntoElement, div, prelude::*, px};
use gpui_kit::component::{Icon, Sizable, scroll::ScrollableElement};

use crate::session;

use super::{AcRallySection, car_blink, gear_display, shift_lights};
use super::super::{Settings, colors::Colors};

impl Settings {
    fn ac_rally_hud_settings(
        &self,
        colors: &Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let cfg = session::ac_rally();
        let only_show_in_game = cfg.only_show_in_game;
        let only_show_in_race = cfg.only_show_in_race;
        let debug_overlay_visible = cfg.debug_overlay_visible;
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .text_color(colors.warning)
                    .child("此窗口拥有焦点时会暂时覆盖「仅游戏时显示」与「仅比赛中显示」，强制显示 HUD，便于预览。失焦、离开此页或关闭设置后恢复。"),
            )
            .child(self.setting_row_with_reset(
                colors,
                "仅游戏时显示",
                "仅在 Assetto Corsa Rally 窗口位于前台时显示 HUD。",
                "ac-rally-only-show-in-game-reset",
                self.switch_control(
                    "ac-rally-only-show-in-game",
                    only_show_in_game,
                    colors,
                    cx,
                    |this, visible, cx| this.set_ac_rally_only_show_in_game(visible, cx),
                ),
                !only_show_in_game,
                None,
                cx,
                |this, _, cx| this.set_ac_rally_only_show_in_game(true, cx),
            ))
            .child(self.setting_row_with_reset(
                colors,
                "仅比赛中显示",
                "仅在比赛中显示 HUD，当转速与最大转速均为 0 时自动隐藏（包括暂停菜单）。",
                "ac-rally-only-show-in-race-reset",
                self.switch_control(
                    "ac-rally-only-show-in-race",
                    only_show_in_race,
                    colors,
                    cx,
                    |this, visible, cx| this.set_ac_rally_only_show_in_race(visible, cx),
                ),
                !only_show_in_race,
                None,
                cx,
                |this, _, cx| this.set_ac_rally_only_show_in_race(true, cx),
            ))
            .child(self.setting_row_with_reset(
                colors,
                "共享内存调试覆盖层",
                "在 HUD 中叠加共享内存原始字段与实时波形图表，用于调试。",
                "ac-rally-debug-overlay-reset",
                self.switch_control(
                    "ac-rally-debug-overlay",
                    debug_overlay_visible,
                    colors,
                    cx,
                    |this, visible, cx| this.set_ac_rally_debug_overlay_visible(visible, cx),
                ),
                debug_overlay_visible,
                None,
                cx,
                |this, _, cx| this.set_ac_rally_debug_overlay_visible(false, cx),
            ))
    }

    pub(in crate::app::settings_window) fn ac_rally_section_content(
        &self,
        colors: &Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let section = self.ac_rally_section;
        div()
            .size_full()
            .when(section == AcRallySection::Overview, |el| {
                el.child(self.ac_rally_overview(colors, cx))
            })
            .when(section == AcRallySection::About, |el| {
                el.child(self.about(colors, cx))
            })
            .when(
                !matches!(section, AcRallySection::Overview | AcRallySection::About),
                |el| {
                    el.child(
                        div()
                            .flex()
                            .flex_col()
                            .size_full()
                            .overflow_y_scrollbar()
                            .p_6()
                            .gap_6()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .my_2()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_2xl()
                                            .child(
                                                Icon::new(section.icon())
                                                    .with_size(px(24.))
                                                    .text_color(colors.selected),
                                            )
                                            .child(section.label()),
                                    )
                                    .child(
                                        div()
                                            .max_w(px(620.))
                                            .text_sm()
                                            .text_color(colors.disabled)
                                            .child(section.description()),
                                    ),
                            )
                            .child(div().flex().flex_col().gap_3().map(|el| match section {
                                AcRallySection::Hud => {
                                    el.child(self.ac_rally_hud_settings(colors, cx))
                                }
                                AcRallySection::ShiftLights => {
                                    el.child(shift_lights::render_settings(self, colors, cx))
                                }
                                AcRallySection::CarBlinkRpm => {
                                    el.child(car_blink::render_settings(self, colors, cx))
                                }
                                AcRallySection::GearDisplay => {
                                    el.child(gear_display::render_settings(self, colors, cx))
                                }
                                AcRallySection::SharedMemory => el
                                    .child(Self::placeholder_row(
                                        colors,
                                        "共享内存页面",
                                        "Local\\acpmf_static / acpmf_physics / acpmf_graphics。",
                                    ))
                                    .child(Self::placeholder_row(
                                        colors,
                                        "实时数据诊断",
                                        "接入共享内存后在此展示实时 rpm / current_max_rpm / gear / car_model。",
                                    )),
                                AcRallySection::Overview | AcRallySection::About => el,
                            }))
                            .when(section == AcRallySection::SharedMemory, |el| {
                                el.child(
                                    div()
                                        .mt_auto()
                                        .pt_2()
                                        .text_xs()
                                        .text_color(colors.disabled)
                                        .child("AC Rally 共享内存详情页当前为占位实现，不与 Horizon 配置共享状态。"),
                                )
                            }),
                    )
                },
            )
    }
}
