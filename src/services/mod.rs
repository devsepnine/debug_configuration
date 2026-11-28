pub mod detection;
mod executor;
mod mcp;
pub mod platform;
mod self_update;
mod storage;
mod update_check;

pub use executor::{
    RunEvent, eof_session, force_kill_process_tree, interrupt_session, interrupt_session_process,
    kill_all_running_processes, prewarm_shell_detection, register_running_pid, resize_session_pty,
    resolve_spring_build_tool, run_configuration_stream, terminate_session_process,
    unregister_running_pid, write_session_stdin,
};
pub use mcp::{
    CreateConfigurationArgs, DedupLookup, DedupScope, DeleteConfigurationArgs, MAX_SEARCH_MATCHES,
    MCP_DEDUP_MAX_ENTRIES, MCP_DEDUP_WINDOW, McpEvent, McpOp, McpOutcome, McpPermission,
    McpRequest, McpRequestLog, McpServerConfig, UpdateConfigurationArgs, load_or_create_token,
    mask_token, regenerate_token, server as mcp_server, tools_for as mcp_tools_for,
};
pub use self_update::{RelaunchPlan, cleanup_stale_update_artifacts, download_and_apply};
pub use storage::{
    AccentColor, AppSettings, export_configurations, export_text, import_configurations,
    load_or_migrate_store, load_settings, save_settings, save_to_store,
};
pub use update_check::{CURRENT_VERSION, UpdateDownload, UpdateOutcome, check_latest_release};
