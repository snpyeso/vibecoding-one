<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
      <div>
        <h1 class="text-2xl font-bold text-slate-100 flex items-center space-x-2">
          <span>🚀</span>
          <span>项目管理 (Projects)</span>
        </h1>
        <p class="text-sm text-slate-400 mt-1">
          管理 Git 仓库地址、工作目录、分支与工作流上下文
        </p>
      </div>

      <button
        @click="openCreateModal"
        class="inline-flex items-center space-x-1.5 px-4 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white text-sm font-medium transition-colors shadow-lg shadow-emerald-600/20"
      >
        <span>+ 新建项目</span>
      </button>
    </div>

    <!-- Project List -->
    <div v-if="appStore.loading" class="text-center py-16 text-slate-400">
      <svg class="animate-spin h-6 w-6 text-emerald-400 mx-auto mb-2" viewBox="0 0 24 24" fill="none">
        <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
        <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
      </svg>
      <span>加载项目列表中...</span>
    </div>

    <div v-else-if="appStore.projects.length === 0" class="text-center py-16 bg-slate-900/50 border border-slate-800 rounded-xl p-8">
      <span class="text-4xl block mb-3">📂</span>
      <h3 class="text-lg font-semibold text-slate-200">暂无项目</h3>
      <p class="text-slate-400 text-sm mt-1 mb-4">点击上方按钮创建您的第一个研发项目</p>
      <button @click="openCreateModal" class="px-4 py-2 rounded-lg bg-emerald-600 text-white text-sm">
        立即创建
      </button>
    </div>

    <div v-else class="grid grid-cols-1 md:grid-cols-2 gap-5">
      <div
        v-for="proj in appStore.projects"
        :key="proj.id"
        class="bg-slate-900 border rounded-xl p-5 transition-all flex flex-col justify-between"
        :class="[
          appStore.currentProject?.id === proj.id
            ? 'border-emerald-500/50 shadow-lg shadow-emerald-500/5 bg-slate-900/90'
            : 'border-slate-800 hover:border-slate-700'
        ]"
      >
        <div>
          <div class="flex items-start justify-between">
            <div class="flex items-center space-x-2">
              <span class="text-2xl">📦</span>
              <div>
                <h3 class="text-base font-semibold text-slate-100 flex items-center space-x-2">
                  <span>{{ proj.name }}</span>
                  <span
                    v-if="appStore.currentProject?.id === proj.id"
                    class="px-2 py-0.5 rounded-full text-[10px] bg-emerald-500/20 text-emerald-400 font-medium border border-emerald-500/30"
                  >
                    当前激活
                  </span>
                </h3>
                <span class="text-xs text-slate-500 font-mono">ID: {{ proj.id }}</span>
              </div>
            </div>

            <!-- Actions -->
            <div class="flex items-center space-x-1">
              <button
                @click="openProjectPrompts(proj)"
                class="p-1.5 rounded-lg text-slate-400 hover:text-emerald-400 hover:bg-slate-800 transition-colors"
                title="管理项目级提示词"
              >
                📝
              </button>
              <button
                @click="openGitModal(proj.id)"
                class="p-1.5 rounded-lg text-slate-400 hover:text-emerald-400 hover:bg-slate-800 transition-colors"
                title="查看 Git 状态"
              >
                🌿
              </button>
              <button
                @click="openEditModal(proj)"
                class="p-1.5 rounded-lg text-slate-400 hover:text-slate-200 hover:bg-slate-800 transition-colors"
                title="编辑"
              >
                ✏️
              </button>
              <button
                @click="deleteProject(proj.id)"
                class="p-1.5 rounded-lg text-slate-400 hover:text-red-400 hover:bg-slate-800 transition-colors"
                title="删除"
              >
                🗑️
              </button>
            </div>
          </div>

          <p class="text-slate-300 text-xs mt-3 leading-relaxed line-clamp-2">
            {{ proj.description || '暂无项目描述' }}
          </p>

          <!-- Git URL and Directory -->
          <div class="mt-4 space-y-2 bg-slate-950/70 p-3 rounded-lg border border-slate-800/80 font-mono text-xs">
            <div class="flex items-center space-x-2 truncate">
              <span class="text-slate-500">Git:</span>
              <span class="text-emerald-400 truncate" :title="proj.git_url">{{ proj.git_url }}</span>
            </div>
            <div class="flex items-center space-x-2 truncate">
              <span class="text-slate-500">目录:</span>
              <span class="text-slate-300 truncate" :title="proj.working_dir">{{ proj.working_dir }}</span>
            </div>
            <div class="flex items-center space-x-2">
              <span class="text-slate-500">分支:</span>
              <span class="px-1.5 py-0.5 rounded bg-slate-800 text-slate-200 text-[11px]">{{ proj.branch }}</span>
            </div>
          </div>
        </div>

        <div class="mt-4 pt-3 border-t border-slate-800 flex items-center justify-between text-xs">
          <button
            v-if="appStore.currentProject?.id !== proj.id"
            @click="appStore.setCurrentProject(proj)"
            class="text-emerald-400 hover:text-emerald-300 font-medium transition-colors"
          >
            切换为当前项目 ➔
          </button>
          <span v-else class="text-slate-500 text-[11px]">
            已处于工作上下文
          </span>

          <div class="flex items-center space-x-2">
            <router-link :to="`/requirements?project_id=${proj.id}`" class="text-slate-400 hover:text-slate-200">
              需求列表
            </router-link>
            <span class="text-slate-600">|</span>
            <router-link :to="`/tasks?project_id=${proj.id}`" class="text-slate-400 hover:text-slate-200">
              任务列表
            </router-link>
          </div>
        </div>
      </div>
    </div>

    <!-- Create / Edit Modal -->
    <div v-if="showModal" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/80 backdrop-blur-sm">
      <div class="bg-slate-900 border border-slate-800 rounded-xl shadow-2xl max-w-lg w-full overflow-hidden">
        <div class="px-6 py-4 border-b border-slate-800 flex items-center justify-between">
          <h3 class="text-base font-semibold text-slate-100">
            {{ isEditing ? '编辑项目' : '新建项目' }}
          </h3>
          <button @click="closeModal" class="text-slate-400 hover:text-slate-200">✕</button>
        </div>

        <form @submit.prevent="saveProject" class="p-6 space-y-4 text-sm">
          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">项目名称 *</label>
            <input
              v-model="formData.name"
              required
              placeholder="例如：DevForge 智能研发平台"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">Git 仓库地址 *</label>
            <input
              v-model="formData.git_url"
              required
              placeholder="https://github.com/snpyeso/vibecoding-one.git"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono text-xs focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">本地工作目录 (Working Directory)</label>
            <input
              v-model="formData.working_dir"
              placeholder="/workspace/vibecoding-one"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono text-xs focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">默认分支 (Default Branch)</label>
            <input
              v-model="formData.branch"
              placeholder="main"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-xs font-medium text-slate-300 mb-1">项目描述</label>
            <textarea
              v-model="formData.description"
              rows="3"
              placeholder="简述项目目标、技术栈与架构定位..."
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 resize-none focus:outline-none focus:border-emerald-500"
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
              {{ saving ? '保存中...' : '保存项目' }}
            </button>
          </div>
        </form>
      </div>
    </div>

    <!-- Git Status Modal -->
    <GitStatusModal
      :is-open="showGitModal"
      :project-id="selectedGitProjectId"
      @close="showGitModal = false"
    />

    <!-- Prompt Manager Modal -->
    <PromptManagerModal
      :is-open="showPromptManager"
      owner-type="project"
      :owner-id="selectedProjectId || ''"
      :owner-title="selectedProjectName || ''"
      @close="showPromptManager = false"
    />
  </div>
</template>

<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue';
import { api } from '../api/client';
import GitStatusModal from '../components/GitStatusModal.vue';
import PromptManagerModal from '../components/PromptManagerModal.vue';
import { useAppStore } from '../stores/app';
import type { Project } from '../types';

const appStore = useAppStore();

const showModal = ref(false);
const isEditing = ref(false);
const editingId = ref<string | null>(null);
const saving = ref(false);

const showGitModal = ref(false);
const selectedGitProjectId = ref<string | undefined>(undefined);

const showPromptManager = ref(false);
const selectedProjectId = ref<string | null>(null);
const selectedProjectName = ref<string | null>(null);

const formData = reactive({
  name: '',
  description: '',
  git_url: '',
  working_dir: '/workspace/vibecoding-one',
  branch: 'main',
});

onMounted(() => {
  appStore.fetchProjects();
});

function openCreateModal() {
  isEditing.value = false;
  editingId.value = null;
  formData.name = '';
  formData.description = '';
  formData.git_url = 'https://github.com/snpyeso/vibecoding-one.git';
  formData.working_dir = '/workspace/vibecoding-one';
  formData.branch = 'main';
  showModal.value = true;
}

function openEditModal(proj: Project) {
  isEditing.value = true;
  editingId.value = proj.id;
  formData.name = proj.name;
  formData.description = proj.description;
  formData.git_url = proj.git_url;
  formData.working_dir = proj.working_dir;
  formData.branch = proj.branch;
  showModal.value = true;
}

function closeModal() {
  showModal.value = false;
}

function openGitModal(projectId: string) {
  selectedGitProjectId.value = projectId;
  showGitModal.value = true;
}

function openProjectPrompts(proj: Project) {
  selectedProjectId.value = proj.id;
  selectedProjectName.value = proj.name;
  showPromptManager.value = true;
}

async function saveProject() {
  saving.value = true;
  try {
    if (isEditing.value && editingId.value) {
      await api.updateProject(editingId.value, formData);
    } else {
      await api.createProject(formData);
    }
    await appStore.fetchProjects();
    closeModal();
  } catch (err: any) {
    alert('保存项目失败: ' + (err.message || err));
  } finally {
    saving.value = false;
  }
}

async function deleteProject(id: string) {
  if (!confirm('确定要删除该项目吗？关联的需求和任务也会被删除。')) return;
  try {
    await api.deleteProject(id);
    await appStore.fetchProjects();
  } catch (err: any) {
    alert('删除失败: ' + (err.message || err));
  }
}
</script>
