use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, RwLock};

use serde::{Deserialize, Serialize};

use crate::components::gear_display::GearDisplaySettings;
use crate::components::shift_lights::ShiftLightsSettings;
use crate::core::calibration::CarMemory;
use crate::core::general_config::GeneralConfig;
use crate::core::telemetry::{self, CarId};
use crate::games::ac_rally::{AcRallyCarProfile, AcRallyConfig, default_car_blink_rpm};
use crate::target::{self, GameTarget};

const CONFIG_FILE_NAME: &str = "horizon-hud.toml";
const APP_DIR_NAME: &str = "horizon-hud-gpui";

static APPLYING: AtomicBool = AtomicBool::new(false);
static GENERATION: AtomicU64 = AtomicU64::new(0);
static FORCE_HUD_VISIBLE: AtomicBool = AtomicBool::new(false);
static CONFIG: LazyLock<RwLock<AppConfig>> = LazyLock::new(|| RwLock::new(AppConfig::default()));
static ACTIVE_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct AppConfig {
    pub(crate) target: GameTarget,
    pub(crate) horizon: HorizonConfig,
    pub(crate) ac_rally: AcRallyConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            target: GameTarget::default(),
            horizon: HorizonConfig::default(),
            ac_rally: AcRallyConfig::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct HorizonConfig {
    pub(crate) general: GeneralConfig,
    pub(crate) shift_lights: ShiftLightsSettings,
    pub(crate) gear_display: GearDisplaySettings,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) calibrated_cars: Vec<CalibratedCar>,
}

impl Default for HorizonConfig {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            shift_lights: ShiftLightsSettings::default(),
            gear_display: GearDisplaySettings::default(),
            calibrated_cars: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct CalibratedCar {
    pub ordinal: i32,
    pub class: i32,
    pub pi: i32,
    pub fuel_cut_rpm: f32,
}

impl CalibratedCar {
    fn from_car(id: CarId, fuel_cut_rpm: f32) -> Self {
        Self {
            ordinal: id.ordinal,
            class: id.class,
            pi: id.pi,
            fuel_cut_rpm,
        }
    }

    fn matches(&self, id: CarId) -> bool {
        self.ordinal == id.ordinal && self.class == id.class && self.pi == id.pi
    }
}

pub(crate) struct SessionMemory;

impl CarMemory for SessionMemory {
    fn remember(&self) -> bool {
        general().remember_calibrated_cars
    }

    fn fuel_cut_rpm(&self, id: CarId) -> Option<f32> {
        fuel_cut_rpm_for(id)
    }

    fn save(&self, id: CarId, rpm: f32) {
        upsert_calibrated_car(id, rpm);
    }
}

pub(crate) fn load_and_apply() {
    let cfg = load();
    APPLYING.store(true, Ordering::Relaxed);
    target::init_from_config(cfg.target);
    telemetry::configure_listen_addr(
        &cfg.horizon.general.listen_host,
        cfg.horizon.general.listen_port,
    );
    telemetry::configure_forward(
        cfg.horizon.general.forward_enabled,
        &cfg.horizon.general.forward_host,
        cfg.horizon.general.forward_port,
    );
    *write_config() = cfg;
    APPLYING.store(false, Ordering::Relaxed);
}

pub(crate) fn persist() {
    if APPLYING.load(Ordering::Relaxed) {
        return;
    }
    let cfg = read_config();
    save(&cfg);
}

pub(crate) fn set_target(next: GameTarget) {
    target::set_manual(next);
    let changed = {
        let mut cfg = write_config();
        if cfg.target == next {
            false
        } else {
            cfg.target = next;
            true
        }
    };
    if changed {
        commit_change();
    } else {
        GENERATION.fetch_add(1, Ordering::Relaxed);
    }
}

pub(crate) fn reset_horizon_to_defaults() {
    let mut cfg = read_config();
    let cars = cfg.horizon.calibrated_cars;
    cfg.horizon = HorizonConfig {
        calibrated_cars: cars,
        ..HorizonConfig::default()
    };
    APPLYING.store(true, Ordering::Relaxed);
    telemetry::configure_listen_addr(
        &cfg.horizon.general.listen_host,
        cfg.horizon.general.listen_port,
    );
    telemetry::configure_forward(
        cfg.horizon.general.forward_enabled,
        &cfg.horizon.general.forward_host,
        cfg.horizon.general.forward_port,
    );
    *write_config() = cfg.clone();
    APPLYING.store(false, Ordering::Relaxed);
    save(&cfg);
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn reset_ac_rally_to_defaults() {
    let mut cfg = read_config();
    let cars = cfg.ac_rally.cars;
    cfg.ac_rally = AcRallyConfig {
        cars,
        ..AcRallyConfig::default()
    };
    *write_config() = cfg.clone();
    save(&cfg);
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn general() -> GeneralConfig {
    read_config().horizon.general
}

pub(crate) fn update_general(f: impl FnOnce(&mut GeneralConfig)) {
    let applied = {
        let mut cfg = write_config();
        let before = cfg.horizon.general.clone();
        f(&mut cfg.horizon.general);
        if cfg.horizon.general == before {
            return;
        }
        let listen_changed = cfg.horizon.general.listen_host != before.listen_host
            || cfg.horizon.general.listen_port != before.listen_port;
        let forward_changed = cfg.horizon.general.forward_enabled != before.forward_enabled
            || cfg.horizon.general.forward_host != before.forward_host
            || cfg.horizon.general.forward_port != before.forward_port;
        let general = cfg.horizon.general.clone();
        (listen_changed, forward_changed, general)
    };
    let (listen_changed, forward_changed, general) = applied;
    if listen_changed {
        telemetry::configure_listen_addr(&general.listen_host, general.listen_port);
    }
    if forward_changed {
        telemetry::configure_forward(
            general.forward_enabled,
            &general.forward_host,
            general.forward_port,
        );
    }
    commit_change();
}

pub(crate) fn shift_lights() -> ShiftLightsSettings {
    read_config().horizon.shift_lights
}

pub(crate) fn update_shift_lights(f: impl FnOnce(&mut ShiftLightsSettings)) {
    let changed = {
        let mut cfg = write_config();
        let before = cfg.horizon.shift_lights.clone();
        f(&mut cfg.horizon.shift_lights);
        cfg.horizon.shift_lights != before
    };
    if changed {
        commit_change();
    }
}

pub(crate) fn gear_display() -> GearDisplaySettings {
    read_config().horizon.gear_display
}

pub(crate) fn update_gear_display(f: impl FnOnce(&mut GearDisplaySettings)) {
    let changed = {
        let mut cfg = write_config();
        let before = cfg.horizon.gear_display.clone();
        f(&mut cfg.horizon.gear_display);
        cfg.horizon.gear_display != before
    };
    if changed {
        commit_change();
    }
}

pub(crate) fn ac_rally() -> AcRallyConfig {
    read_config().ac_rally
}

pub(crate) fn update_ac_rally(f: impl FnOnce(&mut AcRallyConfig)) {
    let changed = {
        let mut cfg = write_config();
        let before = cfg.ac_rally.clone();
        f(&mut cfg.ac_rally);
        cfg.ac_rally != before
    };
    if changed {
        commit_change();
    }
}

pub(crate) fn ensure_ac_rally_car(car_model: &str, max_rpm: u32) {
    if car_model.is_empty() || max_rpm == 0 {
        return;
    }
    let changed = {
        let mut cfg = write_config();
        if let Some(existing) = cfg
            .ac_rally
            .cars
            .iter_mut()
            .find(|car| car.car_model == car_model)
        {
            if existing.max_rpm == 0 {
                existing.max_rpm = max_rpm;
                existing.blink_rpm = default_car_blink_rpm(max_rpm);
                true
            } else if existing.max_rpm != max_rpm {
                existing.max_rpm = max_rpm;
                existing.blink_rpm = existing.blink_rpm.min(max_rpm);
                true
            } else {
                false
            }
        } else {
            cfg.ac_rally.cars.push(AcRallyCarProfile {
                car_model: car_model.to_string(),
                max_rpm,
                blink_rpm: default_car_blink_rpm(max_rpm),
            });
            true
        }
    };
    if changed {
        commit_change();
    }
}

pub(crate) fn set_ac_rally_car_blink_rpm(car_model: &str, blink_rpm: u32) {
    let changed = {
        let mut cfg = write_config();
        if let Some(existing) = cfg
            .ac_rally
            .cars
            .iter_mut()
            .find(|car| car.car_model == car_model)
        {
            let clamped = blink_rpm.min(existing.max_rpm);
            if existing.blink_rpm != clamped {
                existing.blink_rpm = clamped;
                true
            } else {
                false
            }
        } else {
            false
        }
    };
    if changed {
        commit_change();
    }
}

pub(crate) fn active_only_show_in_game() -> bool {
    match target::active() {
        GameTarget::Horizon => general().only_show_in_game,
        GameTarget::AcRally => ac_rally().only_show_in_game,
    }
}

pub(crate) fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

pub(crate) fn force_hud_visible() -> bool {
    FORCE_HUD_VISIBLE.load(Ordering::Relaxed)
}

pub(crate) fn set_force_hud_visible(force: bool) {
    FORCE_HUD_VISIBLE.store(force, Ordering::Relaxed);
}

pub(crate) fn fuel_cut_rpm_for(id: CarId) -> Option<f32> {
    let cfg = read_config();
    if !cfg.horizon.general.remember_calibrated_cars {
        return None;
    }
    cfg.horizon
        .calibrated_cars
        .iter()
        .find(|car| car.matches(id))
        .map(|car| car.fuel_cut_rpm)
}

pub(crate) fn upsert_calibrated_car(id: CarId, fuel_cut_rpm: f32) {
    let changed = {
        let mut cfg = write_config();
        if !cfg.horizon.general.remember_calibrated_cars {
            return;
        }
        if let Some(existing) = cfg
            .horizon
            .calibrated_cars
            .iter_mut()
            .find(|car| car.matches(id))
        {
            if existing.fuel_cut_rpm == fuel_cut_rpm {
                false
            } else {
                existing.fuel_cut_rpm = fuel_cut_rpm;
                true
            }
        } else {
            cfg.horizon
                .calibrated_cars
                .push(CalibratedCar::from_car(id, fuel_cut_rpm));
            true
        }
    };
    if changed {
        persist();
    }
}

pub(crate) fn remove_calibrated_car(id: CarId) {
    let removed = {
        let mut cfg = write_config();
        if !cfg.horizon.general.remember_calibrated_cars {
            return;
        }
        let before = cfg.horizon.calibrated_cars.len();
        cfg.horizon.calibrated_cars.retain(|car| !car.matches(id));
        cfg.horizon.calibrated_cars.len() != before
    };
    if removed {
        persist();
    }
}

pub(crate) fn current_car_has_saved_calibration() -> bool {
    crate::core::calibration::current_car_id()
        .and_then(fuel_cut_rpm_for)
        .is_some()
}

pub(crate) fn reset_current_car_calibration() {
    if let Some(id) = crate::core::calibration::current_car_id() {
        remove_calibrated_car(id);
    }
    crate::core::calibration::request_reset();
}

fn commit_change() {
    if !APPLYING.load(Ordering::Relaxed) {
        let cfg = read_config();
        save(&cfg);
    }
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

fn read_config() -> AppConfig {
    CONFIG
        .read()
        .unwrap_or_else(|err| err.into_inner())
        .clone()
}

fn write_config() -> std::sync::RwLockWriteGuard<'static, AppConfig> {
    CONFIG.write().unwrap_or_else(|err| err.into_inner())
}

fn load() -> AppConfig {
    for path in candidate_paths() {
        if !path.is_file() {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            set_active_path(Some(path));
            return AppConfig::default();
        };
        set_active_path(Some(path));
        return toml::from_str::<AppConfig>(&text).unwrap_or_default();
    }

    let cfg = AppConfig::default();
    save(&cfg);
    cfg
}

fn save(cfg: &AppConfig) {
    if let Some(path) = active_path()
        && store_to(&path, cfg)
    {
        return;
    }

    for path in candidate_paths() {
        if store_to(&path, cfg) {
            set_active_path(Some(path));
            return;
        }
    }
}

fn store_to(path: &Path, cfg: &AppConfig) -> bool {
    if let Some(parent) = path.parent()
        && std::fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    confy::store_path(path, cfg).is_ok()
}

fn candidate_paths() -> Vec<PathBuf> {
    [exe_dir_config_path(), appdata_config_path()]
        .into_iter()
        .flatten()
        .collect()
}

fn exe_dir_config_path() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(CONFIG_FILE_NAME)))
}

fn appdata_config_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA").map(|appdata| {
            PathBuf::from(appdata)
                .join(APP_DIR_NAME)
                .join(CONFIG_FILE_NAME)
        })
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .map(|dir| dir.join(APP_DIR_NAME).join(CONFIG_FILE_NAME))
    }
}

pub(crate) fn active_path() -> Option<PathBuf> {
    ACTIVE_PATH
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .clone()
}

pub(crate) fn open_active() {
    let Some(path) = active_path() else {
        return;
    };

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }

    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(&path).spawn();
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(&path).spawn();
    }
}

fn set_active_path(path: Option<PathBuf>) {
    *ACTIVE_PATH.lock().unwrap_or_else(|err| err.into_inner()) = path;
}
