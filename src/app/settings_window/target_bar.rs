use gpui_kit::{ClipboardItem, Context, IntoElement, div, prelude::*, px};
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Disableable, Icon, Sizable, Size, StyledExt,
    button::{Button, ButtonVariants},
    input::Input,
    tooltip::Tooltip,
};

use crate::session;
use crate::target::{self, GameTarget, TargetSource};

use super::{Settings, colors::Colors};

impl Settings {
    pub(super) fn sidebar_target_switcher(
        &self,
        colors: &Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = target::active();
        let source = target::source();
        let launch_target = target::launch_target();
        let (source_label, source_color) = match source {
            TargetSource::LaunchArg => ("启动项跟随", colors.success),
            TargetSource::Manual => match launch_target {
                Some(lt) if lt != active => ("手动覆盖", colors.warning),
                _ => ("手动", colors.disabled),
            },
        };

        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .rounded_lg()
            .bg(colors.background)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_1()
                    .child(div().text_xs().text_color(colors.disabled).child("目标游戏"))
                    .child(div().text_xs().text_color(source_color).child(source_label)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(GameTarget::ALL.into_iter().map(|item| {
                        let selected = item == active;
                        let button_id = match item {
                            GameTarget::Horizon => "sidebar-target-horizon",
                            GameTarget::AcRally => "sidebar-target-ac-rally",
                        };
                        let tooltip = item.label();
                        div()
                            .id(button_id)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px_2()
                            .py_1p5()
                            .rounded_md()
                            .cursor_pointer()
                            .when(selected, |el| {
                                el.bg(colors.selected)
                                    .text_color(colors.selected_text)
                                    .hover(|style| style.opacity(0.9))
                            })
                            .when(!selected, |el| {
                                el.text_color(colors.text)
                                    .hover(|style| style.bg(colors.container))
                                    .active(|style| style.opacity(0.8))
                            })
                            .tooltip(move |window, cx| Tooltip::new(tooltip).build(window, cx))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if target::active() != item {
                                    this.select_target(item, window, cx);
                                }
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .size(px(6.))
                                            .rounded_full()
                                            .bg(if selected {
                                                colors.selected_text
                                            } else {
                                                colors.border
                                            }),
                                    )
                                    .child(div().text_xs().font_medium().child(item.short_label())),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(if selected {
                                        colors.selected_text
                                    } else {
                                        colors.disabled
                                    })
                                    .child(item.transport_label()),
                            )
                    })),
            )
    }

    pub(super) fn overview_header(&self, colors: &Colors) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(div().text_2xl().font_semibold().child("Horizon HUD"))
            .child(div().text_sm().text_color(colors.disabled).child("💨"))
    }

    pub(super) fn overview_config_card(
        &self,
        colors: &Colors,
        config_available: bool,
        reset_label: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let confirming = self.reset_config_confirming;
        let subtitle = if confirming {
            ("确认恢复当前目标默认值？", colors.warning)
        } else if self.config_open_hovered {
            ("打开配置文件", colors.selected)
        } else {
            (
                reset_label,
                if self.config_reset_hovered {
                    colors.warning
                } else {
                    colors.disabled
                },
            )
        };

        div()
            .col_span(2)
            .flex()
            .items_center()
            .gap_4()
            .p_5()
            .rounded_lg()
            .bg(colors.container)
            .border_1()
            .border_color(colors.border)
            .when(confirming, |el| {
                el.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            Button::new("overview-reset-cancel")
                                .outline()
                                .with_size(Size::Small)
                                .w(px(28.))
                                .h(px(28.))
                                .cursor_pointer()
                                .child(div().text_sm().child("✕"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.cancel_reset_config(cx);
                                })),
                        )
                        .child(
                            Button::new("overview-reset-confirm")
                                .danger()
                                .with_size(Size::Small)
                                .w(px(28.))
                                .h(px(28.))
                                .cursor_pointer()
                                .child(div().text_sm().child("√"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.confirm_reset_config(window, cx);
                                })),
                        ),
                )
            })
            .when(!confirming, |el| {
                el.child(
                    div()
                        .id("overview-reset")
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(28.))
                        .rounded_md()
                        .bg(colors.background)
                        .cursor_pointer()
                        .hover(|style| style.bg(colors.warning))
                        .on_hover(cx.listener(|this, hovered, _, cx| {
                            if this.config_reset_hovered != *hovered {
                                this.config_reset_hovered = *hovered;
                                cx.notify();
                            }
                        }))
                        .child(
                            Icon::new(IconName::Undo2)
                                .with_size(px(15.))
                                .text_color(colors.selected),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.arm_reset_config(cx);
                        })),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_sm().font_medium().child("配置文件"))
                    .child(div().text_xs().text_color(subtitle.1).child(subtitle.0)),
            )
            .child(
                div()
                    .id("overview-config-open")
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(28.))
                    .rounded_md()
                    .bg(colors.background)
                    .when(config_available, |el| {
                        el.cursor_pointer()
                            .hover(|style| style.bg(colors.container))
                            .on_hover(cx.listener(|this, hovered, _, cx| {
                                if this.config_open_hovered != *hovered {
                                    this.config_open_hovered = *hovered;
                                    cx.notify();
                                }
                            }))
                            .tooltip(|window, cx| {
                                Tooltip::new("点击打开配置文件").build(window, cx)
                            })
                            .on_click(cx.listener(|_, _, _, _| {
                                session::open_active();
                            }))
                    })
                    .child(
                        Icon::new(IconName::SquareArrowOutUpRight)
                            .with_size(px(15.))
                            .text_color(if config_available {
                                colors.selected
                            } else {
                                colors.disabled
                            }),
                    ),
            )
    }

    pub(super) fn overview_launch_card(
        &self,
        colors: &Colors,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = target::active();
        let launch_disabled = active == GameTarget::AcRally;
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_5()
            .rounded_lg()
            .bg(colors.container)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .text_sm()
                    .font_medium()
                    .child(format!("随游戏启动（{}）", active.short_label())),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(colors.disabled)
                    .child("粘贴到 Steam 对应游戏属性的启动选项，启动时会自动跟随该目标游戏。"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Input::new(&self.launch_command_input)
                            .flex_1()
                            .min_w(px(0.))
                            .readonly(true)
                            .with_size(Size::Medium),
                    )
                    .child(
                        Button::new("overview-copy-launch")
                            .outline()
                            .with_size(Size::Medium)
                            .disabled(launch_disabled)
                            .when(!launch_disabled, |el| el.cursor_pointer())
                            .tooltip(if launch_disabled {
                                "AC Rally 暂不支持随游戏启动"
                            } else {
                                "复制启动命令"
                            })
                            .icon(Icon::new(IconName::Copy))
                            .on_click(cx.listener(|this, _, _, cx| {
                                let command =
                                    this.launch_command_input.read(cx).value().to_string();
                                cx.write_to_clipboard(ClipboardItem::new_string(command));
                            })),
                    ),
            )
    }
}
