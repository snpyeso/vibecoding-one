<template>
  <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-ink-900/65 backdrop-blur-sm">
    <div class="bg-paper-50 ink-card-lg max-w-4xl w-full h-[88vh] flex flex-col text-ink-900 overflow-hidden relative">
      <!-- Header -->
      <div class="px-6 py-3.5 border-b-2 border-ink-800 bg-paper-100 flex items-center justify-between">
        <div class="flex items-center space-x-3">
          <div
            :class="[
              'w-9 h-9 rounded-xl ink-card-sm flex items-center justify-center text-lg',
              isTestMode ? 'wash-terracotta' : 'wash-sage'
            ]"
          >
            {{ isTestMode ? '🧪' : '🌿' }}
          </div>
          <div>
            <div class="flex items-center space-x-2">
              <h3 class="text-base font-bold font-serif text-ink-900">
                {{ isTestMode ? 'Pi Agent 自动化测试控制台' : 'Pi Agent 开发执行控制台' }}
              </h3>
              <span
                :class="[
                  'px-2.5 py-0.5 rounded-full text-xs font-bold ink-card-sm',
                  isRunning ? 'wash-ochre animate-pulse' : '',
                  status === 'success' ? 'wash-sage' : '',
                  status === 'failed' ? 'wash-terracotta' : '',
                  status === 'cancelled' ? 'bg-ink-100 text-ink-600' : ''
                ]"
              >
                {{ statusText }}
              </span>
            </div>
            <p class="text-xs text-ink-600 font-mono">
              任务: {{ task?.title }} | 模式: 宿主机本地 Pi RPC (read / write / edit / bash)
            </p>
          </div>
        </div>

        <div class="flex items-center space-x-2">
          <button
            v-if="isRunning"
            @click="abortTask"
            class="px-3 py-1 text-xs ink-btn-sm wash-terracotta-btn flex items-center space-x-1 font-bold"
          >
            <span>⏹</span>
            <span>终止执行</span>
          </button>
          <button
            @click="close"
            class="w-7 h-7 rounded-full ink-btn-sm bg-paper-200 flex items-center justify-center text-ink-700 hover:text-ink-900 text-sm font-bold"
          >
            ✕
          </button>
        </div>
      </div>

      <!-- Execution Stats & Controls Bar -->
      <div class="bg-paper-200/80 border-b border-ink-300 px-6 py-2 flex items-center justify-between text-xs text-ink-700 font-mono">
        <div class="flex items-center space-x-4">
          <span class="flex items-center space-x-1">
            <span class="text-ink-500">⚡ 工具调用:</span>
            <span class="font-bold text-ink-900 px-1.5 py-0.2 rounded bg-paper-50 ink-card-sm">{{ toolCalls.length }}</span>
          </span>
          <span class="flex items-center space-x-1">
            <span class="text-ink-500">📍 活跃工具:</span>
            <span class="font-semibold text-wash-indigo-text">{{ currentTool || '空闲中 (Idle)' }}</span>
          </span>
          <span v-if="task?.task_type" class="flex items-center space-x-1">
            <span class="text-ink-500">类型:</span>
            <span class="font-semibold text-ink-800">{{ task.task_type === 'test' ? '测试 (Test)' : '开发 (Develop)' }}</span>
          </span>
        </div>
        <div class="flex items-center space-x-3">
          <label class="flex items-center space-x-1 cursor-pointer">
            <input type="checkbox" v-model="autoScroll" class="rounded accent-ink-800" />
            <span>自动滚动</span>
          </label>
          <button
            @click="togglePromptView"
            class="px-2 py-0.5 ink-btn-sm bg-paper-100 text-ink-700 hover:text-ink-900"
          >
            {{ showPrompt ? '查看执行日志' : '查看装配提示词' }}
          </button>
          <button
            @click="copyLogs"
            class="px-2 py-0.5 ink-btn-sm bg-paper-100 text-ink-700 hover:text-ink-900"
          >
            {{ copied ? '✓ 已复制' : '复制日志' }}
          </button>
        </div>
      </div>

      <!-- Main Logs / Prompt View Area -->
      <div
        v-if="!showPrompt"
        ref="terminalRef"
        class="flex-1 p-5 overflow-y-auto font-mono text-xs text-ink-900 bg-paper-50 space-y-3 leading-relaxed"
      >
        <div v-if="events.length === 0 && !rawLogs" class="text-ink-400 italic py-16 text-center">
          ⏳ 等待 Pi Agent 启动并传输工具事件流...
        </div>

        <template v-for="(evt, idx) in events" :key="idx">
          <!-- Tool Start -->
          <div v-if="evt.event_type === 'tool_start'" class="p-3 rounded-xl bg-paper-100 ink-card-sm border-2 border-ink-800">
            <div class="flex items-center justify-between font-bold mb-1">
              <span class="flex items-center space-x-1.5 text-ink-900">
                <span class="text-base">⚡</span>
                <span class="font-serif">Pi 工具调用:</span>
                <span class="px-2 py-0.5 rounded-lg wash-indigo font-mono text-xs ink-card-sm font-bold">
                  {{ evt.tool_name }}
                </span>
              </span>
              <span class="text-[10px] text-ink-500">{{ formatTime(evt.timestamp) }}</span>
            </div>
            <div v-if="evt.tool_args" class="text-ink-800 text-[11px] whitespace-pre-wrap bg-paper-50 p-2.5 rounded-lg ink-card-sm mt-1.5 font-mono overflow-x-auto">
              {{ formatJson(evt.tool_args) }}
            </div>
          </div>

          <!-- Tool End -->
          <div v-else-if="evt.event_type === 'tool_end'" class="p-2.5 rounded-xl bg-paper-100/70 ink-card-sm text-ink-800">
            <div class="flex items-center justify-between text-[11px]">
              <span class="font-bold flex items-center space-x-1 text-ink-800">
                <span class="text-wash-sage-text">✓</span>
                <span>工具 [{{ evt.tool_name }}] 执行完毕</span>
              </span>
              <span class="text-[10px] text-ink-500">{{ formatTime(evt.timestamp) }}</span>
            </div>
            <div
              v-if="evt.tool_result"
              class="text-ink-700 text-[11px] whitespace-pre-wrap bg-paper-50 p-2 rounded-lg ink-card-sm mt-1 max-h-36 overflow-y-auto font-mono"
            >
              {{ formatJson(evt.tool_result) }}
            </div>
          </div>

          <!-- Text Delta / Thinking -->
          <div v-else-if="evt.event_type === 'text_delta'" class="text-ink-900 whitespace-pre-wrap pl-2 border-l-2 border-ink-400">
            {{ evt.message }}
          </div>

          <!-- Agent Start / End / Done -->
          <div
            v-else-if="evt.event_type === 'agent_start' || evt.event_type === 'agent_end' || evt.event_type === 'done'"
            class="font-bold flex items-center space-x-2 text-ink-900 py-1"
          >
            <span class="text-wash-sage-text text-base">●</span>
            <span class="font-serif">{{ evt.message }}</span>
          </div>

          <!-- Error -->
          <div v-else-if="evt.event_type === 'error'" class="p-3 rounded-xl wash-terracotta ink-card-sm text-wash-terracotta-text">
            <div class="font-bold flex items-center space-x-1">
              <span>❌</span>
              <span>执行异常:</span>
            </div>
            <div class="mt-1 text-xs whitespace-pre-wrap">{{ evt.message }}</div>
          </div>

          <!-- Default Info -->
          <div v-else class="text-ink-700">
            <span class="text-ink-400">[{{ formatTime(evt.timestamp) }}]</span> {{ evt.message }}
          </div>
        </template>

        <!-- Static Logs fallback if viewing past execution -->
        <div v-if="rawLogs && events.length === 0" class="whitespace-pre-wrap text-ink-800 font-mono text-xs">
          {{ rawLogs }}
        </div>
      </div>

      <!-- Composed Prompt Inspector View -->
      <div v-else class="flex-1 p-6 overflow-y-auto bg-paper-100 font-mono text-xs text-ink-800 space-y-4">
        <div class="p-3 rounded-xl wash-ochre ink-card-sm text-ink-800">
          <div class="font-bold mb-1">📜 提示词四级继承流水线 (Prompt Inheritance Chain)</div>
          <p class="text-[11px] leading-relaxed">
            严格遵循顺序：附加输入 (Input) ➔ 任务专属提示词 (Task) ➔ 所属需求提示词 (Requirement) ➔ 项目通用提示词 (Project)
          </p>
        </div>

        <div class="bg-paper-50 p-4 rounded-xl ink-card-sm whitespace-pre-wrap leading-relaxed text-ink-900">
          {{ currentComposedPrompt || task?.composed_prompt || '暂无装配提示词' }}
        </div>
      </div>

      <!-- Footer -->
      <div class="px-6 py-3 border-t-2 border-ink-800 bg-paper-100 flex items-center justify-between text-xs text-ink-600">
        <div class="flex items-center space-x-2">
          <span v-if="isRunning" class="flex items-center space-x-2 text-wash-sage-text font-bold font-serif">
            <span class="animate-spin text-base">⚙️</span>
            <span>Pi Agent 正在通过 RPC 协议自动化工作...</span>
          </span>
          <span v-else class="font-serif text-ink-700">
            {{ status === 'success' ? '✨ 执行成功完成' : (status === 'failed' ? '⚠️ 执行已结束并报告错误' : '执行已结束') }}
          </span>
        </div>
        <button
          @click="close"
          class="px-4 py-1.5 rounded-lg text-xs ink-btn wash-parchment font-bold text-ink-900"
        >
          返回驾驶舱
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onUnmounted, ref, shallowRef, watch } from 'vue';
import { api } from '../api/client';
import type { AgentLogEvent, JsonValue, Task, ToolCallRecord } from '../types';
import { getErrorMessage } from '../utils/errors';

const props = defineProps<{
  isOpen: boolean;
  task?: Task | null;
  executionId?: string | null;
  isTestMode?: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'taskFinished', status: Task['status']): void;
}>();

const events = shallowRef<AgentLogEvent[]>([]);
const toolCalls = shallowRef<ToolCallRecord[]>([]);
const currentTool = ref<string | null>(null);
const status = ref<'running' | 'success' | 'failed' | 'cancelled' | 'pending'>('running');
const rawLogs = ref<string>('');
const autoScroll = ref(true);
const copied = ref(false);
const showPrompt = ref(false);
const currentComposedPrompt = ref<string>('');
const terminalRef = ref<HTMLDivElement | null>(null);

let unsubscribeSse: (() => void) | null = null;

const isRunning = computed(() => status.value === 'running');

const statusText = computed(() => {
  switch (status.value) {
    case 'running':
      return '运行中 (Running)';
    case 'success':
      return '成功完成 (Success)';
    case 'failed':
      return '执行失败 (Failed)';
    case 'cancelled':
      return '已取消 (Cancelled)';
    default:
      return '待执行';
  }
});

watch(
  () => [props.isOpen, props.executionId],
  async ([open, execId]) => {
    if (open && execId) {
      events.value = [];
      toolCalls.value = [];
      currentTool.value = null;
      rawLogs.value = '';
      status.value = 'running';
      showPrompt.value = false;
      let executionIsRunning = true;

      // Load initial execution record
      try {
        const execution = await api.getExecution(execId as string);
        status.value = execution.status;
        executionIsRunning = execution.status === 'running';
        rawLogs.value = execution.logs || '';
        currentComposedPrompt.value = execution.prompt || '';
        if (execution.tool_calls) {
          try {
            toolCalls.value = JSON.parse(execution.tool_calls) as ToolCallRecord[];
          } catch {
            // ignore
          }
        }
        if (!executionIsRunning) {
          emit('taskFinished', execution.status);
        }
      } catch (err) {
        console.error('Failed to load initial execution:', err);
      }

      // Connect SSE if running
      if (unsubscribeSse) {
        unsubscribeSse();
        unsubscribeSse = null;
      }
      if (!executionIsRunning) return;

      unsubscribeSse = api.subscribeExecutionEvents(
        execId as string,
        (evt: AgentLogEvent) => {
          events.value = [...events.value, evt];

          if (evt.event_type === 'tool_start') {
            currentTool.value = evt.tool_name || null;
            toolCalls.value = [...toolCalls.value, {
              id: evt.execution_id + '-' + toolCalls.value.length,
              name: evt.tool_name || 'unknown',
              args: evt.tool_args ?? null,
              is_error: false,
              timestamp: evt.timestamp,
            }];
          } else if (evt.event_type === 'tool_end') {
            currentTool.value = null;
          } else if (evt.event_type === 'done') {
            status.value = 'success';
            emit('taskFinished', 'success');
          } else if (evt.event_type === 'error') {
            status.value = 'failed';
            emit('taskFinished', 'failed');
          } else if (evt.event_type === 'cancelled') {
            status.value = 'cancelled';
            emit('taskFinished', 'cancelled');
          }

          if (autoScroll.value) {
            scrollToBottom();
          }
        },
        () => {
          // SSE closed or error
        }
      );
    } else {
      if (unsubscribeSse) {
        unsubscribeSse();
        unsubscribeSse = null;
      }
    }
  }
);

onUnmounted(() => {
  if (unsubscribeSse) {
    unsubscribeSse();
  }
});

function scrollToBottom() {
  nextTick(() => {
    if (terminalRef.value) {
      terminalRef.value.scrollTop = terminalRef.value.scrollHeight;
    }
  });
}

function togglePromptView() {
  showPrompt.value = !showPrompt.value;
}

async function abortTask() {
  if (!props.task) return;
  try {
    await api.abortTask(props.task.id);
    status.value = 'cancelled';
    emit('taskFinished', 'cancelled');
  } catch (err) {
    alert('取消失败: ' + getErrorMessage(err));
  }
}

async function copyLogs() {
  const fullText = events.value.map((e) => `[${e.event_type}] ${e.message}`).join('\n') || rawLogs.value;
  await navigator.clipboard.writeText(fullText);
  copied.value = true;
  setTimeout(() => {
    copied.value = false;
  }, 2000);
}

function formatTime(iso: string) {
  if (!iso) return '';
  const d = new Date(iso);
  return d.toLocaleTimeString();
}

function formatJson(val: JsonValue | undefined) {
  if (typeof val === 'string') return val;
  return JSON.stringify(val, null, 2);
}

function close() {
  emit('close');
}
</script>
