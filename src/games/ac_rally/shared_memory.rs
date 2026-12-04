use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::raw::{AcRallySnapshot, GraphicsData, PhysicsData, StaticData};
#[cfg(target_os = "windows")]
use super::raw::{RawGraphicsPage, RawPhysicsPage, RawStaticPage};

pub(crate) const RPM_HISTORY_LEN: usize = 300;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ConnectionStatus {
    Stopped,
    WaitingForGame,
    Connected,
    Error(String),
}

#[derive(Clone, Debug, Default)]
pub(crate) struct TelemetryHistory {
    pub(crate) rpm: Vec<f32>,
    pub(crate) wheel_slip: Vec<[f32; 4]>,
    pub(crate) fx_sum: Vec<f32>,
    pub(crate) lon_g: Vec<f32>,
    pub(crate) slip_ratio: Vec<[f32; 4]>,
}

#[derive(Clone, Debug)]
pub(crate) struct CollectorState {
    pub(crate) status: ConnectionStatus,
    pub(crate) snapshot: Option<AcRallySnapshot>,
    pub(crate) history: TelemetryHistory,
}

impl Default for CollectorState {
    fn default() -> Self {
        Self {
            status: ConnectionStatus::Stopped,
            snapshot: None,
            history: TelemetryHistory::default(),
        }
    }
}

static STOP: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);
static GENERATION: AtomicU64 = AtomicU64::new(0);
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
static STATE: LazyLock<Mutex<CollectorState>> = LazyLock::new(|| Mutex::new(CollectorState::default()));

pub(crate) fn start_collector() {
    let mut guard = THREAD.lock().unwrap();
    if guard.is_some() {
        return;
    }
    STOP.store(false, Ordering::SeqCst);
    RUNNING.store(true, Ordering::SeqCst);
    set_state(ConnectionStatus::WaitingForGame, None, TelemetryHistory::default());
    *guard = Some(thread::spawn(poll_loop));
}

pub(crate) fn stop_collector() {
    STOP.store(true, Ordering::SeqCst);
    let handle = THREAD.lock().unwrap().take();
    if let Some(handle) = handle {
        let _ = handle.join();
    }
    RUNNING.store(false, Ordering::SeqCst);
    set_state(ConnectionStatus::Stopped, None, TelemetryHistory::default());
}

#[allow(dead_code)]
pub(crate) fn is_collector_active() -> bool {
    RUNNING.load(Ordering::Relaxed)
}

pub(crate) fn snapshot_generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

pub(crate) fn collector_state() -> CollectorState {
    STATE.lock().unwrap().clone()
}

fn set_state(
    status: ConnectionStatus,
    snapshot: Option<AcRallySnapshot>,
    history: TelemetryHistory,
) {
    let mut state = STATE.lock().unwrap();
    state.status = status;
    state.snapshot = snapshot;
    state.history = history;
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

#[cfg(target_os = "windows")]
fn push_capped<T>(buf: &mut VecDeque<T>, value: T) {
    if buf.len() >= RPM_HISTORY_LEN {
        buf.pop_front();
    }
    buf.push_back(value);
}

#[cfg(target_os = "windows")]
fn poll_loop() {
    const POLL_INTERVAL: Duration = Duration::from_millis(16);
    const RETRY_INTERVAL: Duration = Duration::from_millis(500);
    const STALE_REOPEN_TIMEOUT: Duration = Duration::from_secs(3);

    let mut reader: Option<SharedMemoryReader> = None;
    let mut last_packet_id: Option<i32> = None;
    let mut last_packet_change = Instant::now();
    let mut car_model_was_empty = true;
    let mut pending_car_check: Option<String> = None;
    let mut rpm_history: VecDeque<f32> = VecDeque::with_capacity(RPM_HISTORY_LEN);
    let mut wheel_slip_history: VecDeque<[f32; 4]> = VecDeque::with_capacity(RPM_HISTORY_LEN);
    let mut fx_sum_history: VecDeque<f32> = VecDeque::with_capacity(RPM_HISTORY_LEN);
    let mut lon_g_history: VecDeque<f32> = VecDeque::with_capacity(RPM_HISTORY_LEN);
    let mut slip_ratio_history: VecDeque<[f32; 4]> = VecDeque::with_capacity(RPM_HISTORY_LEN);

    while !STOP.load(Ordering::SeqCst) {
        if reader.is_none() {
            match SharedMemoryReader::open() {
                Ok(opened) => {
                    reader = Some(opened);
                    last_packet_id = None;
                    last_packet_change = Instant::now();
                }
                Err(OpenError::NotAvailable) => {
                    car_model_was_empty = true;
                    pending_car_check = None;
                    rpm_history.clear();
                    wheel_slip_history.clear();
                    fx_sum_history.clear();
                    lon_g_history.clear();
                    slip_ratio_history.clear();
                    update_status_if_changed(ConnectionStatus::WaitingForGame, None);
                    sleep_interruptible(RETRY_INTERVAL);
                    continue;
                }
                Err(OpenError::WinError(err)) => {
                    car_model_was_empty = true;
                    pending_car_check = None;
                    rpm_history.clear();
                    wheel_slip_history.clear();
                    fx_sum_history.clear();
                    lon_g_history.clear();
                    slip_ratio_history.clear();
                    update_status_if_changed(ConnectionStatus::Error(err), None);
                    sleep_interruptible(RETRY_INTERVAL);
                    continue;
                }
            }
        }

        if let Some(active_reader) = reader.as_ref() {
            let snapshot = active_reader.read_snapshot();
            let car_model = snapshot.static_page.car_model.as_str();
            if car_model.is_empty() {
                car_model_was_empty = true;
                pending_car_check = None;
            } else if car_model_was_empty {
                car_model_was_empty = false;
                pending_car_check = Some(car_model.to_string());
            }
            if let Some(pending) = pending_car_check.as_deref()
                && snapshot.physics.current_max_rpm > 0
            {
                crate::session::ensure_ac_rally_car(
                    pending,
                    snapshot.physics.current_max_rpm as u32,
                );
                pending_car_check = None;
            }
            let packet_id = snapshot.physics.packet_id;
            let packet_advanced = last_packet_id != Some(packet_id);
            if packet_advanced {
                last_packet_id = Some(packet_id);
                last_packet_change = Instant::now();
                let p = &snapshot.physics;
                push_capped(&mut rpm_history, p.rpms as f32);
                push_capped(&mut wheel_slip_history, p.wheel_slip);
                push_capped(&mut fx_sum_history, p.fx.iter().sum());
                push_capped(&mut lon_g_history, p.acc_g[2]);
                push_capped(&mut slip_ratio_history, p.slip_ratio);
            } else if last_packet_change.elapsed() >= STALE_REOPEN_TIMEOUT {
                // Re-probe file mappings when physics frames stop advancing (e.g. game restarted/exited).
                reader = None;
                last_packet_id = None;
                continue;
            }
            set_state(
                ConnectionStatus::Connected,
                Some(snapshot),
                TelemetryHistory {
                    rpm: rpm_history.iter().copied().collect(),
                    wheel_slip: wheel_slip_history.iter().copied().collect(),
                    fx_sum: fx_sum_history.iter().copied().collect(),
                    lon_g: lon_g_history.iter().copied().collect(),
                    slip_ratio: slip_ratio_history.iter().copied().collect(),
                },
            );
        }

        sleep_interruptible(POLL_INTERVAL);
    }
}

#[cfg(not(target_os = "windows"))]
fn poll_loop() {
    set_state(
        ConnectionStatus::Error("共享内存仅支持 Windows 平台。".to_string()),
        None,
        TelemetryHistory::default(),
    );
    while !STOP.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(200));
    }
}

fn update_status_if_changed(status: ConnectionStatus, snapshot: Option<AcRallySnapshot>) {
    let mut state = STATE.lock().unwrap();
    if state.status != status || state.snapshot.is_some() != snapshot.is_some() {
        state.status = status;
        state.snapshot = snapshot;
        state.history = TelemetryHistory::default();
        GENERATION.fetch_add(1, Ordering::Relaxed);
    }
}

fn sleep_interruptible(duration: Duration) {
    let start = Instant::now();
    while start.elapsed() < duration {
        if STOP.load(Ordering::SeqCst) {
            break;
        }
        let remaining = duration.saturating_sub(start.elapsed());
        thread::sleep(remaining.min(Duration::from_millis(20)));
    }
}

#[cfg(target_os = "windows")]
enum OpenError {
    NotAvailable,
    WinError(String),
}

#[cfg(target_os = "windows")]
struct MappedPage<T> {
    handle: windows::Win32::Foundation::HANDLE,
    view: windows::Win32::System::Memory::MEMORY_MAPPED_VIEW_ADDRESS,
    _marker: std::marker::PhantomData<T>,
}

#[cfg(target_os = "windows")]
impl<T: Copy> MappedPage<T> {
    fn open(name: windows::core::PCWSTR) -> Result<Self, OpenError> {
        use windows::Win32::Foundation::{CloseHandle, ERROR_FILE_NOT_FOUND};
        use windows::Win32::System::Memory::{FILE_MAP_READ, MapViewOfFile, OpenFileMappingW};

        unsafe {
            let handle = match OpenFileMappingW(FILE_MAP_READ.0, false, name) {
                Ok(handle) if !handle.is_invalid() => handle,
                Ok(_) => return Err(OpenError::NotAvailable),
                Err(err) => {
                    if err.code() == ERROR_FILE_NOT_FOUND.to_hresult() {
                        return Err(OpenError::NotAvailable);
                    }
                    return Err(OpenError::WinError(format!("OpenFileMappingW 失败：{err}")));
                }
            };

            let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, std::mem::size_of::<T>());
            if view.Value.is_null() {
                let err = windows::core::Error::from_win32();
                let _ = CloseHandle(handle);
                return Err(OpenError::WinError(format!("MapViewOfFile 失败：{err}")));
            }

            Ok(Self {
                handle,
                view,
                _marker: std::marker::PhantomData,
            })
        }
    }

    fn read(&self) -> T {
        unsafe { std::ptr::read_unaligned(self.view.Value as *const T) }
    }
}

#[cfg(target_os = "windows")]
impl<T> Drop for MappedPage<T> {
    fn drop(&mut self) {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Memory::UnmapViewOfFile;

        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.handle);
        }
    }
}

#[cfg(target_os = "windows")]
struct SharedMemoryReader {
    static_page: MappedPage<RawStaticPage>,
    physics_page: MappedPage<RawPhysicsPage>,
    graphics_page: MappedPage<RawGraphicsPage>,
}

#[cfg(target_os = "windows")]
impl SharedMemoryReader {
    fn open() -> Result<Self, OpenError> {
        let static_page = MappedPage::open(windows::core::w!("Local\\acpmf_static"))?;
        let physics_page = MappedPage::open(windows::core::w!("Local\\acpmf_physics"))?;
        let graphics_page = MappedPage::open(windows::core::w!("Local\\acpmf_graphics"))?;
        Ok(Self {
            static_page,
            physics_page,
            graphics_page,
        })
    }

    fn read_snapshot(&self) -> AcRallySnapshot {
        AcRallySnapshot {
            static_page: StaticData::from(self.static_page.read()),
            physics: PhysicsData::from(self.physics_page.read()),
            graphics: GraphicsData::from(self.graphics_page.read()),
        }
    }
}
