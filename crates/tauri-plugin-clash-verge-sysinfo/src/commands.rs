use parking_lot::RwLock;
use serde::Serialize;
use sysinfo::{Disks, System};
use tauri::{AppHandle, Runtime, State, command};
use tauri_plugin_clipboard_manager::ClipboardExt as _;

use crate::Platform;

#[cfg(windows)]
mod windows_display;
#[cfg(windows)]
mod windows_hw;

#[derive(Serialize, specta::Type)]
pub struct SystemInfo {
    pub system_name: String,
    pub system_version: String,
    pub system_kernel_version: String,
    pub system_arch: String,
    pub app_version: String,
    pub app_core_mode: String,
    pub app_is_admin: bool,
}

impl From<Platform> for SystemInfo {
    fn from(platform: Platform) -> Self {
        Self {
            system_name: platform.sysinfo.system_name,
            system_version: platform.sysinfo.system_version,
            system_kernel_version: platform.sysinfo.system_kernel_version,
            system_arch: platform.sysinfo.system_arch,
            app_version: platform.appinfo.app_version,
            app_core_mode: platform.appinfo.app_core_mode,
            app_is_admin: platform.appinfo.app_is_admin,
        }
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct HardwareInfo {
    pub cpu_brand: String,
    pub cpu_logical_cores: usize,
    pub cpu_physical_cores: Option<usize>,
    pub total_memory_bytes: u64,
    pub available_memory_bytes: u64,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct HardwareDiskInfo {
    pub name: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Default, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WindowsGpuAdapter {
    pub manufacturer: Option<String>,
    pub board_brand: Option<String>,
    pub subsystem_vendor_id: Option<u16>,
    pub name: String,
    pub adapter_ram_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WindowsPhysicalDisk {
    pub friendly_name: String,
    pub size_bytes: u64,
    pub media_type: String,
}

#[derive(Debug, Clone, Serialize, Default, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WindowsMemoryModule {
    pub manufacturer: Option<String>,
    pub smbios_memory_type: Option<u32>,
    pub memory_standard: String,
    pub speed_mhz: Option<u32>,
    pub configured_clock_speed_mhz: Option<u32>,
    pub capacity_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Default, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WindowsCpuClocks {
    pub name: Option<String>,
    pub max_clock_speed_mhz: Option<u32>,
    pub current_clock_speed_mhz: Option<u32>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WindowsDisplayMonitor {
    pub instance_name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub width_cm: Option<u8>,
    pub height_cm: Option<u8>,
    pub diagonal_inches: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Default, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WindowsHardwareExtra {
    pub disks: Vec<HardwareDiskInfo>,
    pub gpus: Vec<String>,
    pub gpu_adapters: Vec<WindowsGpuAdapter>,
    pub physical_disks: Vec<WindowsPhysicalDisk>,
    pub memory_modules: Vec<WindowsMemoryModule>,
    pub cpu_clocks: Option<WindowsCpuClocks>,
    pub network_adapters: Vec<String>,
    pub motherboard_manufacturer: Option<String>,
    pub motherboard_product: Option<String>,
}

#[command]
#[specta::specta]
pub fn get_hardware_info() -> Result<HardwareInfo, String> {
    let mut sys = System::new();
    sys.refresh_cpu_all();
    sys.refresh_memory();

    Ok(HardwareInfo {
        cpu_brand: sys
            .cpus()
            .first()
            .map(|cpu| cpu.brand().trim().to_string())
            .unwrap_or_default(),
        cpu_logical_cores: sys.cpus().len(),
        cpu_physical_cores: System::physical_core_count(),
        total_memory_bytes: sys.total_memory(),
        available_memory_bytes: sys.available_memory(),
    })
}

#[command]
#[specta::specta]
pub fn get_disks() -> Result<Vec<HardwareDiskInfo>, String> {
    let disks = Disks::new_with_refreshed_list();
    let mut result: Vec<HardwareDiskInfo> = disks
        .list()
        .iter()
        .map(|disk| HardwareDiskInfo {
            name: disk.name().to_string_lossy().into_owned(),
            total_bytes: disk.total_space(),
            available_bytes: disk.available_space(),
        })
        .filter(|disk| disk.total_bytes > 0)
        .collect();

    result.sort_by(|a, b| a.name.cmp(&b.name));
    result.dedup_by(|a, b| a.name == b.name && a.total_bytes == b.total_bytes);
    Ok(result)
}

#[command]
#[specta::specta]
#[allow(clippy::missing_const_for_fn)]
pub fn get_windows_displays() -> Result<Vec<WindowsDisplayMonitor>, String> {
    #[cfg(windows)]
    {
        windows_display::query_displays()
    }
    #[cfg(not(windows))]
    {
        Ok(Vec::new())
    }
}

#[command]
#[specta::specta]
pub fn get_windows_hardware_extra() -> Result<WindowsHardwareExtra, String> {
    #[cfg(windows)]
    {
        windows_hw::query()
    }
    #[cfg(not(windows))]
    {
        Ok(WindowsHardwareExtra::default())
    }
}

#[command]
#[specta::specta]
pub fn get_system_info(state: State<'_, RwLock<Platform>>) -> Result<SystemInfo, String> {
    let platform = state.inner().read();
    Ok(SystemInfo::from(platform.clone()))
}

/// 获取应用的运行时间（毫秒）
#[command]
#[specta::specta]
pub fn get_app_uptime(state: State<'_, RwLock<Platform>>) -> Result<u128, String> {
    Ok(state.inner().read().appinfo.app_startup_time.elapsed().as_millis())
}

#[command]
#[specta::specta]
pub fn export_diagnostic_info<R: Runtime>(
    app_handle: AppHandle<R>,
    state: State<'_, RwLock<Platform>>,
) -> Result<(), String> {
    let info = state.inner().read().to_string();
    let clipboard = app_handle.clipboard();
    clipboard.write_text(info).map_err(|error| error.to_string())
}
