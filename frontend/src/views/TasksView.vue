<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
      <div>
        <h1 class="text-2xl font-bold text-slate-100 flex items-center space-x-2">
          <span>⚡</span>
          <span>任务工作台 (Tasks & Runner)</span>
        </h1>
        <p class="text-sm text-slate-400 mt-1">
          基于 Pi Coding Agent (pi --mode rpc) 执行研发与测试任务，调用 read/write/edit/bash 工具链
        </p>
      </div>

      <div class="flex items-center space-x-2">
        <button
          @click="openAiModal"
          class="inline-flex items-center space-x-1.5 px-3.5 py-2 rounded-lg bg-gradient-to-r from-teal-600 to-emerald-600 hover:from-teal-500 hover:to-emerald-500 text-white text-sm font-medium transition-all shadow-md shadow-emerald-600/20"
        >
          <span>✨</span>
          <span>AI 智能拆解任务</span>
        </button>

        <button
          @click="openCreateModal"
          class="inline-flex items-center space-x-1.5 px-4 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white text-sm font-medium transition-colors shadow-lg shadow-emerald-600/20"
        >
          <span>+ 新建任务</span>
        </button>
      </div>
    </div>

    <!-- Filters -->
    <div class="bg-slate-900/60 border border-slate-800 p-4 rounded-xl flex flex-wrap items-center gap-4 text-xs">
      <div class="flex items-center space-x-2">
        <span class="text-slate-400">所属项目:</span>
        <select
          v-model="selectedProjectId"
          @change="fetchTasks"
          class="bg-slate-950 border border-slate-800 text-slate-200 rounded-lg px-2.5 py-1.5 focus:outline-none focus:border-emerald-500"
        >
          <option value="">全部项目 (All)</option>
          <option v-for="p in appStore.projects" :key="p.id" :value="p.id">
            {{ p.name }}
          </option>
        </select>
      </div>

      <div class="flex items-center space-x-2">
        <span class="text-slate-400">任务类型:</span>
        <select
          v-model="filterType"
          class="bg-slate-950 border border-slate-800 text-slate-200 rounded-lg px-2.5 py-1.5 focus:outline-none focus:border-emerald-500"
        >
          <option value="">全部类型</option>
          <option value="develop">💻 研发 (Develop)</option>
          <option value="test">🧪 测试 (Test)</option>
        </select>
      </div>

      <div class="flex items-center space-x-2">
        <span class="text-slate-400">状态:</span>
        <select
          v-model="filterStatus"
          class="bg-slate-950 border border-slate-800 text-slate-200 rounded-lg px-2.5 py-1.5 focus:outline-none focus:border-emerald-500"
        >
          <option value="">全部状态</option>
          <option value="pending">待执行 (Pending)</option>
          <option value="running">运行中 (Running)</option>
          <option value="success">执行成功 (Success)</option>
          <option value="failed">执行失败 (Failed)</option>
          <option value="cancelled">已取消 (Cancelled)</option>
        </select>
      </div>
    </div>

    <!-- Task List -->
    <div v-if="loading" class="text-center py-16 text-slate-400">
      <svg class="animate-spin h-6 w-6 text-emerald-400 mx-auto mb-2" viewBox="0 0 24 24" fill="none">
        <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
        <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
      </svg>
      <span>加载任务列表中...</span>
    </div>

    <div v-else-if="filteredTasks.length === 0" class="text-center py-16 bg-slate-900/50 border border-slate-800 rounded-xl p-8">
      <span class="text-4xl block mb-3">🛠️</span>
      <h3 class="text-lg font-semibold text-slate-200">暂无任务</h3>
      <p class="text-slate-400 text-sm mt-1 mb-4">创建研发或测试任务并调用 Pi Agent 运行</p>
      <button @click="openCreateModal" class="px-4 py-2 rounded-lg bg-emerald-600 text-white text-sm">
        新建任务
      </button>
    </div>

    <div v-else class="space-y-4">
      <div
        v-for="task in filteredTasks"
        :key="task.id"
        class="bg-slate-900 border rounded-xl p-5 transition-all shadow-sm flex flex-col justify-between"
        :class="[
          task.status === 'running'
            ? 'border-amber-500/50 bg-slate-900/90 shadow-amber-500/5'
            : 'border-slate-800 hover:border-slate-700/80'
        ]"
      >
        <div>
          <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 pb-3 border-b border-slate-800">
            <div class="flex items-center space-x-3">
              <span class="text-2xl">
                {{ task.task_type === 'develop' ? '💻' : '🧪' }}
              </span>
              <div>
                <h3 class="text-base font-semibold text-slate-100 flex items-center space-x-2">
                  <span>{{ task.title }}</span>
                  <span
                    class="px-2 py-0.5 rounded text-[10px] font-mono font-medium uppercase"
                    :class="task.task_type === 'develop' ? 'bg-blue-500/10 text-blue-400 border border-blue-500/20' : 'bg-purple-500/10 text-purple-400 border border-purple-500/20'"
                  >
                    {{ task.task_type === 'develop' ? '研发任务 (Develop)' : '测试任务 (Test)' }}
                  </span>
                </h3>
                <span class="text-[11px] text-slate-500 font-mono">
                  ID: {{ task.id }} | 项目: {{ getProjectName(task.project_id) }}
                </span>
              </div>
            </div>

            <!-- Badges and Top Actions -->
            <div class="flex items-center space-x-3">
              <span
                class="px-2.5 py-1 rounded-full text-xs font-medium"
                :class="{
                  'bg-slate-800 text-slate-400 border border-slate-700': task.status === 'pending',
                  'bg-amber-500/10 text-amber-400 border border-amber-500/20 animate-pulse': task.status === 'running',
                  'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20': task.status === 'success',
                  'bg-red-500/10 text-red-400 border border-red-500/20': task.status === 'failed',
                  'bg-slate-800 text-slate-500': task.status === 'cancelled',
                }"
              >
                {{ formatStatus(task.status) }}
              </span>

              <div class="flex items-center space-x-1">
                <button
                  @click="openTaskPrompts(task)"
                  class="p-1.5 rounded-lg text-slate-400 hover:text-emerald-400 hover:bg-slate-800"
                  title="管理任务级提示词"
                >
                  📝
                </button>
                <button
                  @click="openEditModal(task)"
                  class="p-1.5 rounded-lg text-slate-400 hover:text-slate-200 hover:bg-slate-800"
                  title="编辑"
                >
                  ✏️
                </button>
                <button
                  @click="deleteTask(task.id)"
                  class="p-1.5 rounded-lg text-slate-400 hover:text-red-400 hover:bg-slate-800"
                  title="删除"
                >
                  🗑️
                </button>
              </div>
            </div>
          </div>

          <!-- Description & User Input Preview -->
          <div class="mt-3 space-y-2 text-xs">
            <div class="text-slate-300 leading-relaxed bg-slate-950/60 p-3 rounded-lg border border-slate-800/80">
              <span class="text-slate-500 block mb-1 font-semibold text-[11px]">任务目标说明 (Task Description):</span>
              {{ task.description }}
            </div>

            <div v-if="task.user_input" class="text-slate-400 leading-relaxed bg-slate-950/40 p-2.5 rounded-lg border border-slate-800/50">
              <span class="text-emerald-400 block mb-0.5 font-semibold text-[10px]">附加输入 (Stage 1 User Input):</span>
              {{ task.user_input }}
            </div>
          </div>
        </div>

        <!-- Footer Action Buttons -->
        <div class="mt-4 pt-3 border-t border-slate-800 flex flex-wrap items-center justify-between gap-3 text-xs">
          <div class="flex items-center space-x-2">
            <button
              @click="openPromptModal(task)"
              class="px-3 py-1.5 rounded-lg bg-slate-800 hover:bg-slate-700/80 text-slate-200 border border-slate-700 transition-colors flex items-center space-x-1"
            >
              <span>🔍</span>
              <span>查看/持久化提示词 (Prompt)</span>
            </button>
            <button
              @click="viewExecutionLogs(task)"
              class="px-3 py-1.5 rounded-lg bg-slate-800/60 hover:bg-slate-800 text-slate-300 border border-slate-700/60 transition-colors flex items-center space-x-1"
            >
              <span>📜</span>
              <span>执行历史与日志</span>
            </button>
          </div>

          <div class="flex items-center space-x-2">
            <button
              v-if="task.status === 'running'"
              @click="abortTask(task.id)"
              class="px-4 py-1.5 rounded-lg bg-red-600/20 text-red-400 hover:bg-red-600/30 border border-red-500/30 transition-colors font-medium flex items-center space-x-1"
            >
              <span>⏹</span>
              <span>终止执行</span>
            </button>

            <button
              v-else
              @click="runTaskWithPi(task)"
              class="px-4 py-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white font-medium shadow-md shadow-emerald-600/20 transition-colors flex items-center space-x-1"
            >
              <span>⚡</span>
              <span>运行 Pi Agent</span>
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- Create / Edit Modal -->
    <div v-if="showModal" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/80 backdrop-blur-sm">
      <div class="bg-slate-900 border border-slate-800 rounded-xl shadow-2xl max-w-xl w-full overflow-hidden">
        <div class="px-6 py-4 border-b border-slate-800 flex items-center justify-between">
          <h3 class="text-base font-semibold text-slate-100">
            {{ isEditing ? '编辑任务' : '新建任务' }}
          </h3>
          <button @click="closeModal" class="text-slate-400 hover:text-slate-200">✕</button>
        </div>

        <form @submit.prevent="saveTask" class="p-6 space-y-4 text-sm">
          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">所属项目 *</label>
            <select
              v-model="formData.project_id"
              required
              @change="onProjectChange"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            >
              <option v-for="p in appStore.projects" :key="p.id" :value="p.id">
                {{ p.name }}
              </option>
            </select>
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">关联需求 (可选)</label>
            <select
              v-model="formData.requirement_id"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            >
              <option value="">独立任务 (不关联特定需求)</option>
              <option v-for="r in availableRequirements" :key="r.id" :value="r.id">
                {{ r.title }} ({{ formatPriority(r.priority) }})
              </option>
            </select>
          </div>

          <div class="grid grid-cols-2 gap-4">
            <div>
              <label class="block text-xs font-medium text-slate-300 mb-1">任务类型 *</label>
              <select
                v-model="formData.task_type"
                class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
              >
                <option value="develop">💻 研发 (Develop - 编码与功能构建)</option>
                <option value="test">🧪 测试 (Test - 单元/集成测试与断言)</option>
              </select>
            </div>

            <div>
              <label class="block text-xs font-medium text-slate-300 mb-1">任务状态</label>
              <select
                v-model="formData.status"
                class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
              >
                <option value="pending">待执行 (Pending)</option>
                <option value="running">运行中 (Running)</option>
                <option value="success">执行成功 (Success)</option>
                <option value="failed">执行失败 (Failed)</option>
                <option value="cancelled">已取消 (Cancelled)</option>
              </select>
            </div>
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">任务标题 *</label>
            <input
              v-model="formData.title"
              required
              placeholder="例如：编写 Pi RPC 协议处理器与工具流解析"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">任务目标说明 *</label>
            <textarea
              v-model="formData.description"
              required
              rows="3"
              placeholder="详细描述任务目标与实现路径（作为 Stage 2 任务上下文组装入提示词）..."
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono text-xs resize-none focus:outline-none focus:border-emerald-500"
            ></textarea>
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">附加输入 (Stage 1 User Input - 可选)</label>
            <textarea
              v-model="formData.user_input"
              rows="2"
              placeholder="附加特定技术栈要求、参数或执行限制（作为 Stage 1 附加输入组装入提示词）..."
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono text-xs resize-none focus:outline-none focus:border-emerald-500"
            ></textarea>
          </div>

          <div class="pt-2 flex justify-end space-x-3">
            <button
              type="button"
              @click="closeModal"
              class="px-4 py-2 rounded-lg text-slate-400 hover:bg-slate-800 text-xs"
            >
              取消
            </button>
            <button
              type="submit"
              :disabled="saving"
              class="px-4 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white font-medium text-xs transition-colors disabled:opacity-50"
            >
              {{ saving ? '保存中...' : '保存任务' }}
            </button>
          </div>
        </form>
      </div>
    </div>

    <!-- Modals -->
    <PromptModal
      :is-open="showPromptModal"
      :task="selectedTask"
      @close="showPromptModal = false"
      @updated="fetchTasks"
    />

    <TaskExecutionModal
      :is-open="showExecutionModal"
      :task="selectedTask"
      :execution-id="selectedExecutionId"
      @close="showExecutionModal = false"
      @task-finished="fetchTasks"
    />

    <!-- Prompt Manager Modal -->
    <PromptManagerModal
      :is-open="showPromptManager"
      owner-type="task"
      :owner-id="selectedPromptTaskId || ''"
      :owner-title="selectedPromptTaskTitle || ''"
      @close="showPromptManager = false"
      @updated="fetchTasks"
    />

    <!-- AI Generate Modal -->
    <AiGenerateModal
      :is-open="showAiModal"
      mode="task"
      :initial-project-id="selectedProjectId || (appStore.currentProject?.id || (appStore.projects[0]?.id || ''))"
      :initial-requirement-id="selectedRequirementId"
      @close="showAiModal = false"
      @created="fetchTasks"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import { api } from '../api/client';
import AiGenerateModal from '../components/AiGenerateModal.vue';
import PromptManagerModal from '../components/PromptManagerModal.vue';
import PromptModal from '../components/PromptModal.vue';
import TaskExecutionModal from '../components/TaskExecutionModal.vue';
import { useAppStore } from '../stores/app';
import type { Requirement, Task } from '../types';

const route = useRoute();
const appStore = useAppStore();

const tasks = ref<Task[]>([]);
const requirements = ref<Requirement[]>([]);
const loading = ref(false);
const saving = ref(false);

const selectedProjectId = ref<string>('');
const selectedRequirementId = ref<string>('');
const filterType = ref<string>('');
const filterStatus = ref<string>('');

const showModal = ref(false);
const isEditing = ref(false);
const editingId = ref<string | null>(null);

const showPromptModal = ref(false);
const showExecutionModal = ref(false);
const selectedTask = ref<Task | null>(null);
const selectedExecutionId = ref<string | null>(null);

const showPromptManager = ref(false);
const selectedPromptTaskId = ref<string | null>(null);
const selectedPromptTaskTitle = ref<string | null>(null);

const showAiModal = ref(false);

const formData = reactive({
  project_id: '',
  requirement_id: '',
  title: '',
  task_type: 'develop',
  description: '',
  user_input: '',
  status: 'pending',
});

onMounted(async () => {
  await appStore.fetchProjects();
  if (route.query.project_id) {
    selectedProjectId.value = route.query.project_id as string;
  } else if (appStore.currentProject) {
    selectedProjectId.value = appStore.currentProject.id;
  }
  if (route.query.requirement_id) {
    selectedRequirementId.value = route.query.requirement_id as string;
  }

  await loadRequirements();
  await fetchTasks();
});

watch(
  () => route.query.requirement_id,
  (rid) => {
    if (rid) {
      selectedRequirementId.value = rid as string;
      fetchTasks();
    }
  }
);

async function loadRequirements() {
  try {
    requirements.value = await api.listRequirements(selectedProjectId.value || undefined);
  } catch (err) {
    console.error('Failed to load requirements:', err);
  }
}

async function fetchTasks() {
  loading.value = true;
  try {
    tasks.value = await api.listTasks(
      selectedProjectId.value || undefined,
      selectedRequirementId.value || undefined
    );
  } catch (err: any) {
    console.error('获取任务列表失败:', err);
  } finally {
    loading.value = false;
  }
}

const availableRequirements = computed(() => {
  if (!formData.project_id) return requirements.value;
  return requirements.value.filter((r) => r.project_id === formData.project_id);
});

const filteredTasks = computed(() => {
  return tasks.value.filter((t) => {
    if (filterType.value && t.task_type !== filterType.value) return false;
    if (filterStatus.value && t.status !== filterStatus.value) return false;
    return true;
  });
});

function onProjectChange() {
  formData.requirement_id = '';
}

function getProjectName(projectId: string) {
  const p = appStore.projects.find((proj) => proj.id === projectId);
  return p ? p.name : projectId;
}

function formatStatus(s: string) {
  switch (s) {
    case 'pending':
      return '待执行';
    case 'running':
      return '运行中...';
    case 'success':
      return '执行成功';
    case 'failed':
      return '执行失败';
    case 'cancelled':
      return '已取消';
    default:
      return s;
  }
}

function formatPriority(p: string) {
  switch (p) {
    case 'high':
      return '高';
    case 'medium':
      return '中';
    case 'low':
      return '低';
    default:
      return p;
  }
}

function openCreateModal() {
  isEditing.value = false;
  editingId.value = null;
  formData.project_id = selectedProjectId.value || (appStore.currentProject?.id || (appStore.projects[0]?.id || ''));
  formData.requirement_id = selectedRequirementId.value || '';
  formData.title = '';
  formData.task_type = 'develop';
  formData.description = '';
  formData.user_input = '';
  formData.status = 'pending';
  showModal.value = true;
}

function openEditModal(task: Task) {
  isEditing.value = true;
  editingId.value = task.id;
  formData.project_id = task.project_id;
  formData.requirement_id = task.requirement_id || '';
  formData.title = task.title;
  formData.task_type = task.task_type;
  formData.description = task.description;
  formData.user_input = task.user_input || '';
  formData.status = task.status;
  showModal.value = true;
}

function closeModal() {
  showModal.value = false;
}

async function saveTask() {
  saving.value = true;
  try {
    if (isEditing.value && editingId.value) {
      await api.updateTask(editingId.value, {
        requirement_id: formData.requirement_id || undefined,
        title: formData.title,
        task_type: formData.task_type,
        description: formData.description,
        user_input: formData.user_input || undefined,
        status: formData.status,
      });
    } else {
      await api.createTask({
        project_id: formData.project_id,
        requirement_id: formData.requirement_id || undefined,
        title: formData.title,
        task_type: formData.task_type,
        description: formData.description,
        user_input: formData.user_input || undefined,
      });
    }
    await fetchTasks();
    closeModal();
  } catch (err: any) {
    alert('保存任务失败: ' + (err.message || err));
  } finally {
    saving.value = false;
  }
}

async function deleteTask(id: string) {
  if (!confirm('确定要删除该任务吗？')) return;
  try {
    await api.deleteTask(id);
    await fetchTasks();
  } catch (err: any) {
    alert('删除失败: ' + (err.message || err));
  }
}

function openPromptModal(task: Task) {
  selectedTask.value = task;
  showPromptModal.value = true;
}

function openTaskPrompts(task: Task) {
  selectedPromptTaskId.value = task.id;
  selectedPromptTaskTitle.value = task.title;
  showPromptManager.value = true;
}

function openAiModal() {
  showAiModal.value = true;
}

async function runTaskWithPi(task: Task) {
  selectedTask.value = task;
  try {
    const res = await api.runTask(task.id);
    selectedExecutionId.value = res.execution_id;
    showExecutionModal.value = true;
    await fetchTasks();
  } catch (err: any) {
    alert('启动 Pi Agent 失败: ' + (err.message || err));
  }
}

async function viewExecutionLogs(task: Task) {
  selectedTask.value = task;
  try {
    const execs = await api.listTaskExecutions(task.id);
    if (execs.length > 0) {
      selectedExecutionId.value = execs[0].id;
    } else {
      selectedExecutionId.value = null;
    }
    showExecutionModal.value = true;
  } catch (err: any) {
    console.error('Failed to load executions:', err);
  }
}

async function abortTask(taskId: string) {
  try {
    await api.abortTask(taskId);
    await fetchTasks();
  } catch (err: any) {
    alert('取消失败: ' + (err.message || err));
  }
}
</script>
