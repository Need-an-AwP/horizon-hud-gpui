mod hud;
pub(crate) mod raw;
pub(crate) mod shared_memory;

use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::IntoElement;
use serde::{Deserialize, Serialize};

use crate::components::gear_display::numeric::NumericConfig;
use crate::session;

pub(crate) use shared_memory::{
    ConnectionStatus, collector_state, snapshot_generation, start_collector, stop_collector,
};

pub(crate) const DEFAULT_RALLY_1_Y_RATIO: f32 = 0.0;
pub(crate) const DEFAULT_RALLY_1_THICKNESS_PX: usize = 90;
pub(crate) const DEFAULT_RALLY_1_WIDTH_PERCENT: usize = 100;
pub(crate) const DEFAULT_RALLY_1_LIT_OPACITY: f32 = 0.7;
pub(crate) const DEFAULT_RALLY_1_DIM_OPACITY: f32 = 0.5;
pub(crate) const DEFAULT_RALLY_1_BLINK_PERCENT: f32 = 90.0;
pub(crate) const DEFAULT_RALLY_1_BLINK_MS: usize = 80;

pub(crate) fn default_car_blink_rpm(max_rpm: u32) -> u32 {
    ((max_rpm as f32) * (DEFAULT_RALLY_1_BLINK_PERCENT / 100.0))
        .round()
        .clamp(0.0, max_rpm as f32) as u32
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AcRallyCarProfile {
    pub(crate) car_model: String,
    pub(crate) max_rpm: u32,
    pub(crate) blink_rpm: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct AcRallyShiftLightsConfig {
    pub(crate) y_ratio: f32,
    pub(crate) thickness_px: usize,
    pub(crate) width_percent: usize,
    pub(crate) lit_opacity: f32,
    pub(crate) dim_opacity: f32,
    pub(crate) blink_ms: usize,
}

impl Default for AcRallyShiftLightsConfig {
    fn default() -> Self {
        Self {
            y_ratio: DEFAULT_RALLY_1_Y_RATIO,
            thickness_px: DEFAULT_RALLY_1_THICKNESS_PX,
            width_percent: DEFAULT_RALLY_1_WIDTH_PERCENT,
            lit_opacity: DEFAULT_RALLY_1_LIT_OPACITY,
            dim_opacity: DEFAULT_RALLY_1_DIM_OPACITY,
            blink_ms: DEFAULT_RALLY_1_BLINK_MS,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct AcRallyConfig {
    pub(crate) only_show_in_game: bool,
    pub(crate) only_show_in_race: bool,
    pub(crate) debug_overlay_visible: bool,
    pub(crate) shift_lights: AcRallyShiftLightsConfig,
    pub(crate) gear_display: NumericConfig,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) cars: Vec<AcRallyCarProfile>,
}

impl Default for AcRallyConfig {
    fn default() -> Self {
        Self {
            only_show_in_game: true,
            only_show_in_race: true,
            debug_overlay_visible: false,
            shift_lights: AcRallyShiftLightsConfig::default(),
            gear_display: NumericConfig::default(),
            cars: Vec::new(),
        }
    }
}

pub(crate) fn current_car_model() -> Option<String> {
    collector_state()
        .snapshot
        .map(|snap| snap.static_page.car_model)
        .filter(|model| !model.is_empty())
}

pub(crate) fn is_in_race() -> bool {
    collector_state().snapshot.as_ref().is_some_and(|snap| {
        snap.physics.rpms != 0 || snap.physics.current_max_rpm != 0
    })
}

pub(crate) fn render_hud() -> impl IntoElement {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or(0);
    let state = collector_state();
    let cfg = session::ac_rally();
    hud::render_hud(&state, &cfg, now_ms)
}
