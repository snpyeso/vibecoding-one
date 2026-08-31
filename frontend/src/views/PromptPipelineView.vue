<template>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
      <div>
        <h1 class="text-2xl font-bold text-slate-100 flex items-center space-x-2">
          <span>🔍</span>
          <span>提示词流水线装配器 (Prompt Pipeline)</span>
        </h1>
        <p class="text-sm text-slate-400 mt-1">
          规范化装配顺序：<strong>1. 附加输入 (input) ➔ 2. 任务目标与提示词 (task prompts) ➔ 3. 所属需求与提示词 (requirement prompts) ➔ 4. 项目上下文与提示词 (project prompts)</strong>
        </p>
      </div>

      <div class="flex items-center space-x-2">
        <span class="px-2.5 py-1 rounded-full bg-emerald-500/10 border border-emerald-500/20 text-xs text-emerald-400 font-medium flex items-center space-x-1">
          <span>✓</span>
          <span>严格四级多提示词定序</span>
        </span>
      </div>
    </div>

    <!-- Interactive Pipeline Selector -->
    <div class="bg-slate-900/80 border border-slate-800 p-5 rounded-xl space-y-4 shadow-sm">
      <div class="grid grid-cols-1 md:grid-cols-3 gap-4 text-xs">
        <div>
          <label class="block text-slate-400 font-semibold mb-1">选择项目 (Stage 4 Project Context):</label>
          <select
            v-model="selectedProjectId"
            @change="onProjectChange"
            class="w-full bg-slate-950 border border-slate-800 text-slate-200 rounded-lg px-3 py-2 focus:outline-none focus:border-emerald-500"
          >
            <option v-for="p in appStore.projects" :key="p.id" :value="p.id">
              {{ p.name }}
            </option>
          </select>
        </div>

        <div>
          <label class="block text-slate-400 font-semibold mb-1">选择需求 (Stage 3 Requirement):</label>
          <select
            v-model="selectedRequirementId"
            @change="onRequirementChange"
            class="w-full bg-slate-950 border border-slate-800 text-slate-200 rounded-lg px-3 py-2 focus:outline-none focus:border-emerald-500"
          >
            <option value="">全部/无特定关联</option>
            <option v-for="r in requirements" :key="r.id" :value="r.id">
              {{ r.title }}
            </option>
          </select>
        </div>

        <div>
          <label class="block text-slate-400 font-semibold mb-1">选择任务 (Stage 2 Task Details):</label>
          <select
            v-model="selectedTaskId"
            @change="onTaskChange"
            class="w-full bg-slate-950 border border-slate-800 text-slate-200 rounded-lg px-3 py-2 focus:outline-none focus:border-emerald-500"
          >
            <option v-for="t in tasks" :key="t.id" :value="t.id">
              [{{ t.task_type === 'develop' ? '研发' : '测试' }}] {{ t.title }}
            </option>
          </select>
        </div>
      </div>
    </div>

    <!-- Visual 4-Stage Flow Diagram -->
    <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
      <!-- Stage 1 -->
      <div class="bg-slate-900 border border-slate-800 rounded-xl p-4 flex flex-col justify-between relative overflow-hidden">
        <div class="absolute top-0 left-0 w-1 h-full bg-emerald-500"></div>
        <div>
          <div class="flex items-center justify-between mb-2">
            <span class="text-[10px] font-mono uppercase px-1.5 py-0.5 rounded bg-emerald-500/10 text-emerald-400 font-bold">
              STAGE 1
            </span>
            <span class="text-xs text-slate-500">动态输入</span>
          </div>
          <h4 class="text-sm font-semibold text-slate-100 mb-1">附加输入 (Input)</h4>
          <p class="text-xs text-slate-400 leading-relaxed">
            用户追加的即时输入、临时参数与运行约束，最优先装配。
          </p>
        </div>
        <div class="mt-3 text-[11px] font-mono text-emerald-400 truncate bg-slate-950 p-2 rounded border border-slate-800">
          {{ userInputPreview || '无附加输入 (None)' }}
        </div>
      </div>

      <!-- Stage 2 -->
      <div class="bg-slate-900 border border-slate-800 rounded-xl p-4 flex flex-col justify-between relative overflow-hidden">
        <div class="absolute top-0 left-0 w-1 h-full bg-emerald-500"></div>
        <div>
          <div class="flex items-center justify-between mb-2">
            <span class="text-[10px] font-mono uppercase px-1.5 py-0.5 rounded bg-emerald-500/10 text-emerald-400 font-bold">
              STAGE 2
            </span>
            <span class="text-xs text-emerald-400 font-mono">{{ taskPrompts.length }} 条提示词</span>
          </div>
          <h4 class="text-sm font-semibold text-slate-100 mb-1">任务目标与专属提示词</h4>
          <p class="text-xs text-slate-400 leading-relaxed">
            任务目标说明 + 所有任务专属提示词（按顺序排在需求与项目提示词前）。
          </p>
        </div>
        <div class="mt-3 space-y-1">
          <div class="text-[11px] font-mono text-slate-300 truncate bg-slate-950 p-2 rounded border border-slate-800">
            {{ activeTask?.title || '未选择任务' }}
          </div>
          <div v-if="taskPrompts.length" class="text-[10px] text-slate-400 font-mono bg-slate-950/60 p-1.5 rounded border border-slate-800/60">
            包含: {{ taskPrompts.map((_, i) => `#${i+1}`).join(', ') }}
          </div>
        </div>
      </div>

      <!-- Stage 3 -->
      <div class="bg-slate-900 border border-slate-800 rounded-xl p-4 flex flex-col justify-between relative overflow-hidden">
        <div class="absolute top-0 left-0 w-1 h-full bg-emerald-500"></div>
        <div>
          <div class="flex items-center justify-between mb-2">
            <span class="text-[10px] font-mono uppercase px-1.5 py-0.5 rounded bg-emerald-500/10 text-emerald-400 font-bold">
              STAGE 3
            </span>
            <span class="text-xs text-emerald-400 font-mono">{{ reqPrompts.length }} 条提示词</span>
          </div>
          <h4 class="text-sm font-semibold text-slate-100 mb-1">所属需求与规格提示词</h4>
          <p class="text-xs text-slate-400 leading-relaxed">
            业务规格说明 + 所有需求级提示词（排在任务提示词之后、项目提示词之前）。
          </p>
        </div>
        <div class="mt-3 space-y-1">
          <div class="text-[11px] font-mono text-slate-300 truncate bg-slate-950 p-2 rounded border border-slate-800">
            {{ activeRequirement?.title || '独立任务规格' }}
          </div>
          <div v-if="reqPrompts.length" class="text-[10px] text-slate-400 font-mono bg-slate-950/60 p-1.5 rounded border border-slate-800/60">
            包含: {{ reqPrompts.map((_, i) => `#${i+1}`).join(', ') }}
          </div>
        </div>
      </div>

      <!-- Stage 4 -->
      <div class="bg-slate-900 border border-slate-800 rounded-xl p-4 flex flex-col justify-between relative overflow-hidden">
        <div class="absolute top-0 left-0 w-1 h-full bg-emerald-500"></div>
        <div>
          <div class="flex items-center justify-between mb-2">
            <span class="text-[10px] font-mono uppercase px-1.5 py-0.5 rounded bg-emerald-500/10 text-emerald-400 font-bold">
              STAGE 4
            </span>
            <span class="text-xs text-emerald-400 font-mono">{{ projPrompts.length }} 条提示词</span>
          </div>
          <h4 class="text-sm font-semibold text-slate-100 mb-1">项目上下文与通用提示词</h4>
          <p class="text-xs text-slate-400 leading-relaxed">
            Git 仓库、分支、工作目录 + 所有项目级通用提示词与执行准则。
          </p>
        </div>
        <div class="mt-3 space-y-1">
          <div class="text-[11px] font-mono text-slate-300 truncate bg-slate-950 p-2 rounded border border-slate-800">
            {{ activeProject?.name || '未选择项目' }}
          </div>
          <div v-if="projPrompts.length" class="text-[10px] text-slate-400 font-mono bg-slate-950/60 p-1.5 rounded border border-slate-800/60">
            包含: {{ projPrompts.map((_, i) => `#${i+1}`).join(', ') }}
          </div>
        </div>
      </div>
    </div>

    <!-- Live Assembled Prompt Viewer & Tester -->
    <div class="bg-slate-900 border border-slate-800 rounded-xl p-5 space-y-4">
      <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div class="flex items-center space-x-2">
          <span class="text-lg">📄</span>
          <div>
            <h3 class="text-base font-semibold text-slate-100">组装后的最终提示词 (Final Prompt Content)</h3>
            <span class="text-xs text-slate-400">经由 Rust 后端严格定序组装并持久化至 SQLite 数据库</span>
          </div>
        </div>

        <div class="flex items-center space-x-2">
          <button
            @click="copyPrompt"
            class="px-3 py-1.5 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-200 text-xs border border-slate-700 transition-colors"
          >
            {{ copied ? '已复制！' : '复制提示词' }}
          </button>
          <button
            @click="persistCurrentPrompt"
            :disabled="persisting || !selectedTaskId"
            class="px-4 py-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white text-xs font-medium transition-colors disabled:opacity-50"
          >
            {{ persisting ? '正在持久化...' : '持久化到任务' }}
          </button>
        </div>
      </div>

      <!-- Editor for Input Override -->
      <div>
        <label class="block text-xs font-semibold text-slate-300 mb-1">动态调整 Stage 1 附加输入 (User Input):</label>
        <textarea
          v-model="customInput"
          rows="2"
          placeholder="修改此输入以实时观察提示词装配变化..."
          class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-xs text-slate-200 font-mono focus:outline-none focus:border-emerald-500 resize-none"
          @input="onInputChange"
        ></textarea>
      </div>

      <!-- Final Prompt Output Box -->
      <div class="p-4 rounded-xl bg-slate-950 border border-slate-800 font-mono text-xs text-slate-200 whitespace-pre-wrap leading-relaxed max-h-[480px] overflow-y-auto selection:bg-emerald-900 selection:text-white">
        <div v-if="loadingPrompt" class="text-center py-12 text-slate-500">
          正在装配提示词...
        </div>
        <div v-else>
          {{ assembledPrompt || '请选择项目和任务以生成提示词流水线预览' }}
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { api } from '../api/client';
import { useAppStore } from '../stores/app';
import type { Prompt, Requirement, Task } from '../types';

const appStore = useAppStore();

const selectedProjectId = ref<string>('');
const selectedRequirementId = ref<string>('');
const selectedTaskId = ref<string>('');

const requirements = ref<Requirement[]>([]);
const tasks = ref<Task[]>([]);
const projPrompts = ref<Prompt[]>([]);
const reqPrompts = ref<Prompt[]>([]);
const taskPrompts = ref<Prompt[]>([]);

const customInput = ref<string>('');
const assembledPrompt = ref<string>('');
const loadingPrompt = ref(false);
const persisting = ref(false);
const copied = ref(false);

onMounted(async () => {
  await appStore.fetchProjects();
  if (appStore.projects.length > 0) {
    selectedProjectId.value = appStore.currentProject?.id || appStore.projects[0].id;
    await onProjectChange();
  }
});

const activeProject = computed(() => {
  return appStore.projects.find((p) => p.id === selectedProjectId.value) || null;
});

const activeRequirement = computed(() => {
  return requirements.value.find((r) => r.id === selectedRequirementId.value) || null;
});

const activeTask = computed(() => {
  return tasks.value.find((t) => t.id === selectedTaskId.value) || null;
});

const userInputPreview = computed(() => {
  return customInput.value || activeTask.value?.user_input || '';
});

async function onProjectChange() {
  requirements.value = await api.listRequirements(selectedProjectId.value || undefined);
  tasks.value = await api.listTasks(selectedProjectId.value || undefined);
  if (selectedProjectId.value) {
    projPrompts.value = await api.listPrompts('project', selectedProjectId.value);
  } else {
    projPrompts.value = [];
  }

  if (tasks.value.length > 0) {
    selectedTaskId.value = tasks.value[0].id;
    customInput.value = tasks.value[0].user_input || '';
    if (tasks.value[0].requirement_id) {
      selectedRequirementId.value = tasks.value[0].requirement_id;
    }
  } else {
    selectedTaskId.value = '';
    customInput.value = '';
  }
  await updateSubPrompts();
  await fetchPrompt();
}

async function onRequirementChange() {
  tasks.value = await api.listTasks(
    selectedProjectId.value || undefined,
    selectedRequirementId.value || undefined
  );
  if (tasks.value.length > 0) {
    selectedTaskId.value = tasks.value[0].id;
    customInput.value = tasks.value[0].user_input || '';
  } else {
    selectedTaskId.value = '';
    customInput.value = '';
  }
  await updateSubPrompts();
  await fetchPrompt();
}

async function onTaskChange() {
  const t = tasks.value.find((item) => item.id === selectedTaskId.value);
  if (t) {
    customInput.value = t.user_input || '';
    if (t.requirement_id) {
      selectedRequirementId.value = t.requirement_id;
    }
  }
  await updateSubPrompts();
  await fetchPrompt();
}

async function updateSubPrompts() {
  if (selectedRequirementId.value) {
    reqPrompts.value = await api.listPrompts('requirement', selectedRequirementId.value);
  } else {
    reqPrompts.value = [];
  }

  if (selectedTaskId.value) {
    taskPrompts.value = await api.listPrompts('task', selectedTaskId.value);
  } else {
    taskPrompts.value = [];
  }
}

let timer: any = null;
function onInputChange() {
  clearTimeout(timer);
  timer = setTimeout(() => {
    fetchPrompt();
  }, 250);
}

async function fetchPrompt() {
  if (!selectedTaskId.value) {
    assembledPrompt.value = '';
    return;
  }
  loadingPrompt.value = true;
  try {
    const res = await api.composePrompt(selectedTaskId.value, customInput.value, false);
    assembledPrompt.value = res.prompt;
  } catch (err: any) {
    console.error('Failed to compose prompt:', err);
  } finally {
    loadingPrompt.value = false;
  }
}

async function persistCurrentPrompt() {
  if (!selectedTaskId.value) return;
  persisting.value = true;
  try {
    await api.composePrompt(selectedTaskId.value, customInput.value, true);
    alert('提示词已成功持久化至 SQLite 数据库！');
  } catch (err: any) {
    alert('持久化失败: ' + (err.message || err));
  } finally {
    persisting.value = false;
  }
}

async function copyPrompt() {
  if (!assembledPrompt.value) return;
  await navigator.clipboard.writeText(assembledPrompt.value);
  copied.value = true;
  setTimeout(() => {
    copied.value = false;
  }, 2000);
}
</script>
