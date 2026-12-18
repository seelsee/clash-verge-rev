use super::CmdResult;
use crate::core::remote_control::{self, RemoteControlConfig};
use clash_verge_logging::{Type, logging};

#[tauri::command]
#[specta::specta]
#[allow(clippy::unnecessary_wraps, reason = "Preserve the existing IPC result contract")]
pub fn set_remote_control_config(payload: RemoteControlConfig) -> CmdResult {
    remote_control::set_config(payload);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn log_remote_control_status(message: String) {
    logging!(warn, Type::System, "[clash-verge-control] {}", message);
}
