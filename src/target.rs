use std::ffi::OsStr;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum GameTarget {
    #[default]
    Horizon,
    AcRally,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TargetSource {
    Manual,
    LaunchArg,
}

impl GameTarget {
    pub(crate) const ALL: [Self; 2] = [Self::Horizon, Self::AcRally];

    pub(crate) fn cli_name(self) -> &'static str {
        match self {
            Self::Horizon => "horizon",
            Self::AcRally => "ac-rally",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Horizon => "Forza Horizon",
            Self::AcRally => "Assetto Corsa Rally",
        }
    }

    pub(crate) fn short_label(self) -> &'static str {
        match self {
            Self::Horizon => "Horizon",
            Self::AcRally => "AC Rally",
        }
    }

    pub(crate) fn transport_label(self) -> &'static str {
        match self {
            Self::Horizon => "UDP 遥测",
            Self::AcRally => "共享内存",
        }
    }

    pub(crate) fn game_exes(self) -> &'static [&'static str] {
        match self {
            Self::Horizon => &["forzahorizon6.exe"],
            Self::AcRally => &["acr.exe", "AssettoCorsaRally.exe"],
        }
    }

    pub(crate) fn from_cli_arg(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "horizon" | "forza" | "fh" | "fh6" => Some(Self::Horizon),
            "ac-rally" | "ac_rally" | "acrally" | "acr" => Some(Self::AcRally),
            _ => None,
        }
    }

    pub(crate) fn infer_from_exe(exe: &OsStr) -> Option<Self> {
        let name = exe
            .to_string_lossy()
            .rsplit(['\\', '/'])
            .next()?
            .to_ascii_lowercase();
        if Self::Horizon
            .game_exes()
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(&name))
            || name.contains("forzahorizon")
        {
            return Some(Self::Horizon);
        }
        if Self::AcRally
            .game_exes()
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(&name))
            || name.contains("assettocorsarally")
        {
            return Some(Self::AcRally);
        }
        None
    }

    pub(crate) fn steam_launch_command(self) -> String {
        let path = std::env::current_exe()
            .ok()
            .map(|path| {
                let text = path.to_string_lossy();
                text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
            })
            .unwrap_or_default();
        format!("\"{path}\" --target {} --launch %command%", self.cli_name())
    }

    fn to_u8(self) -> u8 {
        match self {
            Self::Horizon => 0,
            Self::AcRally => 1,
        }
    }

    fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::AcRally,
            _ => Self::Horizon,
        }
    }
}

const SOURCE_MANUAL: u8 = 0;
const SOURCE_LAUNCH: u8 = 1;
const LAUNCH_NONE: u8 = u8::MAX;

static ACTIVE_TARGET: AtomicU8 = AtomicU8::new(0);
static TARGET_SOURCE: AtomicU8 = AtomicU8::new(SOURCE_MANUAL);
static LAUNCH_TARGET: AtomicU8 = AtomicU8::new(LAUNCH_NONE);
static GENERATION: AtomicU64 = AtomicU64::new(0);

pub(crate) fn active() -> GameTarget {
    GameTarget::from_u8(ACTIVE_TARGET.load(Ordering::Relaxed))
}

pub(crate) fn source() -> TargetSource {
    match TARGET_SOURCE.load(Ordering::Relaxed) {
        SOURCE_LAUNCH => TargetSource::LaunchArg,
        _ => TargetSource::Manual,
    }
}

pub(crate) fn launch_target() -> Option<GameTarget> {
    match LAUNCH_TARGET.load(Ordering::Relaxed) {
        LAUNCH_NONE => None,
        value => Some(GameTarget::from_u8(value)),
    }
}

pub(crate) fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

pub(crate) fn init_from_config(target: GameTarget) {
    if TARGET_SOURCE.load(Ordering::Relaxed) == SOURCE_LAUNCH {
        return;
    }
    ACTIVE_TARGET.store(target.to_u8(), Ordering::Relaxed);
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn apply_launch_target(target: GameTarget) {
    LAUNCH_TARGET.store(target.to_u8(), Ordering::Relaxed);
    ACTIVE_TARGET.store(target.to_u8(), Ordering::Relaxed);
    TARGET_SOURCE.store(SOURCE_LAUNCH, Ordering::Relaxed);
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn set_manual(target: GameTarget) {
    let prev_target = ACTIVE_TARGET.swap(target.to_u8(), Ordering::Relaxed);
    let prev_source = TARGET_SOURCE.swap(SOURCE_MANUAL, Ordering::Relaxed);
    if prev_target != target.to_u8() || prev_source != SOURCE_MANUAL {
        GENERATION.fetch_add(1, Ordering::Relaxed);
    }
}
