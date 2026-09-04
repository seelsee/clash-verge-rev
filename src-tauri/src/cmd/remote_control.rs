use super::{CmdResult, StringifyErr as _};
use crate::core::remote_control::{self, RemoteControlConfig};
use clash_verge_logging::{Type, logging};

#[tauri::command]
pub fn set_remote_control_config(payload: serde_json::Value) -> CmdResult {
    let config: RemoteControlConfig = serde_json::from_value(payload).stringify_err()?;
    remote_control::set_config(config);
    Ok(())
}

#[tauri::command]
pub fn log_remote_control_status(message: String) {
    logging!(warn, Type::System, "[clash-verge-control] {}", message);
}
