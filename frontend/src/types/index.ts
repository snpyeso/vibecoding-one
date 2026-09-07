export type JsonValue =
  | string
  | number
  | boolean
  | null
  | JsonValue[]
  | { [key: string]: JsonValue };

export interface ProjectRepo {
  id: string;
  project_id: string;
  label: string; // e.g. "frontend", "backend", "docs"
  git_url: string;
  branch: string;
  local_dir: string;
  is_default: boolean;
  created_at: string;
  updated_at: string;
}

export interface ProjectRepoInput {
  id?: string;
  label: string;
  git_url: string;
  branch?: string;
  local_dir: string;
  is_default?: boolean;
}

export interface Project {
  id: string;
  name: string;
  description: string;
  git_url: string;
  working_dir: string;
  branch: string;
  repos?: ProjectRepo[];
  status: string;
  created_at: string;
  updated_at: string;
}

export interface CreateProjectRequest {
  name: string;
  description?: string;
  git_url?: string;
  working_dir?: string;
  branch?: string;
  repos?: ProjectRepoInput[];
}

export interface UpdateProjectRequest {
  name?: string;
  description?: string;
  git_url?: string;
  working_dir?: string;
  branch?: string;
  repos?: ProjectRepoInput[];
  status?: string;
}

export interface Tag {
  id: string;
  target_type: 'requirement' | 'task' | 'test' | string;
  target_id: string;
  name: string;
  color: 'indigo' | 'sage' | 'ochre' | 'terracotta' | 'lavender' | string;
  status: 'open' | 'closed';
  created_by: string;
  created_at: string;
  closed_at?: string | null;
}

export interface CreateTagRequest {
  target_type: 'requirement' | 'task' | 'test' | string;
  target_id: string;
  name: string;
  color?: string;
  created_by?: string;
}

export interface UpdateTagRequest {
  name?: string;
  color?: string;
  status?: 'open' | 'closed' | string;
  closed_at?: string;
}

export interface RerunWithTagRequest {
  tag_name?: string;
  user_input?: string;
  provider?: string;
  model?: string;
  repo_ids?: string[];
  repo_id?: string;
}

export interface GitStatusInfo {
  current_branch: string;
  latest_commit_hash: string;
  latest_commit_message: string;
  is_clean: boolean;
  modified_files: string[];
  remote_url?: string | null;
}

export interface Requirement {
  id: string;
  project_id: string;
  title: string;
  content: string;
  priority: 'high' | 'medium' | 'low';
  status: 'pending' | 'in_progress' | 'completed' | 'cancelled';
  created_at: string;
  updated_at: string;
}

export interface CreateRequirementRequest {
  project_id: string;
  title: string;
  content: string;
  priority?: string;
  status?: string;
  initial_prompts?: string[];
}

export interface UpdateRequirementRequest {
  title?: string;
  content?: string;
  priority?: string;
  status?: string;
}

export interface Task {
  id: string;
  project_id: string;
  requirement_id?: string | null;
  repo_ids?: string[];
  repo_id?: string | null;
  title: string;
  task_type: 'develop' | 'test' | string;
  description: string;
  user_input?: string | null;
  status: 'pending' | 'running' | 'success' | 'failed' | 'cancelled';
  composed_prompt?: string | null;
  created_at: string;
  updated_at: string;
}

export interface CreateTaskRequest {
  project_id: string;
  requirement_id?: string;
  repo_ids?: string[];
  repo_id?: string;
  title: string;
  task_type: string;
  description: string;
  user_input?: string;
}

export interface UpdateTaskRequest {
  title?: string;
  requirement_id?: string;
  repo_ids?: string[];
  repo_id?: string;
  task_type?: string;
  description?: string;
  user_input?: string;
  status?: string;
  composed_prompt?: string;
}

export interface TaskExecution {
  id: string;
  task_id: string;
  kind?: 'develop' | 'test' | string;
  status: 'running' | 'success' | 'failed' | 'cancelled';
  prompt: string;
  agent_mode: string;
  provider: string;
  model: string;
  logs: string;
  tool_calls: string; // JSON string
  summary_json?: string | null;
  tested_by_execution_id?: string | null;
  tested_develop_execution_id?: string | null;
  started_at: string;
  completed_at?: string | null;
  error_message?: string | null;
}

export interface DevelopLog {
  id: string;
  task_id: string;
  execution_id: string;
  status: 'success' | 'failed' | 'cancelled' | string;
  summary: string;
  checklist: string[];
  tested_by_execution_id?: string | null;
  tested_at?: string | null;
  created_at: string;
}

export interface TestRectificationItem {
  title: string;
  detail: string;
  tag_created?: boolean;
  tag_id?: string;
}

export interface TestReport {
  id: string;
  task_id: string;
  execution_id: string;
  develop_execution_id?: string | null;
  develop_log_id?: string | null;
  status: 'success' | 'failed' | 'cancelled' | string;
  title: string;
  summary: string;
  passed_items: string[];
  failed_items: string[];
  rectification_items: TestRectificationItem[];
  created_at: string;
}

export interface ToolCallRecord {
  id: string;
  name: string; // "read" | "write" | "edit" | "bash"
  args: JsonValue;
  result?: JsonValue;
  is_error: boolean;
  timestamp: string;
}

export interface AgentLogEvent {
  execution_id: string;
  task_id: string;
  event_type: 'info' | 'agent_start' | 'tool_start' | 'tool_update' | 'tool_end' | 'text_delta' | 'agent_end' | 'error' | 'done' | 'cancelled';
  message: string;
  tool_name?: string | null;
  tool_args?: JsonValue;
  tool_result?: JsonValue;
  timestamp: string;
}

export interface MaskedSettings {
  gemini_api_key_masked?: string | null;
  gemini_has_key: boolean;
  gemini_base_url?: string | null;
  gemini_model?: string | null;

  openai_api_key_masked?: string | null;
  openai_has_key: boolean;
  openai_base_url?: string | null;
  openai_model?: string | null;

  custom_provider_name?: string | null;
  custom_api_key_masked?: string | null;
  custom_has_key: boolean;
  custom_base_url?: string | null;
  custom_model?: string | null;

  default_provider: 'gemini' | 'openai' | 'custom' | string;
  auto_commit: boolean;

  ssh_key_path?: string | null;
  ssh_has_key_path?: boolean;
  known_hosts_path?: string | null;
}

export interface UpdateSettingsRequest {
  gemini_api_key?: string;
  gemini_base_url?: string;
  gemini_model?: string;

  openai_api_key?: string;
  openai_base_url?: string;
  openai_model?: string;

  custom_provider_name?: string;
  custom_api_key?: string;
  custom_base_url?: string;
  custom_model?: string;

  default_provider?: string;
  auto_commit?: boolean;

  ssh_key_path?: string;
  known_hosts_path?: string;
}

export interface TestConnectionRequest {
  provider: string;
  api_key?: string;
  base_url?: string;
  model?: string;
  ssh_key_path?: string;
  known_hosts_path?: string;
  host?: string;
}

export interface TestConnectionResponse {
  success: boolean;
  message: string;
}

export interface TestSshConnectionRequest {
  host?: string;
  ssh_key_path?: string;
  known_hosts_path?: string;
}

export interface TestSshConnectionResponse {
  success: boolean;
  message: string;
  resolved_ssh_command?: string;
}

export interface GitSyncResult {
  repo_id: string;
  label: string;
  local_dir: string;
  action: string;
  message: string;
  success: boolean;
}

export interface ComposePromptRequest {
  user_input?: string;
  repo_ids?: string[];
  repo_id?: string;
  carrying_tag?: string;
  persist?: boolean;
}

export interface ComposePromptResponse {
  task_id: string;
  prompt: string;
  order: string[]; // ["input", "task", "requirement", "project"]
}

export interface RunTaskRequest {
  user_input?: string;
  provider?: string;
  model?: string;
  repo_ids?: string[];
  repo_id?: string;
  carrying_tag?: string;
  task_type?: 'develop' | 'test' | string;
  tested_develop_log_id?: string;
  force?: boolean;
}

export interface Prompt {
  id: string;
  owner_type: 'project' | 'requirement' | 'task';
  owner_id: string;
  sort_order: number;
  content: string;
  created_at: string;
  updated_at: string;
}

export interface CreatePromptRequest {
  owner_type: 'project' | 'requirement' | 'task';
  owner_id: string;
  sort_order?: number;
  content: string;
}

export interface UpdatePromptRequest {
  sort_order?: number;
  content?: string;
}

export interface ReorderPromptsRequest {
  owner_type: 'project' | 'requirement' | 'task';
  owner_id: string;
  prompt_ids: string[];
}

export interface GenerateRequirementRequest {
  project_id: string;
  prompt: string;
}

export interface GenerateRequirementResponse {
  title: string;
  content: string;
  priority: 'high' | 'medium' | 'low';
  sample_prompts: string[];
}

export interface SplitRequirementRequest {
  project_id: string;
  requirement_id: string;
  prompt?: string;
}

export interface GenerateTaskRequest {
  project_id: string;
  requirement_id?: string;
  prompt?: string;
  task_type?: string;
}

export interface GenerateTaskResponse {
  title: string;
  task_type: 'develop' | 'test' | string;
  description: string;
  user_input?: string | null;
  repo_ids?: string[];
  sample_prompts: string[];
}

export interface GenerateTasksRequest {
  project_id: string;
  requirement_id: string;
  prompt?: string;
}
