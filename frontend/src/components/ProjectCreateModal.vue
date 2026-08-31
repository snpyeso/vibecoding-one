<template>
  <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-ink-900/60 backdrop-blur-sm">
    <div class="bg-paper-50 ink-card-lg max-w-xl w-full p-6 text-ink-900 relative max-h-[90vh] overflow-y-auto">
      <button
        @click="close"
        class="absolute top-4 right-4 w-7 h-7 rounded-full ink-btn-sm bg-paper-100 flex items-center justify-center text-ink-700 hover:text-ink-900"
      >
        ✕
      </button>

      <div class="flex items-center space-x-3 mb-4 pb-2 border-b-2 border-ink-800">
        <div class="w-9 h-9 rounded-xl wash-indigo ink-card-sm flex items-center justify-center text-lg">
          📁
        </div>
        <div>
          <h3 class="text-base font-bold font-serif text-ink-900">
            {{ isEditMode ? '编辑项目与代码库配置' : '新建多代码库项目' }}
          </h3>
          <p class="text-xs text-ink-500 font-mono">
            支持 GitLab SSH (`git@gitlab.com:group/repo.git`) 与 HTTPS 多仓库协同
          </p>
        </div>
      </div>

      <div class="space-y-4 text-xs">
        <div>
          <label class="block font-bold text-ink-800 mb-1">项目名称 *</label>
          <input
            v-model="name"
            type="text"
            placeholder="例如：vibecoding one 智能研发工作台"
            class="w-full px-3 py-1.5 ink-input text-xs"
          />
        </div>

        <div>
          <label class="block font-bold text-ink-800 mb-1">项目愿景与描述</label>
          <textarea
            v-model="description"
            rows="3"
            placeholder="项目愿景与多端技术栈简述..."
            class="w-full p-2.5 ink-input text-xs resize-y min-h-[4rem]"
          ></textarea>
        </div>

        <!-- Multi-Git Repos Section -->
        <div class="p-3.5 rounded-xl bg-paper-100 ink-card-sm space-y-3">
          <div class="flex items-center justify-between border-b border-ink-300 pb-1.5">
            <span class="font-bold text-ink-800 flex items-center space-x-1.5">
              <span>🗂️</span>
              <span>多 Git 代码库配置 (GitLab SSH / HTTPS)</span>
            </span>
            <button
              type="button"
              @click="addRepoRow"
              class="px-2 py-0.5 ink-btn-sm wash-indigo-btn text-[11px] font-bold"
            >
              + 添加代码库
            </button>
          </div>

          <!-- Repo Row Items -->
          <div
            v-for="(repo, idx) in repos"
            :key="idx"
            class="p-3 rounded-lg bg-paper-50 ink-card-sm space-y-2 border border-ink-200"
          >
            <div class="flex items-center justify-between">
              <div class="flex items-center space-x-2">
                <span class="px-2 py-0.5 rounded wash-sage font-mono font-bold text-[10px]">
                  #{{ idx + 1 }}
                </span>
                <input
                  v-model="repo.label"
                  type="text"
                  placeholder="标签 (例如: frontend, backend)"
                  class="px-2 py-1 ink-input text-xs font-bold w-32"
                />
                <label class="flex items-center space-x-1 text-[11px] text-ink-600 cursor-pointer">
                  <input
                    type="radio"
                    :name="'default-repo'"
                    :checked="repo.is_default"
                    @change="setDefaultRepo(idx)"
                    class="accent-ink-800"
                  />
                  <span>默认</span>
                </label>
              </div>

              <button
                v-if="repos.length > 1"
                type="button"
                @click="removeRepoRow(idx)"
                class="text-wash-terracotta-text hover:text-ink-900 text-xs px-1.5 py-0.5"
                title="移除此仓库"
              >
                ✕ 删除
              </button>
            </div>

            <div class="space-y-1.5">
              <div>
                <input
                  v-model="repo.git_url"
                  type="text"
                  placeholder="GitLab SSH 仓库地址 (例如: git@gitlab.com:group/repo.git 或 https://...)"
                  class="w-full px-2 py-1 ink-input text-[11px] font-mono"
                />
              </div>
              <div class="grid grid-cols-3 gap-2">
                <div class="col-span-2">
                  <input
                    v-model="repo.local_dir"
                    type="text"
                    placeholder="宿主机本地工作目录 (/workspace/...)"
                    class="w-full px-2 py-1 ink-input text-[11px] font-mono"
                  />
                </div>
                <div>
                  <input
                    v-model="repo.branch"
                    type="text"
                    placeholder="分支 (main)"
                    class="w-full px-2 py-1 ink-input text-[11px] font-mono"
                  />
                </div>
              </div>
            </div>
          </div>

          <div class="flex items-center justify-between text-[11px] text-ink-500 font-serif pt-1">
            <span>* 支持 GitLab SSH 格式 (git@gitlab.com:org/repo.git) 与私有部署实例</span>
            <div class="space-x-1.5">
              <button
                type="button"
                @click="applyGitLabSshTemplate"
                class="px-2 py-0.5 rounded bg-paper-200 hover:bg-paper-300 text-ink-700 text-[10px]"
                title="填充 GitLab SSH 示例"
              >
                🦊 GitLab SSH 示例
              </button>
              <button
                type="button"
                @click="applyFrontendBackendTemplate"
                class="px-2 py-0.5 rounded bg-paper-200 hover:bg-paper-300 text-ink-700 text-[10px]"
              >
                ⚡ 填充 [前端+后端]
              </button>
            </div>
          </div>
        </div>
      </div>

      <div class="mt-5 pt-3 border-t-2 border-ink-800 flex justify-end space-x-2">
        <button
          type="button"
          @click="close"
          class="px-3 py-1.5 text-xs ink-btn-sm bg-paper-200 text-ink-700"
        >
          取消
        </button>
        <button
          type="button"
          @click="save"
          :disabled="!name.trim() || saving"
          class="px-4 py-1.5 text-xs ink-btn wash-indigo-btn font-bold text-ink-900"
        >
          {{ saving ? '保存中...' : (isEditMode ? '💾 保存修改' : '🌿 创建项目') }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue';
import type { CreateProjectRequest, Project, ProjectRepoInput, UpdateProjectRequest } from '../types';

const props = defineProps<{
  isOpen: boolean;
  projectToEdit?: Project | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'create', payload: CreateProjectRequest): void;
  (e: 'update', projectId: string, payload: UpdateProjectRequest): void;
}>();

const name = ref('');
const description = ref('');
const saving = ref(false);

const isEditMode = computed(() => !!props.projectToEdit);

const repos = reactive<ProjectRepoInput[]>([
  {
    label: 'frontend',
    git_url: 'git@gitlab.com:vibecoding/frontend.git',
    branch: 'main',
    local_dir: '/workspace/vibecoding-one/frontend',
    is_default: true,
  },
  {
    label: 'backend',
    git_url: 'git@gitlab.com:vibecoding/backend.git',
    branch: 'main',
    local_dir: '/workspace/vibecoding-one/backend',
    is_default: false,
  },
]);

watch(
  () => [props.isOpen, props.projectToEdit],
  () => {
    if (props.isOpen) {
      if (props.projectToEdit) {
        name.value = props.projectToEdit.name || '';
        description.value = props.projectToEdit.description || '';
        if (props.projectToEdit.repos && props.projectToEdit.repos.length > 0) {
          repos.splice(
            0,
            repos.length,
            ...props.projectToEdit.repos.map((r) => ({
              id: r.id,
              label: r.label,
              git_url: r.git_url,
              branch: r.branch,
              local_dir: r.local_dir,
              is_default: r.is_default,
            }))
          );
        }
      } else {
        name.value = '';
        description.value = '';
        applyFrontendBackendTemplate();
      }
    }
  },
  { immediate: true }
);

function addRepoRow() {
  repos.push({
    label: `repo-${repos.length + 1}`,
    git_url: `git@gitlab.com:vibecoding/repo-${repos.length + 1}.git`,
    branch: 'main',
    local_dir: `/workspace/vibecoding-one/repo-${repos.length + 1}`,
    is_default: false,
  });
}

function removeRepoRow(idx: number) {
  if (repos.length > 1) {
    const wasDefault = repos[idx].is_default;
    repos.splice(idx, 1);
    if (wasDefault && repos.length > 0) {
      repos[0].is_default = true;
    }
  }
}

function setDefaultRepo(idx: number) {
  repos.forEach((r, i) => {
    r.is_default = i === idx;
  });
}

function applyGitLabSshTemplate() {
  repos.splice(0, repos.length,
    {
      label: 'frontend',
      git_url: 'git@gitlab.com:group/frontend.git',
      branch: 'main',
      local_dir: '/workspace/vibecoding-one/frontend',
      is_default: true,
    },
    {
      label: 'backend',
      git_url: 'git@gitlab.com:group/backend.git',
      branch: 'main',
      local_dir: '/workspace/vibecoding-one/backend',
      is_default: false,
    }
  );
}

function applyFrontendBackendTemplate() {
  repos.splice(0, repos.length,
    {
      label: 'frontend',
      git_url: 'https://github.com/snpyeso/vibecoding-one.git',
      branch: 'main',
      local_dir: '/workspace/vibecoding-one/frontend',
      is_default: true,
    },
    {
      label: 'backend',
      git_url: 'https://github.com/snpyeso/vibecoding-one.git',
      branch: 'main',
      local_dir: '/workspace/vibecoding-one/backend',
      is_default: false,
    }
  );
}

function save() {
  if (!name.value.trim()) return;
  const primaryRepo = repos.find((r) => r.is_default) || repos[0];

  if (isEditMode.value && props.projectToEdit) {
    emit('update', props.projectToEdit.id, {
      name: name.value.trim(),
      description: description.value.trim(),
      git_url: primaryRepo?.git_url || '',
      working_dir: primaryRepo?.local_dir || '',
      branch: primaryRepo?.branch || 'main',
      repos: repos.map((r) => ({ ...r })),
    });
  } else {
    emit('create', {
      name: name.value.trim(),
      description: description.value.trim(),
      git_url: primaryRepo?.git_url || '',
      working_dir: primaryRepo?.local_dir || '',
      branch: primaryRepo?.branch || 'main',
      repos: repos.map((r) => ({ ...r })),
    });
  }
}

function close() {
  emit('close');
}
</script>
