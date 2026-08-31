import type {
  ComposePromptResponse,
  CreateProjectRequest,
  CreatePromptRequest,
  CreateRequirementRequest,
  CreateTaskRequest,
  GenerateRequirementRequest,
  GenerateRequirementResponse,
  GenerateTaskRequest,
  GenerateTaskResponse,
  GitStatusInfo,
  MaskedSettings,
  Project,
  Prompt,
  ReorderPromptsRequest,
  Requirement,
  Task,
  TaskExecution,
  TestConnectionRequest,
  TestConnectionResponse,
  UpdateProjectRequest,
  UpdatePromptRequest,
  UpdateRequirementRequest,
  UpdateSettingsRequest,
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
  getHealth: () => request<{ status: string; app: string; version: string; pi_agent: string }>('/health'),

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

  // Projects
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
  getProjectGitStatus: (id: string) => request<GitStatusInfo>(`/projects/${id}/git/status`),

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
  composePrompt: (taskId: string, userInput?: string, persist: boolean = true) =>
    request<ComposePromptResponse>(`/tasks/${taskId}/compose-prompt`, {
      method: 'POST',
      body: JSON.stringify({ user_input: userInput, persist }),
    }),
  runTask: (taskId: string, userInput?: string, provider?: string, model?: string) =>
    request<{ success: boolean; execution_id: string }>(`/tasks/${taskId}/run`, {
      method: 'POST',
      body: JSON.stringify({ user_input: userInput, provider, model }),
    }),
  abortTask: (taskId: string) =>
    request<{ success: boolean }>(`/tasks/${taskId}/abort`, {
      method: 'POST',
    }),
  listTaskExecutions: (taskId: string) => request<TaskExecution[]>(`/tasks/${taskId}/executions`),

  // Executions
  getExecution: (id: string) => request<TaskExecution>(`/executions/${id}`),
  subscribeExecutionEvents: (executionId: string, onEvent: (data: any) => void, onError?: (err: any) => void) => {
    const eventSource = new EventSource(`${API_BASE}/executions/${executionId}/events`);
    eventSource.onmessage = (e) => {
      try {
        const parsed = JSON.parse(e.data);
        onEvent(parsed);
      } catch (err) {
        console.error('Failed to parse SSE event:', err);
      }
    };
    if (onError) {
      eventSource.onerror = onError;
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
  generateTaskAi: (payload: GenerateTaskRequest) =>
    request<GenerateTaskResponse>('/ai/generate-task', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
};
