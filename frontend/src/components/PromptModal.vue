<template>
  <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/80 backdrop-blur-sm">
    <div class="bg-slate-900 border border-slate-800 rounded-xl shadow-2xl max-w-3xl w-full overflow-hidden flex flex-col max-h-[90vh]">
      <!-- Header -->
      <div class="px-6 py-4 border-b border-slate-800 flex items-center justify-between bg-slate-900/50">
        <div class="flex items-center space-x-2">
          <span class="text-xl">🔍</span>
          <div>
            <h3 class="text-lg font-semibold text-slate-100">提示词装配流水线 (Prompt Pipeline)</h3>
            <p class="text-xs text-slate-400">严格遵循 4 级顺序：① 附加输入 ➔ ② 任务目标 ➔ ③ 所属需求 ➔ ④ 项目上下文</p>
          </div>
        </div>
        <button @click="close" class="text-slate-400 hover:text-slate-200 p-1 rounded-lg hover:bg-slate-800">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
          </svg>
        </button>
      </div>

      <!-- Body -->
      <div class="p-6 overflow-y-auto space-y-5">
        <!-- Pipeline Stage Visualizer -->
        <div class="grid grid-cols-4 gap-2 text-center text-xs">
          <div class="p-2.5 rounded-lg bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 font-medium">
            <span class="block text-slate-400 text-[10px]">STAGE 1</span>
            1. 附加输入
          </div>
          <div class="p-2.5 rounded-lg bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 font-medium">
            <span class="block text-slate-400 text-[10px]">STAGE 2</span>
            2. 任务目标
          </div>
          <div class="p-2.5 rounded-lg bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 font-medium">
            <span class="block text-slate-400 text-[10px]">STAGE 3</span>
            3. 所属需求
          </div>
          <div class="p-2.5 rounded-lg bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 font-medium">
            <span class="block text-slate-400 text-[10px]">STAGE 4</span>
            4. 项目上下文
          </div>
        </div>

        <!-- User Input Editor -->
        <div>
          <label class="block text-xs font-semibold text-slate-300 mb-1.5 flex items-center justify-between">
            <span>动态附加输入 (Stage 1 User Input):</span>
            <span class="text-[11px] text-slate-500 font-normal">修改后将实时重新装配提示词</span>
          </label>
          <textarea
            v-model="inputOverride"
            rows="2"
            placeholder="输入临时补充要求、特定算法约束或运行指令..."
            class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-sm text-slate-200 placeholder-slate-600 focus:outline-none focus:border-emerald-500 transition-colors resize-none"
            @input="handleInputDebounced"
          ></textarea>
        </div>

        <!-- Generated Full Prompt Display -->
        <div>
          <div class="flex items-center justify-between mb-1.5">
            <label class="text-xs font-semibold text-slate-300 flex items-center space-x-1.5">
              <span>完整装配提示词 (Assembled Prompt):</span>
              <span v-if="isValidOrder" class="px-1.5 py-0.5 rounded bg-emerald-500/20 text-emerald-400 text-[10px] font-mono">
                ✓ 顺序校验通过
              </span>
            </label>
            <div class="flex items-center space-x-2">
              <button
                @click="copyPrompt"
                class="text-xs text-slate-400 hover:text-emerald-400 transition-colors flex items-center space-x-1 px-2 py-1 rounded bg-slate-800 border border-slate-700/60"
              >
                <span>{{ copied ? '已复制！' : '复制提示词' }}</span>
              </button>
            </div>
          </div>

          <div class="relative rounded-lg bg-slate-950 border border-slate-800 p-4 font-mono text-xs text-slate-300 max-h-72 overflow-y-auto whitespace-pre-wrap leading-relaxed selection:bg-emerald-900 selection:text-white">
            <div v-if="loading" class="text-slate-500 py-8 text-center">
              正在组装提示词...
            </div>
            <div v-else>
              {{ composedPrompt || '无提示词数据' }}
            </div>
          </div>
        </div>
      </div>

      <!-- Footer -->
      <div class="px-6 py-4 border-t border-slate-800 flex items-center justify-between bg-slate-900/50">
        <span class="text-xs text-slate-500">
          已持久化至 SQLite tasks.composed_prompt
        </span>
        <div class="flex items-center space-x-3">
          <button
            @click="persistPrompt"
            :disabled="persisting"
            class="px-4 py-2 rounded-lg text-sm bg-emerald-600 text-white font-medium hover:bg-emerald-500 transition-colors disabled:opacity-50"
          >
            {{ persisting ? '正在保存...' : '保存并持久化' }}
          </button>
          <button @click="close" class="px-4 py-2 rounded-lg text-sm text-slate-300 hover:bg-slate-800 transition-colors">
            关闭
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { api } from '../api/client';
import type { Task } from '../types';

const props = defineProps<{
  isOpen: boolean;
  task?: Task | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'updated'): void;
}>();

const inputOverride = ref('');
const composedPrompt = ref('');
const loading = ref(false);
const persisting = ref(false);
const copied = ref(false);

const isValidOrder = computed(() => {
  const p = composedPrompt.value;
  const i = p.indexOf('# 1. 附加输入');
  const t = p.indexOf('# 2. 任务目标');
  const r = p.indexOf('# 3. 所属需求');
  const pr = p.indexOf('# 4. 项目上下文');
  return i !== -1 && t !== -1 && r !== -1 && pr !== -1 && i < t && t < r && r < pr;
});

watch(
  () => props.isOpen,
  async (open) => {
    if (open && props.task) {
      inputOverride.value = props.task.user_input || '';
      await fetchPrompt();
    }
  }
);

let debounceTimer: any = null;
function handleInputDebounced() {
  clearTimeout(debounceTimer);
  debounceTimer = setTimeout(() => {
    fetchPrompt();
  }, 300);
}

async function fetchPrompt() {
  if (!props.task) return;
  loading.value = true;
  try {
    const res = await api.composePrompt(props.task.id, inputOverride.value, false);
    composedPrompt.value = res.prompt;
  } catch (err: any) {
    console.error('装配提示词失败:', err);
  } finally {
    loading.value = false;
  }
}

async function persistPrompt() {
  if (!props.task) return;
  persisting.value = true;
  try {
    await api.composePrompt(props.task.id, inputOverride.value, true);
    emit('updated');
    emit('close');
  } catch (err: any) {
    alert('持久化失败: ' + (err.message || err));
  } finally {
    persisting.value = false;
  }
}

async function copyPrompt() {
  if (!composedPrompt.value) return;
  await navigator.clipboard.writeText(composedPrompt.value);
  copied.value = true;
  setTimeout(() => {
    copied.value = false;
  }, 2000);
}

function close() {
  emit('close');
}
</script>
