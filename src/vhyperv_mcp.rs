//! Thin v-layer client for the kernel `HyperVMCP` service authority.
//!
//! Exposes explicit app lifecycle and catalog verbs (`start_app`, `stop_app`,
//! `pause_app`, `resume_app`, `kill_app`, `refresh_apps`, `probe`) so
//! blueprints such as `hello_world` and Codex CLI never need raw HID ring
//! injection (`VKeyboard` / `InputCombo`) to launch apps.

use crate::bp_abi;

/// Optional target corner when launching an app window.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DockCorner {
    None = 0,
    TopLeft = 1,
    TopRight = 2,
    BottomLeft = 3,
    BottomRight = 4,
}

/// Opaque handle returned by [`start_app`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AppHandle(pub u64);

/// HyperVMCP error codes returned across the v-layer boundary.
pub const ERR_NOT_WIRED: i32 = -38;

/// Launch an app via the kernel `HyperVMCP` authority.
pub fn start_app(app_id: &str, dock_corner: DockCorner) -> Result<AppHandle, i32> {
    let mut handle = 0u64;
    let rc = unsafe {
        bp_abi::trueos_cabi_hyperv_mcp_start_app(
            app_id.as_ptr(),
            app_id.len(),
            dock_corner as u8,
            &mut handle,
        )
    };
    if rc == 0 {
        Ok(AppHandle(handle))
    } else {
        Err(rc)
    }
}

/// Launch an app via the kernel `HyperVMCP` authority, bound directly to the
/// Shell3 UI4 `target_window` returned by `vshell::spawn_window`.
pub fn start_app_in_window(
    app_id: &str,
    dock_corner: DockCorner,
    target_window: u32,
) -> Result<AppHandle, i32> {
    let mut handle = 0u64;
    let rc = unsafe {
        bp_abi::trueos_cabi_hyperv_mcp_start_app_in_window(
            app_id.as_ptr(),
            app_id.len(),
            dock_corner as u8,
            target_window,
            &mut handle,
        )
    };
    if rc == 0 {
        Ok(AppHandle(handle))
    } else {
        Err(rc)
    }
}

/// Gracefully stop a running app handle and release its slot.
pub fn stop_app(handle: AppHandle) -> Result<(), i32> {
    let rc = unsafe { bp_abi::trueos_cabi_hyperv_mcp_stop_app(handle.0) };
    if rc == 0 { Ok(()) } else { Err(rc) }
}

/// Pause a running app handle.
pub fn pause_app(handle: AppHandle) -> Result<(), i32> {
    let rc = unsafe { bp_abi::trueos_cabi_hyperv_mcp_pause_app(handle.0) };
    if rc == 0 { Ok(()) } else { Err(rc) }
}

/// Resume a paused app handle.
pub fn resume_app(handle: AppHandle) -> Result<(), i32> {
    let rc = unsafe { bp_abi::trueos_cabi_hyperv_mcp_resume_app(handle.0) };
    if rc == 0 { Ok(()) } else { Err(rc) }
}

/// Force-terminate a running app handle and release its slot.
pub fn kill_app(handle: AppHandle) -> Result<(), i32> {
    let rc = unsafe { bp_abi::trueos_cabi_hyperv_mcp_kill_app(handle.0) };
    if rc == 0 { Ok(()) } else { Err(rc) }
}

/// Request a pull-mode AppDB catalog refresh.
pub fn refresh_apps() -> Result<u64, i32> {
    Ok(unsafe { bp_abi::trueos_cabi_hyperv_mcp_refresh_apps() })
}

/// Publish the complete online catalogue fetched by the App Store buildin.
///
/// The payload is newline-separated archive basenames. The kernel validates and caches the
/// names for `list_apps`; it does not perform network I/O on behalf of the caller.
pub fn publish_online_apps(payload: &[u8]) -> Result<u64, i32> {
    let rc = unsafe {
        bp_abi::trueos_cabi_hyperv_mcp_publish_online_apps_v1(payload.as_ptr(), payload.len())
    };
    if rc >= 0 { Ok(rc as u64) } else { Err(rc) }
}

/// Query peer readiness from `HyperVMCP`.
pub fn probe() -> Result<bool, i32> {
    Ok(unsafe { bp_abi::trueos_cabi_hyperv_mcp_probe() } != 0)
}
