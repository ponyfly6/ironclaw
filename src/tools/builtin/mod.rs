//! Built-in tools that come with the agent.

mod echo;
pub mod extension_tools;
mod file;
pub mod file_edit_guard;
pub mod file_history;
mod glob_tool;
mod grep_tool;
mod http;
mod job;
mod json;
pub mod memory;
mod message;
pub mod path_utils;
mod plan;
mod restart;
pub mod routine;
pub mod secrets_tools;
pub(crate) mod shell;
pub mod skill_tools;
pub mod system;
mod time;
mod tool_info;

pub use echo::EchoTool;
pub use extension_tools::{
    ExtensionInfoTool, ToolActivateTool, ToolAuthTool, ToolInstallTool, ToolListTool,
    ToolPermissionSetTool, ToolRemoveTool, ToolSearchTool, ToolUpgradeTool,
};
pub use file::{ApplyPatchTool, ListDirTool, ReadFileTool, WriteFileTool};
pub use file_edit_guard::{SharedReadFileState, shared_read_file_state};
pub use file_history::{FileHistory, FileUndoTool, SharedFileHistory, shared_file_history};
pub use glob_tool::GlobTool;
pub use grep_tool::GrepTool;
pub use http::{HttpTool, extract_host_from_params};
pub use job::{
    CancelJobTool, CreateJobTool, JobEventsTool, JobPromptTool, JobStatusTool, ListJobsTool,
    PromptQueue, SchedulerSlot,
};
pub use json::JsonTool;
pub use memory::{MemoryReadTool, MemorySearchTool, MemoryTreeTool, MemoryWriteTool};
pub use message::MessageTool;
pub use plan::PlanUpdateTool;
pub use restart::RestartTool;
pub use routine::{
    EventEmitTool, RoutineCreateTool, RoutineDeleteTool, RoutineFireTool, RoutineHistoryTool,
    RoutineListTool, RoutineUpdateTool,
};
pub use secrets_tools::{SecretDeleteTool, SecretListTool};
pub use shell::ShellTool;
pub use skill_tools::{SkillInstallTool, SkillListTool, SkillRemoveTool, SkillSearchTool};
pub use system::{SystemToolsListTool, SystemVersionTool};
pub use time::TimeTool;
pub use tool_info::ToolInfoTool;
mod html_converter;
pub mod image_analyze;
pub mod image_edit;
pub mod image_gen;

pub use html_converter::convert_html_to_markdown;
pub use image_analyze::ImageAnalyzeTool;
pub use image_edit::ImageEditTool;
pub use image_gen::ImageGenerateTool;

/// Detect image media type from file extension via `mime_guess`.
/// Falls back to `image/jpeg` for unrecognized or non-image extensions.
pub(crate) fn media_type_from_path(path: &str) -> String {
    mime_guess::from_path(path)
        .first_raw()
        .filter(|m| m.starts_with("image/"))
        .unwrap_or("image/jpeg")
        .to_string()
}

/// Best-effort image media type detection from base64-encoded bytes.
///
/// The image generation APIs used by built-in tools don't always return an
/// explicit MIME type, so inspect a short decoded prefix and fall back to PNG.
pub(crate) fn media_type_from_base64_data(b64: &str) -> &'static str {
    use base64::Engine;

    let prefix_len = b64.len().min(128);
    let prefix_len = prefix_len - (prefix_len % 4);
    if prefix_len == 0 {
        return "image/png";
    }

    let decoded = match base64::engine::general_purpose::STANDARD.decode(&b64[..prefix_len]) {
        Ok(bytes) => bytes,
        Err(_) => return "image/png",
    };

    if decoded.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if decoded.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if decoded.starts_with(b"GIF87a") || decoded.starts_with(b"GIF89a") {
        "image/gif"
    } else if decoded.starts_with(b"RIFF") && decoded.get(8..12) == Some(b"WEBP".as_slice()) {
        "image/webp"
    } else {
        "image/png"
    }
}

/// Build a MiniMax image generation endpoint from a provider base URL.
///
/// IronClaw configs may point either at the provider root
/// (`https://api.minimaxi.com`) or the versioned API base
/// (`https://api.minimaxi.com/v1`). Normalize both to the same endpoint.
pub(crate) fn minimax_image_generation_url(base_url: &str) -> String {
    let trimmed = base_url.trim_end_matches('/');
    if trimmed.ends_with("/v1") {
        format!("{trimmed}/image_generation")
    } else {
        format!("{trimmed}/v1/image_generation")
    }
}

#[cfg(test)]
mod tests {
    use super::minimax_image_generation_url;

    #[test]
    fn minimax_image_generation_url_accepts_versioned_base() {
        assert_eq!(
            minimax_image_generation_url("https://api.minimaxi.com/v1"),
            "https://api.minimaxi.com/v1/image_generation"
        );
    }

    #[test]
    fn minimax_image_generation_url_accepts_root_base() {
        assert_eq!(
            minimax_image_generation_url("https://api.minimaxi.com"),
            "https://api.minimaxi.com/v1/image_generation"
        );
    }
}
