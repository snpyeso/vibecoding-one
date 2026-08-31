use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub git_url: String,
    pub working_dir: String,
    pub branch: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub description: Option<String>,
    pub git_url: String,
    pub working_dir: Option<String>,
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProjectRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub git_url: Option<String>,
    pub working_dir: Option<String>,
    pub branch: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Requirement {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub content: String,
    pub priority: String, // "high", "medium", "low"
    pub status: String,   // "pending", "in_progress", "completed", "cancelled"
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRequirementRequest {
    pub project_id: String,
    pub title: String,
    pub content: String,
    pub priority: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRequirementRequest {
    pub title: Option<String>,
    pub content: Option<String>,
    pub priority: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub project_id: String,
    pub requirement_id: Option<String>,
    pub title: String,
    pub task_type: String, // "develop", "test"
    pub description: String,
    pub user_input: Option<String>,
    pub status: String, // "pending", "running", "success", "failed", "cancelled"
    pub composed_prompt: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTaskRequest {
    pub project_id: String,
    pub requirement_id: Option<String>,
    pub title: String,
    pub task_type: String, // "develop" | "test"
    pub description: String,
    pub user_input: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub requirement_id: Option<String>,
    pub task_type: Option<String>,
    pub description: Option<String>,
    pub user_input: Option<String>,
    pub status: Option<String>,
    pub composed_prompt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskExecution {
    pub id: String,
    pub task_id: String,
    pub status: String, // "running", "success", "failed", "cancelled"
    pub prompt: String,
    pub agent_mode: String, // "pi_rpc"
    pub provider: String,
    pub model: String,
    pub logs: String,
    pub tool_calls: String, // JSON array of tool calls
    pub started_at: String,
    pub completed_at: Option<String>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub gemini_api_key: Option<String>,
    pub gemini_base_url: Option<String>,
    pub gemini_model: Option<String>,
    pub openai_api_key: Option<String>,
    pub openai_base_url: Option<String>,
    pub openai_model: Option<String>,
    pub custom_provider_name: Option<String>,
    pub custom_api_key: Option<String>,
    pub custom_base_url: Option<String>,
    pub custom_model: Option<String>,
    pub default_provider: String, // "gemini", "openai", "custom"
    pub auto_commit: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskedSettings {
    pub gemini_api_key_masked: Option<String>,
    pub gemini_has_key: bool,
    pub gemini_base_url: Option<String>,
    pub gemini_model: Option<String>,

    pub openai_api_key_masked: Option<String>,
    pub openai_has_key: bool,
    pub openai_base_url: Option<String>,
    pub openai_model: Option<String>,

    pub custom_provider_name: Option<String>,
    pub custom_api_key_masked: Option<String>,
    pub custom_has_key: bool,
    pub custom_base_url: Option<String>,
    pub custom_model: Option<String>,

    pub default_provider: String,
    pub auto_commit: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSettingsRequest {
    pub gemini_api_key: Option<String>,
    pub gemini_base_url: Option<String>,
    pub gemini_model: Option<String>,

    pub openai_api_key: Option<String>,
    pub openai_base_url: Option<String>,
    pub openai_model: Option<String>,

    pub custom_provider_name: Option<String>,
    pub custom_api_key: Option<String>,
    pub custom_base_url: Option<String>,
    pub custom_model: Option<String>,

    pub default_provider: Option<String>,
    pub auto_commit: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConnectionRequest {
    pub provider: String, // "gemini", "openai", "custom"
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConnectionResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposePromptRequest {
    pub user_input: Option<String>,
    pub persist: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposePromptResponse {
    pub task_id: String,
    pub prompt: String,
    pub order: Vec<String>, // ["input", "task", "requirement", "project"]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunTaskRequest {
    pub user_input: Option<String>,
    pub provider: Option<String>,
    pub model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prompt {
    pub id: String,
    pub owner_type: String, // "project" | "requirement" | "task"
    pub owner_id: String,
    pub sort_order: i64,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePromptRequest {
    pub owner_type: String, // "project" | "requirement" | "task"
    pub owner_id: String,
    pub sort_order: Option<i64>,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePromptRequest {
    pub sort_order: Option<i64>,
    pub content: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReorderPromptsRequest {
    pub owner_type: String,
    pub owner_id: String,
    pub prompt_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateRequirementRequest {
    pub project_id: String,
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateRequirementResponse {
    pub title: String,
    pub content: String,
    pub priority: String,
    pub sample_prompts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateTaskRequest {
    pub project_id: String,
    pub requirement_id: Option<String>,
    pub prompt: Option<String>,
    pub task_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateTaskResponse {
    pub title: String,
    pub task_type: String,
    pub description: String,
    pub user_input: Option<String>,
    pub sample_prompts: Vec<String>,
}
