use gpui_kit::assets::IconName;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::app::settings_window) enum HorizonSection {
    Overview,
    Hud,
    ShiftLights,
    GearDisplay,
    Telemetry,
    Calibration,
    About,
}

impl HorizonSection {
    pub(in crate::app::settings_window) const ALL: [Self; 7] = [
        Self::Overview,
        Self::Hud,
        Self::ShiftLights,
        Self::GearDisplay,
        Self::Telemetry,
        Self::Calibration,
        Self::About,
    ];

    pub(in crate::app::settings_window) fn label(self) -> &'static str {
        match self {
            Self::Overview => "概览",
            Self::Hud => "HUD 显示",
            Self::ShiftLights => "转速指示",
            Self::GearDisplay => "挡位显示",
            Self::Telemetry => "遥测数据",
            Self::Calibration => "校准",
            Self::About => "关于",
        }
    }

    pub(in crate::app::settings_window) fn description(self) -> &'static str {
        match self {
            Self::Overview => "常用选项与运行状态。",
            Self::Hud => "显示条件与图表。",
            Self::ShiftLights => "位置、尺寸与显示效果。",
            Self::GearDisplay => "位置、大小与透明度。",
            Self::Telemetry => "监听地址与数据包转发。",
            Self::Calibration => "校准时长、条件与提示。",
            Self::About => "应用信息与支持资源。",
        }
    }

    pub(in crate::app::settings_window) fn icon(self) -> IconName {
        match self {
            Self::Overview => IconName::LayoutDashboard,
            Self::Hud => IconName::Monitor,
            Self::ShiftLights => IconName::SlidersHorizontal,
            Self::GearDisplay => IconName::Cog,
            Self::Telemetry => IconName::Gauge,
            Self::Calibration => IconName::Timer,
            Self::About => IconName::Info,
        }
    }

    pub(in crate::app::settings_window) fn index(self) -> u64 {
        match self {
            Self::Overview => 0,
            Self::Hud => 1,
            Self::ShiftLights => 2,
            Self::GearDisplay => 3,
            Self::Telemetry => 4,
            Self::Calibration => 5,
            Self::About => 6,
        }
    }

    pub(in crate::app::settings_window) fn forces_hud_visible(self) -> bool {
        matches!(self, Self::Hud | Self::ShiftLights | Self::GearDisplay)
    }
}
