<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
      <div>
        <h1 class="text-2xl font-bold text-slate-100 flex items-center space-x-2">
          <span>📋</span>
          <span>需求看板 (Requirements)</span>
        </h1>
        <p class="text-sm text-slate-400 mt-1">
          定义业务规格、验收标准与核心功能点，为 Pi Agent 提供结构化研发上下文
        </p>
      </div>

      <div class="flex items-center space-x-2">
        <button
          @click="openAiModal"
          class="inline-flex items-center space-x-1.5 px-3.5 py-2 rounded-lg bg-gradient-to-r from-teal-600 to-emerald-600 hover:from-teal-500 hover:to-emerald-500 text-white text-sm font-medium transition-all shadow-md shadow-emerald-600/20"
        >
          <span>✨</span>
          <span>AI 智能生成需求</span>
        </button>

        <button
          @click="openCreateModal"
          class="inline-flex items-center space-x-1.5 px-4 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white text-sm font-medium transition-colors shadow-lg shadow-emerald-600/20"
        >
          <span>+ 新建需求</span>
        </button>
      </div>
    </div>

    <!-- Filters -->
    <div class="bg-slate-900/60 border border-slate-800 p-4 rounded-xl flex flex-wrap items-center gap-4 text-xs">
      <div class="flex items-center space-x-2">
        <span class="text-slate-400">所属项目:</span>
        <select
          v-model="selectedProjectId"
          @change="fetchRequirements"
          class="bg-slate-950 border border-slate-800 text-slate-200 rounded-lg px-2.5 py-1.5 focus:outline-none focus:border-emerald-500"
        >
          <option value="">全部项目 (All)</option>
          <option v-for="p in appStore.projects" :key="p.id" :value="p.id">
            {{ p.name }}
          </option>
        </select>
      </div>

      <div class="flex items-center space-x-2">
        <span class="text-slate-400">优先级:</span>
        <select
          v-model="filterPriority"
          class="bg-slate-950 border border-slate-800 text-slate-200 rounded-lg px-2.5 py-1.5 focus:outline-none focus:border-emerald-500"
        >
          <option value="">全部优先级</option>
          <option value="high">高 (High)</option>
          <option value="medium">中 (Medium)</option>
          <option value="low">低 (Low)</option>
        </select>
      </div>

      <div class="flex items-center space-x-2">
        <span class="text-slate-400">状态:</span>
        <select
          v-model="filterStatus"
          class="bg-slate-950 border border-slate-800 text-slate-200 rounded-lg px-2.5 py-1.5 focus:outline-none focus:border-emerald-500"
        >
          <option value="">全部状态</option>
          <option value="pending">待处理 (Pending)</option>
          <option value="in_progress">进行中 (In Progress)</option>
          <option value="completed">已完成 (Completed)</option>
          <option value="cancelled">已取消 (Cancelled)</option>
        </select>
      </div>
    </div>

    <!-- List -->
    <div v-if="loading" class="text-center py-16 text-slate-400">
      <svg class="animate-spin h-6 w-6 text-emerald-400 mx-auto mb-2" viewBox="0 0 24 24" fill="none">
        <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
        <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
      </svg>
      <span>加载需求列表中...</span>
    </div>

    <div v-else-if="filteredRequirements.length === 0" class="text-center py-16 bg-slate-900/50 border border-slate-800 rounded-xl p-8">
      <span class="text-4xl block mb-3">📝</span>
      <h3 class="text-lg font-semibold text-slate-200">暂无需求数据</h3>
      <p class="text-slate-400 text-sm mt-1 mb-4">创建需求以组织开发与测试任务</p>
      <button @click="openCreateModal" class="px-4 py-2 rounded-lg bg-emerald-600 text-white text-sm">
        新建需求
      </button>
    </div>

    <div v-else class="space-y-4">
      <div
        v-for="req in filteredRequirements"
        :key="req.id"
        class="bg-slate-900 border border-slate-800 hover:border-slate-700/80 rounded-xl p-5 transition-all shadow-sm flex flex-col justify-between"
      >
        <div>
          <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 pb-3 border-b border-slate-800">
            <div class="flex items-center space-x-3">
              <span class="text-xl">📑</span>
              <div>
                <h3 class="text-base font-semibold text-slate-100 flex items-center space-x-2">
                  <span>{{ req.title }}</span>
                </h3>
                <span class="text-[11px] text-slate-500 font-mono">
                  ID: {{ req.id }} | 所属项目: {{ getProjectName(req.project_id) }}
                </span>
              </div>
            </div>

            <!-- Badges and Actions -->
            <div class="flex items-center space-x-2">
              <!-- Priority Badge -->
              <span
                class="px-2 py-0.5 rounded text-xs font-medium"
                :class="{
                  'bg-red-500/10 text-red-400 border border-red-500/20': req.priority === 'high',
                  'bg-amber-500/10 text-amber-400 border border-amber-500/20': req.priority === 'medium',
                  'bg-blue-500/10 text-blue-400 border border-blue-500/20': req.priority === 'low',
                }"
              >
                {{ formatPriority(req.priority) }}
              </span>

              <!-- Status Badge -->
              <span
                class="px-2 py-0.5 rounded text-xs font-medium"
                :class="{
                  'bg-slate-800 text-slate-400 border border-slate-700': req.status === 'pending',
                  'bg-amber-500/10 text-amber-400 border border-amber-500/20': req.status === 'in_progress',
                  'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20': req.status === 'completed',
                  'bg-slate-800 text-slate-500': req.status === 'cancelled',
                }"
              >
                {{ formatStatus(req.status) }}
              </span>

              <div class="flex items-center space-x-1 pl-2">
                <button
                  @click="openReqPrompts(req)"
                  class="p-1.5 rounded-lg text-slate-400 hover:text-emerald-400 hover:bg-slate-800"
                  title="管理需求级提示词"
                >
                  📝
                </button>
                <button
                  @click="openAiTaskModal(req)"
                  class="p-1.5 rounded-lg text-slate-400 hover:text-teal-400 hover:bg-slate-800"
                  title="AI 拆解为任务"
                >
                  ✨
                </button>
                <button
                  @click="openEditModal(req)"
                  class="p-1.5 rounded-lg text-slate-400 hover:text-slate-200 hover:bg-slate-800"
                  title="编辑"
                >
                  ✏️
                </button>
                <button
                  @click="deleteRequirement(req.id)"
                  class="p-1.5 rounded-lg text-slate-400 hover:text-red-400 hover:bg-slate-800"
                  title="删除"
                >
                  🗑️
                </button>
              </div>
            </div>
          </div>

          <!-- Content Body -->
          <div class="mt-3 text-slate-300 text-xs leading-relaxed whitespace-pre-wrap bg-slate-950/60 p-3.5 rounded-lg border border-slate-800/80 font-mono">
            {{ req.content }}
          </div>
        </div>

        <div class="mt-4 pt-3 border-t border-slate-800/80 flex items-center justify-between text-xs text-slate-400">
          <span>创建时间: {{ formatDate(req.created_at) }}</span>
          <router-link
            :to="`/tasks?requirement_id=${req.id}`"
            class="text-emerald-400 hover:text-emerald-300 font-medium flex items-center space-x-1"
          >
            <span>查看关联任务 ➔</span>
          </router-link>
        </div>
      </div>
    </div>

    <!-- Create / Edit Modal -->
    <div v-if="showModal" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/80 backdrop-blur-sm">
      <div class="bg-slate-900 border border-slate-800 rounded-xl shadow-2xl max-w-xl w-full overflow-hidden">
        <div class="px-6 py-4 border-b border-slate-800 flex items-center justify-between">
          <h3 class="text-base font-semibold text-slate-100">
            {{ isEditing ? '编辑需求' : '新建需求' }}
          </h3>
          <button @click="closeModal" class="text-slate-400 hover:text-slate-200">✕</button>
        </div>

        <form @submit.prevent="saveRequirement" class="p-6 space-y-4 text-sm">
          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">所属项目 *</label>
            <select
              v-model="formData.project_id"
              required
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            >
              <option v-for="p in appStore.projects" :key="p.id" :value="p.id">
                {{ p.name }}
              </option>
            </select>
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">需求标题 *</label>
            <input
              v-model="formData.title"
              required
              placeholder="例如：实现 Pi Coding Agent RPC 协议交互与事件流"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div class="grid grid-cols-2 gap-4">
            <div>
              <label class="block text-xs font-medium text-slate-300 mb-1">优先级</label>
              <select
                v-model="formData.priority"
                class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
              >
                <option value="high">高 (High)</option>
                <option value="medium">中 (Medium)</option>
                <option value="low">低 (Low)</option>
              </select>
            </div>

            <div>
              <label class="block text-xs font-medium text-slate-300 mb-1">状态</label>
              <select
                v-model="formData.status"
                class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
              >
                <option value="pending">待处理 (Pending)</option>
                <option value="in_progress">进行中 (In Progress)</option>
                <option value="completed">已完成 (Completed)</option>
                <option value="cancelled">已取消 (Cancelled)</option>
              </select>
            </div>
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">需求详情与验收标准 *</label>
            <textarea
              v-model="formData.content"
              required
              rows="5"
              placeholder="列出功能要求、技术规范、验收准则（此内容将作为 Stage 3 需求上下文组装入 Agent 提示词）..."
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
              {{ saving ? '保存中...' : '保存需求' }}
            </button>
          </div>
        </form>
      </div>
    </div>

    <!-- Prompt Manager Modal -->
    <PromptManagerModal
      :is-open="showPromptManager"
      owner-type="requirement"
      :owner-id="selectedReqId || ''"
      :owner-title="selectedReqTitle || ''"
      @close="showPromptManager = false"
    />

    <!-- AI Generate Modal -->
    <AiGenerateModal
      :is-open="showAiModal"
      :mode="aiModalMode"
      :initial-project-id="selectedProjectId || (appStore.currentProject?.id || (appStore.projects[0]?.id || ''))"
      :initial-requirement-id="aiSelectedRequirementId"
      @close="showAiModal = false"
      @created="fetchRequirements"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import { api } from '../api/client';
import AiGenerateModal from '../components/AiGenerateModal.vue';
import PromptManagerModal from '../components/PromptManagerModal.vue';
import { useAppStore } from '../stores/app';
import type { Requirement } from '../types';

const route = useRoute();
const appStore = useAppStore();

const requirements = ref<Requirement[]>([]);
const loading = ref(false);
const saving = ref(false);

const selectedProjectId = ref<string>('');
const filterPriority = ref<string>('');
const filterStatus = ref<string>('');

const showModal = ref(false);
const isEditing = ref(false);
const editingId = ref<string | null>(null);

const showPromptManager = ref(false);
const selectedReqId = ref<string | null>(null);
const selectedReqTitle = ref<string | null>(null);

const showAiModal = ref(false);
const aiModalMode = ref<'requirement' | 'task'>('requirement');
const aiSelectedRequirementId = ref<string | undefined>(undefined);

const formData = reactive({
  project_id: '',
  title: '',
  content: '',
  priority: 'high',
  status: 'pending',
});

onMounted(async () => {
  await appStore.fetchProjects();
  if (route.query.project_id) {
    selectedProjectId.value = route.query.project_id as string;
  } else if (appStore.currentProject) {
    selectedProjectId.value = appStore.currentProject.id;
  }
  await fetchRequirements();
});

watch(
  () => route.query.project_id,
  (pid) => {
    if (pid) {
      selectedProjectId.value = pid as string;
      fetchRequirements();
    }
  }
);

async function fetchRequirements() {
  loading.value = true;
  try {
    requirements.value = await api.listRequirements(selectedProjectId.value || undefined);
  } catch (err: any) {
    console.error('获取需求列表失败:', err);
  } finally {
    loading.value = false;
  }
}

const filteredRequirements = computed(() => {
  return requirements.value.filter((r) => {
    if (filterPriority.value && r.priority !== filterPriority.value) return false;
    if (filterStatus.value && r.status !== filterStatus.value) return false;
    return true;
  });
});

function getProjectName(projectId: string) {
  const p = appStore.projects.find((proj) => proj.id === projectId);
  return p ? p.name : projectId;
}

function formatPriority(p: string) {
  switch (p) {
    case 'high':
      return '高优先级';
    case 'medium':
      return '中优先级';
    case 'low':
      return '低优先级';
    default:
      return p;
  }
}

function formatStatus(s: string) {
  switch (s) {
    case 'pending':
      return '待处理';
    case 'in_progress':
      return '进行中';
    case 'completed':
      return '已完成';
    case 'cancelled':
      return '已取消';
    default:
      return s;
  }
}

function formatDate(iso: string) {
  if (!iso) return '';
  return new Date(iso).toLocaleString();
}

function openCreateModal() {
  isEditing.value = false;
  editingId.value = null;
  formData.project_id = selectedProjectId.value || (appStore.currentProject?.id || (appStore.projects[0]?.id || ''));
  formData.title = '';
  formData.content = '';
  formData.priority = 'high';
  formData.status = 'pending';
  showModal.value = true;
}

function openEditModal(req: Requirement) {
  isEditing.value = true;
  editingId.value = req.id;
  formData.project_id = req.project_id;
  formData.title = req.title;
  formData.content = req.content;
  formData.priority = req.priority;
  formData.status = req.status;
  showModal.value = true;
}

function closeModal() {
  showModal.value = false;
}

function openReqPrompts(req: Requirement) {
  selectedReqId.value = req.id;
  selectedReqTitle.value = req.title;
  showPromptManager.value = true;
}

function openAiModal() {
  aiModalMode.value = 'requirement';
  aiSelectedRequirementId.value = undefined;
  showAiModal.value = true;
}

function openAiTaskModal(req: Requirement) {
  aiModalMode.value = 'task';
  aiSelectedRequirementId.value = req.id;
  showAiModal.value = true;
}

async function saveRequirement() {
  saving.value = true;
  try {
    if (isEditing.value && editingId.value) {
      await api.updateRequirement(editingId.value, {
        title: formData.title,
        content: formData.content,
        priority: formData.priority,
        status: formData.status,
      });
    } else {
      await api.createRequirement(formData);
    }
    await fetchRequirements();
    closeModal();
  } catch (err: any) {
    alert('保存需求失败: ' + (err.message || err));
  } finally {
    saving.value = false;
  }
}

async function deleteRequirement(id: string) {
  if (!confirm('确定要删除该需求吗？')) return;
  try {
    await api.deleteRequirement(id);
    await fetchRequirements();
  } catch (err: any) {
    alert('删除失败: ' + (err.message || err));
  }
}
</script>
