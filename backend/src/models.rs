use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRepo {
    pub id: String,
    pub project_id: String,
    pub label: String,       // e.g. "frontend", "backend", "docs"
    pub git_url: String,     // repository clone/remote url
    pub branch: String,      // e.g. "main", "develop"
    pub local_dir: String,   // local folder path on host machine
    pub is_default: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRepoInput {
    pub id: Option<String>,
    pub label: String,
    pub git_url: String,
    pub branch: Option<String>,
    pub local_dir: String,
    pub is_default: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub git_url: String,     // Primary or backward-compatible git url
    #[serde(default)]
    pub working_dir: String, // Primary or backward-compatible local dir
    #[serde(default)]
    pub branch: String,      // Primary or backward-compatible branch
    #[serde(default)]
    pub repos: Vec<ProjectRepo>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub description: Option<String>,
    pub git_url: Option<String>,
    pub working_dir: Option<String>,
    pub branch: Option<String>,
    pub repos: Option<Vec<ProjectRepoInput>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProjectRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub git_url: Option<String>,
    pub working_dir: Option<String>,
    pub branch: Option<String>,
    pub repos: Option<Vec<ProjectRepoInput>>,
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
    #[serde(default)]
    pub repo_ids: Vec<String>,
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
    pub repo_ids: Option<Vec<String>>,
    pub repo_id: Option<String>,
    pub title: String,
    pub task_type: String, // "develop" | "test"
    pub description: String,
    pub user_input: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub requirement_id: Option<String>,
    pub repo_ids: Option<Vec<String>>,
    pub repo_id: Option<String>,
    pub task_type: Option<String>,
    pub description: Option<String>,
    pub user_input: Option<String>,
    pub status: Option<String>,
    pub composed_prompt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub target_type: String, // "requirement", "task", "test"
    pub target_id: String,
    pub name: String,
    pub color: String, // "indigo", "sage", "ochre", "terracotta", "lavender"
    pub status: String, // "open", "closed"
    pub created_by: String, // "User", "Reviewer", etc.
    pub created_at: String,
    pub closed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTagRequest {
    pub target_type: String, // "requirement", "task", "test"
    pub target_id: String,
    pub name: String,
    pub color: Option<String>,
    pub created_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTagRequest {
    pub name: Option<String>,
    pub color: Option<String>,
    pub status: Option<String>, // "open", "closed"
    pub closed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RerunWithTagRequest {
    pub tag_name: Option<String>,
    pub user_input: Option<String>,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub repo_ids: Option<Vec<String>>,
    pub repo_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskExecution {
    pub id: String,
    pub task_id: String,
    #[serde(default = "default_execution_kind")]
    pub kind: String, // "develop" | "test"
    pub status: String, // "running", "success", "failed", "cancelled"
    pub prompt: String,
    pub agent_mode: String, // "pi_rpc"
    pub provider: String,
    pub model: String,
    pub logs: String,
    pub tool_calls: String, // JSON array of tool calls
    pub summary_json: Option<String>,
    pub tested_by_execution_id: Option<String>,
    pub tested_develop_execution_id: Option<String>,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub error_message: Option<String>,
}

fn default_execution_kind() -> String {
    "develop".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevelopLog {
    pub id: String,
    pub task_id: String,
    pub execution_id: String,
    pub status: String, // "success", "failed", "cancelled"
    pub summary: String, // 关键改动信息概要
    #[serde(default)]
    pub checklist: Vec<String>, // 需要验证的要求 checklist
    pub tested_by_execution_id: Option<String>,
    pub tested_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestRectificationItem {
    pub title: String,
    pub detail: String,
    #[serde(default)]
    pub tag_created: Option<bool>,
    #[serde(default)]
    pub tag_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestReport {
    pub id: String,
    pub task_id: String,
    pub execution_id: String,
    pub develop_execution_id: Option<String>,
    pub develop_log_id: Option<String>,
    pub status: String, // "success", "failed", "cancelled"
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub passed_items: Vec<String>,
    #[serde(default)]
    pub failed_items: Vec<String>,
    #[serde(default)]
    pub rectification_items: Vec<TestRectificationItem>,
    pub created_at: String,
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
    pub ssh_key_path: Option<String>,
    pub known_hosts_path: Option<String>,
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

    pub ssh_key_path: Option<String>,
    pub ssh_has_key_path: bool,
    pub known_hosts_path: Option<String>,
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

    pub ssh_key_path: Option<String>,
    pub known_hosts_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConnectionRequest {
    pub provider: String, // "gemini", "openai", "custom", "gitlab_ssh"
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub ssh_key_path: Option<String>,
    pub known_hosts_path: Option<String>,
    pub host: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConnectionResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestSshConnectionRequest {
    pub host: Option<String>, // default "git@gitlab.com"
    pub ssh_key_path: Option<String>,
    pub known_hosts_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestSshConnectionResponse {
    pub success: bool,
    pub message: String,
    pub resolved_ssh_command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitSyncResult {
    pub repo_id: String,
    pub label: String,
    pub local_dir: String,
    pub action: String, // "cloned" | "pulled" | "fetched" | "up_to_date"
    pub message: String,
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposePromptRequest {
    pub user_input: Option<String>,
    pub repo_ids: Option<Vec<String>>,
    pub repo_id: Option<String>,
    pub carrying_tag: Option<String>,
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
    pub repo_ids: Option<Vec<String>>,
    pub repo_id: Option<String>,
    pub carrying_tag: Option<String>,
    pub task_type: Option<String>, // "develop" | "test"
    pub tested_develop_log_id: Option<String>,
    pub force: Option<bool>,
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
pub struct SplitRequirementRequest {
    pub project_id: String,
    pub requirement_id: String,
    pub prompt: Option<String>,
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
    pub repo_ids: Option<Vec<String>>,
    pub sample_prompts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateTasksRequest {
    pub project_id: String,
    pub requirement_id: String,
    pub prompt: Option<String>,
}
