use gpui_kit::assets::IconName;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::app::settings_window) enum AcRallySection {
    Overview,
    Hud,
    ShiftLights,
    CarBlinkRpm,
    GearDisplay,
    SharedMemory,
    About,
}

impl AcRallySection {
    pub(in crate::app::settings_window) const ALL: [Self; 7] = [
        Self::Overview,
        Self::Hud,
        Self::ShiftLights,
        Self::CarBlinkRpm,
        Self::GearDisplay,
        Self::SharedMemory,
        Self::About,
    ];

    pub(in crate::app::settings_window) fn label(self) -> &'static str {
        match self {
            Self::Overview => "概览",
            Self::Hud => "HUD 显示",
            Self::ShiftLights => "转速指示",
            Self::CarBlinkRpm => "车辆闪烁转速",
            Self::GearDisplay => "挡位显示",
            Self::SharedMemory => "共享内存",
            Self::About => "关于",
        }
    }

    pub(in crate::app::settings_window) fn description(self) -> &'static str {
        match self {
            Self::Overview => "AC Rally 运行状态与常用选项。",
            Self::Hud => "AC Rally 显示条件与调试覆盖层。",
            Self::ShiftLights => "Rally 1 样式的位置、尺寸与闪烁效果。",
            Self::CarBlinkRpm => "按车型单独调整闪烁转速阈值，新车辆进入赛段后自动按最大转速的 90% 记录。",
            Self::GearDisplay => "独立大号数字挡位的位置、大小与透明度。",
            Self::SharedMemory => "acpmf_static / acpmf_physics / acpmf_graphics 采集状态（占位）。",
            Self::About => "应用信息与支持资源。",
        }
    }

    pub(in crate::app::settings_window) fn icon(self) -> IconName {
        match self {
            Self::Overview => IconName::LayoutDashboard,
            Self::Hud => IconName::Monitor,
            Self::ShiftLights => IconName::SlidersHorizontal,
            Self::CarBlinkRpm => IconName::Gauge,
            Self::GearDisplay => IconName::Cog,
            Self::SharedMemory => IconName::Braces,
            Self::About => IconName::Info,
        }
    }

    pub(in crate::app::settings_window) fn index(self) -> u64 {
        match self {
            Self::Overview => 100,
            Self::Hud => 101,
            Self::ShiftLights => 102,
            Self::CarBlinkRpm => 103,
            Self::GearDisplay => 104,
            Self::SharedMemory => 105,
            Self::About => 106,
        }
    }

    pub(in crate::app::settings_window) fn forces_hud_visible(self) -> bool {
        matches!(self, Self::Hud | Self::ShiftLights | Self::GearDisplay)
    }
}
