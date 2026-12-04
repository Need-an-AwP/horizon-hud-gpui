use gpui_kit::{Context, IntoElement, div, prelude::*};

use crate::session;

use super::super::{Settings, colors::Colors};

impl Settings {
    pub(super) fn horizon_hud_display_settings(
        &self,
        colors: &Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let general = session::general();
        let only_show_in_game = general.only_show_in_game;
        let charts_visible = general.charts_visible;

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .text_color(colors.warning)
                    .child("此窗口拥有焦点时会暂时覆盖「仅游戏时显示」，强制显示 HUD，便于预览。失焦、离开此页或关闭设置后恢复。"),
            )
            .child(self.setting_row_with_reset(
                colors,
                "仅游戏时显示",
                "仅在游戏窗口位于前台时显示。",
                "hud-only-show-in-game-reset",
                self.switch_control(
                    "hud-only-show-in-game",
                    only_show_in_game,
                    colors,
                    cx,
                    |this, visible, cx| this.set_only_show_in_game(visible, cx),
                ),
                !only_show_in_game,
                None,
                cx,
                |this, window, cx| this.reset_only_show_in_game(window, cx),
            ))
            .child(self.setting_row_with_reset(
                colors,
                "图表显示",
                "显示扭矩、功率和转速曲线。",
                "hud-charts-visible-reset",
                self.switch_control(
                    "hud-charts-visible",
                    charts_visible,
                    colors,
                    cx,
                    |this, visible, cx| this.set_charts_visible(visible, cx),
                ),
                charts_visible,
                None,
                cx,
                |this, window, cx| this.reset_charts_visible(window, cx),
            ))
    }
}
