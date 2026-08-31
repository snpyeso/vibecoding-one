<template>
  <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/80 backdrop-blur-sm">
    <div class="bg-slate-900 border border-slate-800 rounded-xl shadow-2xl max-w-2xl w-full overflow-hidden flex flex-col max-h-[90vh]">
      <!-- Header -->
      <div class="px-6 py-4 border-b border-slate-800 flex items-center justify-between bg-slate-900/50">
        <div class="flex items-center space-x-2">
          <span class="text-2xl">✨</span>
          <div>
            <h3 class="text-base font-semibold text-slate-100">
              {{ mode === 'requirement' ? 'AI 智能生成需求规格 (AI Requirement)' : 'AI 智能拆解生成任务 (AI Task Breakdown)' }}
            </h3>
            <p class="text-xs text-slate-400 mt-0.5">
              调用已配置的 Gemini / OpenAI / 兼容协议 HTTP 模型接口，自动生成结构化内容与多级提示词
            </p>
          </div>
        </div>
        <button @click="close" class="text-slate-400 hover:text-slate-200 p-1 rounded-lg hover:bg-slate-800">
          ✕
        </button>
      </div>

      <!-- Body -->
      <div class="p-6 overflow-y-auto space-y-4 flex-1 text-xs">
        <!-- Project & Requirement Selection -->
        <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div>
            <label class="block font-medium text-slate-300 mb-1">所属项目 *</label>
            <select
              v-model="selectedProjectId"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            >
              <option v-for="p in appStore.projects" :key="p.id" :value="p.id">
                {{ p.name }}
              </option>
            </select>
          </div>

          <div v-if="mode === 'task'">
            <label class="block font-medium text-slate-300 mb-1">关联需求 (可选)</label>
            <select
              v-model="selectedRequirementId"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            >
              <option value="">独立任务 (不关联特定需求)</option>
              <option v-for="r in filteredRequirements" :key="r.id" :value="r.id">
                {{ r.title }} ({{ formatPriority(r.priority) }})
              </option>
            </select>
          </div>

          <div v-if="mode === 'task'">
            <label class="block font-medium text-slate-300 mb-1">任务类型偏好</label>
            <select
              v-model="taskTypePreference"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            >
              <option value="develop">💻 研发任务 (Develop)</option>
              <option value="test">🧪 测试任务 (Test)</option>
            </select>
          </div>
        </div>

        <!-- User Prompt Input -->
        <div>
          <label class="block font-medium text-slate-300 mb-1">
            {{ mode === 'requirement' ? '需求想法 / 业务描述 *' : '任务拆解要求 / 特别指令 (可选)' }}
          </label>
          <textarea
            v-model="userPrompt"
            rows="3"
            :placeholder="mode === 'requirement' ? '例如：支持多提示词流水线装配，按照 input->task->requirement->project 顺序排列并持久化...' : '例如：为提示词四级顺序编写单元测试并验证脱敏逻辑...'"
            class="w-full bg-slate-950 border border-slate-800 rounded-lg p-3 text-slate-200 font-mono resize-none focus:outline-none focus:border-emerald-500"
          ></textarea>
        </div>

        <!-- Generate Button -->
        <div class="flex justify-end">
          <button
            @click="generate"
            :disabled="generating || (mode === 'requirement' && !userPrompt.trim())"
            class="px-5 py-2 rounded-lg bg-gradient-to-r from-emerald-600 to-teal-600 hover:from-emerald-500 hover:to-teal-500 text-white font-medium text-xs shadow-md shadow-emerald-600/20 flex items-center space-x-1.5 disabled:opacity-50 transition-all"
          >
            <span v-if="generating" class="animate-spin">⏳</span>
            <span v-else>✨</span>
            <span>{{ generating ? 'AI 正在深度思考生成中...' : '开始 AI 智能生成' }}</span>
          </button>
        </div>

        <!-- Error Message -->
        <div v-if="errorMessage" class="p-3 bg-red-500/10 border border-red-500/20 text-red-400 rounded-lg">
          {{ errorMessage }}
        </div>

        <!-- Generated Result Preview -->
        <div v-if="generatedResult" class="mt-4 p-4 rounded-xl bg-slate-950 border border-slate-800 space-y-3">
          <div class="flex items-center justify-between pb-2 border-b border-slate-800">
            <span class="font-semibold text-emerald-400 flex items-center space-x-1">
              <span>✓</span>
              <span>AI 生成结果预览</span>
            </span>
            <span class="text-[11px] text-slate-400">已就绪，可一键采用创建</span>
          </div>

          <!-- Requirement Result -->
          <div v-if="mode === 'requirement' && reqResult" class="space-y-2">
            <div>
              <span class="text-slate-400 block font-medium mb-0.5">需求标题:</span>
              <div class="font-semibold text-slate-100 text-sm bg-slate-900 p-2.5 rounded-lg border border-slate-800">
                {{ reqResult.title }}
              </div>
            </div>

            <div class="flex items-center space-x-2">
              <span class="text-slate-400 font-medium">优先级:</span>
              <span class="px-2 py-0.5 rounded text-[11px] font-medium bg-red-500/10 text-red-400 border border-red-500/20">
                {{ formatPriority(reqResult.priority) }}
              </span>
            </div>

            <div>
              <span class="text-slate-400 block font-medium mb-0.5">需求规格与验收标准:</span>
              <div class="text-slate-300 whitespace-pre-wrap font-mono leading-relaxed bg-slate-900 p-3 rounded-lg border border-slate-800 max-h-48 overflow-y-auto">
                {{ reqResult.content }}
              </div>
            </div>

            <div v-if="reqResult.sample_prompts?.length">
              <span class="text-slate-400 block font-medium mb-1">生成的专属提示词 ({{ reqResult.sample_prompts.length }}条):</span>
              <div class="space-y-1.5">
                <div
                  v-for="(sp, i) in reqResult.sample_prompts"
                  :key="i"
                  class="bg-slate-900 p-2 rounded text-slate-300 font-mono text-[11px] border border-slate-800/80"
                >
                  #{{ i + 1 }} {{ sp }}
                </div>
              </div>
            </div>
          </div>

          <!-- Task Result -->
          <div v-if="mode === 'task' && taskResult" class="space-y-2">
            <div>
              <span class="text-slate-400 block font-medium mb-0.5">任务标题:</span>
              <div class="font-semibold text-slate-100 text-sm bg-slate-900 p-2.5 rounded-lg border border-slate-800">
                {{ taskResult.title }}
              </div>
            </div>

            <div class="flex items-center space-x-2">
              <span class="text-slate-400 font-medium">任务类型:</span>
              <span class="px-2 py-0.5 rounded text-[11px] font-medium font-mono" :class="taskResult.task_type === 'develop' ? 'bg-blue-500/10 text-blue-400 border border-blue-500/20' : 'bg-purple-500/10 text-purple-400 border border-purple-500/20'">
                {{ taskResult.task_type === 'develop' ? '💻 研发任务 (Develop)' : '🧪 测试任务 (Test)' }}
              </span>
            </div>

            <div>
              <span class="text-slate-400 block font-medium mb-0.5">任务目标说明:</span>
              <div class="text-slate-300 whitespace-pre-wrap font-mono leading-relaxed bg-slate-900 p-3 rounded-lg border border-slate-800 max-h-40 overflow-y-auto">
                {{ taskResult.description }}
              </div>
            </div>

            <div v-if="taskResult.user_input">
              <span class="text-slate-400 block font-medium mb-0.5">推荐附加输入:</span>
              <div class="text-emerald-400 font-mono bg-slate-900 p-2 rounded-lg border border-slate-800">
                {{ taskResult.user_input }}
              </div>
            </div>

            <div v-if="taskResult.sample_prompts?.length">
              <span class="text-slate-400 block font-medium mb-1">生成的任务级提示词 ({{ taskResult.sample_prompts.length }}条):</span>
              <div class="space-y-1.5">
                <div
                  v-for="(sp, i) in taskResult.sample_prompts"
                  :key="i"
                  class="bg-slate-900 p-2 rounded text-slate-300 font-mono text-[11px] border border-slate-800/80"
                >
                  #{{ i + 1 }} {{ sp }}
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- Footer -->
      <div class="px-6 py-3.5 border-t border-slate-800 flex items-center justify-between bg-slate-900/50 text-xs">
        <button
          @click="close"
          class="px-4 py-2 rounded-lg text-slate-400 hover:bg-slate-800 transition-colors"
        >
          取消
        </button>

        <button
          v-if="generatedResult"
          @click="applyAndCreate"
          :disabled="applying"
          class="px-5 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white font-medium shadow-md shadow-emerald-600/20 flex items-center space-x-1.5 disabled:opacity-50 transition-all"
        >
          <span>✓</span>
          <span>{{ applying ? '正在创建...' : (mode === 'requirement' ? '采用并创建需求' : '采用并创建任务') }}</span>
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { api } from '../api/client';
import { useAppStore } from '../stores/app';
import type { GenerateRequirementResponse, GenerateTaskResponse, Requirement } from '../types';

const props = defineProps<{
  isOpen: boolean;
  mode: 'requirement' | 'task';
  initialProjectId?: string;
  initialRequirementId?: string;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'created'): void;
}>();

const appStore = useAppStore();

const selectedProjectId = ref('');
const selectedRequirementId = ref('');
const taskTypePreference = ref('develop');
const userPrompt = ref('');

const requirements = ref<Requirement[]>([]);
const generating = ref(false);
const applying = ref(false);
const errorMessage = ref('');

const generatedResult = ref(false);
const reqResult = ref<GenerateRequirementResponse | null>(null);
const taskResult = ref<GenerateTaskResponse | null>(null);

watch(
  () => props.isOpen,
  async (open) => {
    if (open) {
      selectedProjectId.value = props.initialProjectId || appStore.currentProject?.id || (appStore.projects[0]?.id || '');
      selectedRequirementId.value = props.initialRequirementId || '';
      taskTypePreference.value = 'develop';
      userPrompt.value = '';
      errorMessage.value = '';
      generatedResult.value = false;
      reqResult.value = null;
      taskResult.value = null;

      if (props.mode === 'task') {
        await loadRequirements();
      }
    }
  }
);

watch(
  () => selectedProjectId.value,
  async () => {
    if (props.mode === 'task') {
      await loadRequirements();
    }
  }
);

async function loadRequirements() {
  if (!selectedProjectId.value) return;
  try {
    requirements.value = await api.listRequirements(selectedProjectId.value);
  } catch (err) {
    console.error('Failed to load requirements:', err);
  }
}

const filteredRequirements = computed(() => {
  return requirements.value.filter((r) => r.project_id === selectedProjectId.value);
});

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

async function generate() {
  generating.value = true;
  errorMessage.value = '';
  generatedResult.value = false;

  try {
    if (props.mode === 'requirement') {
      const res = await api.generateRequirementAi({
        project_id: selectedProjectId.value,
        prompt: userPrompt.value,
      });
      reqResult.value = res;
      generatedResult.value = true;
    } else {
      const res = await api.generateTaskAi({
        project_id: selectedProjectId.value,
        requirement_id: selectedRequirementId.value || undefined,
        prompt: userPrompt.value || undefined,
        task_type: taskTypePreference.value,
      });
      taskResult.value = res;
      generatedResult.value = true;
    }
  } catch (err: any) {
    errorMessage.value = 'AI 生成失败: ' + (err.message || err);
  } finally {
    generating.value = false;
  }
}

async function applyAndCreate() {
  applying.value = true;
  try {
    if (props.mode === 'requirement' && reqResult.value) {
      const createdReq = await api.createRequirement({
        project_id: selectedProjectId.value,
        title: reqResult.value.title,
        content: reqResult.value.content,
        priority: reqResult.value.priority,
        status: 'pending',
      });

      // Insert sample prompts if any
      if (reqResult.value.sample_prompts?.length) {
        for (let i = 0; i < reqResult.value.sample_prompts.length; i++) {
          await api.createPrompt({
            owner_type: 'requirement',
            owner_id: createdReq.id,
            content: reqResult.value.sample_prompts[i],
            sort_order: i,
          });
        }
      }
    } else if (props.mode === 'task' && taskResult.value) {
      const createdTask = await api.createTask({
        project_id: selectedProjectId.value,
        requirement_id: selectedRequirementId.value || undefined,
        title: taskResult.value.title,
        task_type: taskResult.value.task_type,
        description: taskResult.value.description,
        user_input: taskResult.value.user_input || undefined,
      });

      // Insert sample prompts if any
      if (taskResult.value.sample_prompts?.length) {
        for (let i = 0; i < taskResult.value.sample_prompts.length; i++) {
          await api.createPrompt({
            owner_type: 'task',
            owner_id: createdTask.id,
            content: taskResult.value.sample_prompts[i],
            sort_order: i,
          });
        }
      }
    }

    emit('created');
    emit('close');
  } catch (err: any) {
    alert('创建失败: ' + (err.message || err));
  } finally {
    applying.value = false;
  }
}

function close() {
  emit('close');
}
</script>
