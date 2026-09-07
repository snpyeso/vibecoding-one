import type {
  AgentLogEvent,
  ComposePromptRequest,
  ComposePromptResponse,
  CreateProjectRequest,
  CreatePromptRequest,
  CreateRequirementRequest,
  CreateTagRequest,
  CreateTaskRequest,
  DevelopLog,
  GenerateRequirementRequest,
  GenerateRequirementResponse,
  GenerateTaskRequest,
  GenerateTaskResponse,
  GitStatusInfo,
  GitSyncResult,
  MaskedSettings,
  Project,
  ProjectRepo,
  Prompt,
  ReorderPromptsRequest,
  Requirement,
  RerunWithTagRequest,
  RunTaskRequest,
  Tag,
  Task,
  TaskExecution,
  TestConnectionRequest,
  TestConnectionResponse,
  TestReport,
  TestSshConnectionRequest,
  TestSshConnectionResponse,
  UpdateProjectRequest,
  UpdatePromptRequest,
  UpdateRequirementRequest,
  UpdateSettingsRequest,
  UpdateTagRequest,
  UpdateTaskRequest,
} from '../types';

const API_BASE = '/api';

async function request<T>(path: string, options?: RequestInit): Promise<T> {
  const res = await fetch(`${API_BASE}${path}`, {
    ...options,
    headers: {
      'Content-Type': 'application/json',
      ...(options?.headers || {}),
    },
  });

  if (!res.ok) {
    const errText = await res.text();
    let message = errText;
    try {
      const json = JSON.parse(errText);
      message = json.message || json.error || errText;
    } catch {
      // ignore
    }
    throw new Error(message || `Request failed with status ${res.status}`);
  }

  return res.json() as Promise<T>;
}

export const api = {
  // Health
  getHealth: () => request<{ status: string; app: string; version: string; pi_agent: string; execution_host: string }>('/health'),

  // Settings
  getSettings: () => request<MaskedSettings>('/settings'),
  updateSettings: (payload: UpdateSettingsRequest) =>
    request<MaskedSettings>('/settings', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  testConnection: (payload: TestConnectionRequest) =>
    request<TestConnectionResponse>('/settings/test', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  testSshConnection: (payload: TestSshConnectionRequest) =>
    request<TestSshConnectionResponse>('/settings/test-ssh', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),

  // Projects & Multi-Git Repos
  listProjects: () => request<Project[]>('/projects'),
  getProject: (id: string) => request<Project>(`/projects/${id}`),
  createProject: (payload: CreateProjectRequest) =>
    request<Project>('/projects', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updateProject: (id: string, payload: UpdateProjectRequest) =>
    request<Project>(`/projects/${id}`, {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),
  deleteProject: (id: string) =>
    request<{ success: boolean }>(`/projects/${id}`, {
      method: 'DELETE',
    }),
  listProjectRepos: (projectId: string) => request<ProjectRepo[]>(`/projects/${projectId}/repos`),
  createProjectRepo: (projectId: string, payload: { label: string; git_url: string; branch?: string; local_dir: string; is_default?: boolean }) =>
    request<ProjectRepo>(`/projects/${projectId}/repos`, {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  getProjectGitStatus: (id: string) => request<GitStatusInfo>(`/projects/${id}/git/status`),
  getProjectRepoGitStatus: (projectId: string, repoId: string) =>
    request<GitStatusInfo>(`/projects/${projectId}/repos/${repoId}/git/status`),
  syncProjectGit: (projectId: string) =>
    request<GitSyncResult[]>(`/projects/${projectId}/git/sync`, { method: 'POST' }),
  fetchProjectGit: (projectId: string) =>
    request<GitSyncResult[]>(`/projects/${projectId}/git/fetch`, { method: 'POST' }),
  pullProjectGit: (projectId: string) =>
    request<GitSyncResult[]>(`/projects/${projectId}/git/pull`, { method: 'POST' }),
  syncProjectRepoGit: (projectId: string, repoId: string) =>
    request<GitSyncResult>(`/projects/${projectId}/repos/${repoId}/git/sync`, { method: 'POST' }),
  fetchProjectRepoGit: (projectId: string, repoId: string) =>
    request<GitSyncResult>(`/projects/${projectId}/repos/${repoId}/git/fetch`, { method: 'POST' }),
  pullProjectRepoGit: (projectId: string, repoId: string) =>
    request<GitSyncResult>(`/projects/${projectId}/repos/${repoId}/git/pull`, { method: 'POST' }),
  cloneProjectRepoGit: (projectId: string, repoId: string) =>
    request<GitSyncResult>(`/projects/${projectId}/repos/${repoId}/git/clone`, { method: 'POST' }),

  // Requirements
  listRequirements: (projectId?: string) => {
    const q = projectId ? `?project_id=${encodeURIComponent(projectId)}` : '';
    return request<Requirement[]>(`/requirements${q}`);
  },
  getRequirement: (id: string) => request<Requirement>(`/requirements/${id}`),
  createRequirement: (payload: CreateRequirementRequest) =>
    request<Requirement>('/requirements', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updateRequirement: (id: string, payload: UpdateRequirementRequest) =>
    request<Requirement>(`/requirements/${id}`, {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),
  deleteRequirement: (id: string) =>
    request<{ success: boolean }>(`/requirements/${id}`, {
      method: 'DELETE',
    }),

  // Tasks
  listTasks: (projectId?: string, requirementId?: string) => {
    const params = new URLSearchParams();
    if (projectId) params.append('project_id', projectId);
    if (requirementId) params.append('requirement_id', requirementId);
    const q = params.toString() ? `?${params.toString()}` : '';
    return request<Task[]>(`/tasks${q}`);
  },
  getTask: (id: string) => request<Task>(`/tasks/${id}`),
  createTask: (payload: CreateTaskRequest) =>
    request<Task>('/tasks', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updateTask: (id: string, payload: UpdateTaskRequest) =>
    request<Task>(`/tasks/${id}`, {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),
  deleteTask: (id: string) =>
    request<{ success: boolean }>(`/tasks/${id}`, {
      method: 'DELETE',
    }),
  composePrompt: (taskId: string, userInput?: string, repoIds?: string[] | string, carryingTag?: string, persist: boolean = true) => {
    const payload: ComposePromptRequest = { user_input: userInput, carrying_tag: carryingTag, persist };
    if (Array.isArray(repoIds)) {
      payload.repo_ids = repoIds;
    } else if (typeof repoIds === 'string') {
      payload.repo_id = repoIds;
      payload.repo_ids = [repoIds];
    }
    return request<ComposePromptResponse>(`/tasks/${taskId}/compose-prompt`, {
      method: 'POST',
      body: JSON.stringify(payload),
    });
  },
  runTask: (
    taskId: string,
    userInput?: string,
    provider?: string,
    model?: string,
    repoIds?: string[] | string,
    carryingTag?: string,
    options?: { task_type?: string; tested_develop_log_id?: string; force?: boolean }
  ) => {
    const payload: RunTaskRequest = {
      user_input: userInput,
      provider,
      model,
      carrying_tag: carryingTag,
      task_type: options?.task_type,
      tested_develop_log_id: options?.tested_develop_log_id,
      force: options?.force,
    };
    if (Array.isArray(repoIds)) {
      payload.repo_ids = repoIds;
    } else if (typeof repoIds === 'string') {
      payload.repo_id = repoIds;
      payload.repo_ids = [repoIds];
    }
    return request<{ success: boolean; execution_id: string; task_type?: string; tested_develop_log_id?: string }>(`/tasks/${taskId}/run`, {
      method: 'POST',
      body: JSON.stringify(payload),
    });
  },
  abortTask: (taskId: string) =>
    request<{ success: boolean }>(`/tasks/${taskId}/abort`, {
      method: 'POST',
    }),
  listTaskExecutions: (taskId: string) => request<TaskExecution[]>(`/tasks/${taskId}/executions`),

  // Develop Logs (AI 开发记录)
  listDevelopLogs: (taskId: string) => request<DevelopLog[]>(`/tasks/${taskId}/develop-logs`),
  getLatestUntestedDevelopLog: (taskId: string) =>
    request<DevelopLog | null>(`/tasks/${taskId}/latest-untested-develop-log`),
  getDevelopLog: (id: string) => request<DevelopLog>(`/develop-logs/${id}`),

  // Test Reports (AI 测试报告)
  listTestReports: (taskId: string) => request<TestReport[]>(`/tasks/${taskId}/test-reports`),
  getTestReport: (id: string) => request<TestReport>(`/test-reports/${id}`),

  // Tags (Requirement, Task, Test tags)
  listTags: (targetType?: string, targetId?: string, status?: string) => {
    const params = new URLSearchParams();
    if (targetType) params.append('target_type', targetType);
    if (targetId) params.append('target_id', targetId);
    if (status) params.append('status', status);
    const q = params.toString() ? `?${params.toString()}` : '';
    return request<Tag[]>(`/tags${q}`);
  },
  getTag: (id: string) => request<Tag>(`/tags/${id}`),
  createTag: (payload: CreateTagRequest) =>
    request<Tag>('/tags', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updateTag: (id: string, payload: UpdateTagRequest) =>
    request<Tag>(`/tags/${id}`, {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),
  closeTag: (id: string) =>
    request<Tag>(`/tags/${id}/close`, {
      method: 'PUT',
    }),
  reopenTag: (id: string) =>
    request<Tag>(`/tags/${id}/reopen`, {
      method: 'PUT',
    }),
  rerunWithTag: (id: string, payload?: RerunWithTagRequest) =>
    request<{ success: boolean; execution_id: string; carrying_tag: string; task_id: string }>(`/tags/${id}/rerun`, {
      method: 'POST',
      body: JSON.stringify(payload || {}),
    }),
  deleteTag: (id: string) =>
    request<{ success: boolean }>(`/tags/${id}`, {
      method: 'DELETE',
    }),

  // Executions
  getExecution: (id: string) => request<TaskExecution>(`/executions/${id}`),
  subscribeExecutionEvents: (executionId: string, onEvent: (data: AgentLogEvent) => void, onError?: (err: Event) => void) => {
    const eventSource = new EventSource(`${API_BASE}/executions/${executionId}/events`);
    eventSource.onmessage = (e) => {
      try {
        const parsed = JSON.parse(e.data) as AgentLogEvent;
        onEvent(parsed);
      } catch (err) {
        console.error('Failed to parse SSE event:', err);
      }
    };
    if (onError) {
      eventSource.onerror = (event) => onError(event);
    }
    return () => eventSource.close();
  },

  // Prompts (Multi-prompts on Project / Requirement / Task)
  listPrompts: (ownerType?: string, ownerId?: string) => {
    const params = new URLSearchParams();
    if (ownerType) params.append('owner_type', ownerType);
    if (ownerId) params.append('owner_id', ownerId);
    const q = params.toString() ? `?${params.toString()}` : '';
    return request<Prompt[]>(`/prompts${q}`);
  },
  getPrompt: (id: string) => request<Prompt>(`/prompts/${id}`),
  createPrompt: (payload: CreatePromptRequest) =>
    request<Prompt>('/prompts', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updatePrompt: (id: string, payload: UpdatePromptRequest) =>
    request<Prompt>(`/prompts/${id}`, {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),
  deletePrompt: (id: string) =>
    request<{ success: boolean }>(`/prompts/${id}`, {
      method: 'DELETE',
    }),
  reorderPrompts: (payload: ReorderPromptsRequest) =>
    request<{ success: boolean }>('/prompts/reorder', {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),

  // AI Assistance (OpenAI / Gemini / Compatible HTTP API)
  generateRequirementAi: (payload: GenerateRequirementRequest) =>
    request<GenerateRequirementResponse>('/ai/generate-requirement', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  splitRequirementAi: (payload: { project_id: string; requirement_id: string; prompt?: string }) =>
    request<Requirement[]>('/ai/split-requirement', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  generateTaskAi: (payload: GenerateTaskRequest) =>
    request<GenerateTaskResponse>('/ai/generate-task', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  generateTasksAi: (payload: { project_id: string; requirement_id: string; prompt?: string }) =>
    request<Task[]>('/ai/generate-tasks', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
};
