use gpui_kit::{Context, IntoElement, Render, Window, colors::DefaultAppearance, div, prelude::*, px};
use gpui_kit::component::{Sizable, Size, button::Button};

use crate::target::{self, GameTarget};

use super::ac_rally::AcRallySection;
use super::horizon::HorizonSection;
use super::Settings;

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.colors(window);
        let theme_icon = self.theme_toggle_icon(window).text_color(colors.text);
        let theme_tooltip = match self.effective_appearance(window) {
            DefaultAppearance::Light => "切换到深色模式",
            DefaultAppearance::Dark => "切换到浅色模式",
        };
        let active_target = target::active();

        let mut nav = div().flex().flex_col().gap_1();
        match active_target {
            GameTarget::Horizon => {
                for section in HorizonSection::ALL {
                    nav = nav.child(self.nav_item(
                        section.index(),
                        section.label(),
                        section.icon(),
                        self.horizon_section == section,
                        &colors,
                        cx,
                        move |this, window, cx| {
                            this.select_horizon_section(section, window, cx);
                        },
                    ));
                }
            }
            GameTarget::AcRally => {
                for section in AcRallySection::ALL {
                    nav = nav.child(self.nav_item(
                        section.index(),
                        section.label(),
                        section.icon(),
                        self.ac_rally_section == section,
                        &colors,
                        cx,
                        move |this, window, cx| {
                            this.select_ac_rally_section(section, window, cx);
                        },
                    ));
                }
            }
        }

        div()
            .id("settings-root")
            .track_focus(&self.root_focus)
            .flex()
            .flex_row()
            .justify_between()
            .size_full()
            .bg(colors.background)
            .text_color(colors.text)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .w(px(196.))
                    .flex_none()
                    .p_3()
                    .gap_4()
                    .bg(colors.container)
                    .border_r_1()
                    .border_color(colors.border)
                    .child(nav)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(self.sidebar_target_switcher(&colors, cx))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_4()
                                    .pt_3()
                                    .border_t_1()
                                    .border_color(colors.border)
                                    .child(self.exit_button())
                                    .child(
                                        div()
                                            .flex()
                                            .justify_between()
                                            .items_center()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(colors.disabled)
                                                    .child("Horizon HUD")
                                                    .child("Made by Need_an_AwP"),
                                            )
                                            .child(
                                                Button::new("settings-theme-toggle")
                                                    .outline()
                                                    .with_size(Size::Small)
                                                    .cursor_pointer()
                                                    .tooltip(theme_tooltip)
                                                    .icon(theme_icon)
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.toggle_appearance(window, cx);
                                                    })),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .map(|el| match active_target {
                        GameTarget::Horizon => el.child(self.horizon_section_content(&colors, cx)),
                        GameTarget::AcRally => el.child(self.ac_rally_section_content(&colors, cx)),
                    }),
            )
    }
}
