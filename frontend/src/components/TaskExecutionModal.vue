<template>
  <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/85 backdrop-blur-md">
    <div class="bg-slate-900 border border-slate-800 rounded-xl shadow-2xl max-w-4xl w-full overflow-hidden flex flex-col h-[85vh]">
      <!-- Header -->
      <div class="px-6 py-4 border-b border-slate-800 flex items-center justify-between bg-slate-900/80">
        <div class="flex items-center space-x-3">
          <div class="w-8 h-8 rounded-lg bg-emerald-500/10 border border-emerald-500/30 flex items-center justify-center text-emerald-400">
            <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 9l3 3-3 3m5 0h3M5 20h14a2 2 0 002-2V6a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" />
            </svg>
          </div>
          <div>
            <div class="flex items-center space-x-2">
              <h3 class="text-base font-semibold text-slate-100">
                Pi Coding Agent 执行控制台
              </h3>
              <span
                class="px-2 py-0.5 rounded-full text-xs font-medium"
                :class="{
                  'bg-amber-500/10 text-amber-400 border border-amber-500/20 animate-pulse': isRunning,
                  'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20': status === 'success',
                  'bg-red-500/10 text-red-400 border border-red-500/20': status === 'failed',
                  'bg-slate-800 text-slate-400 border border-slate-700': status === 'cancelled' || status === 'pending',
                }"
              >
                {{ statusText }}
              </span>
            </div>
            <p class="text-xs text-slate-400 font-mono">
              任务: {{ task?.title }} | 模式: Pi RPC (read/write/edit/bash)
            </p>
          </div>
        </div>

        <div class="flex items-center space-x-2">
          <button
            v-if="isRunning"
            @click="abortTask"
            class="px-3 py-1.5 rounded-lg text-xs bg-red-600/20 hover:bg-red-600/30 text-red-400 border border-red-500/30 transition-colors flex items-center space-x-1"
          >
            <span>⏹</span>
            <span>终止任务</span>
          </button>
          <button @click="close" class="text-slate-400 hover:text-slate-200 p-1 rounded-lg hover:bg-slate-800">
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>
      </div>

      <!-- Execution Tools & Live Summary -->
      <div class="bg-slate-950/60 border-b border-slate-800/80 px-6 py-2.5 flex items-center justify-between text-xs text-slate-400">
        <div class="flex items-center space-x-4">
          <span class="flex items-center space-x-1">
            <span class="text-slate-500">工具调用数:</span>
            <span class="font-mono text-emerald-400 font-semibold">{{ toolCalls.length }}</span>
          </span>
          <span class="flex items-center space-x-1">
            <span class="text-slate-500">活跃工具:</span>
            <span class="font-mono text-slate-200">{{ currentTool || '空闲中 (Idle)' }}</span>
          </span>
        </div>
        <div class="flex items-center space-x-2">
          <label class="flex items-center space-x-1 cursor-pointer text-slate-400 hover:text-slate-200">
            <input type="checkbox" v-model="autoScroll" class="rounded bg-slate-800 border-slate-700 text-emerald-500" />
            <span>自动滚动</span>
          </label>
          <button @click="copyLogs" class="hover:text-emerald-400 transition-colors px-2 py-0.5 rounded bg-slate-800/80 border border-slate-700/60">
            {{ copied ? '已复制' : '复制日志' }}
          </button>
        </div>
      </div>

      <!-- Logs & Terminal Content -->
      <div ref="terminalRef" class="flex-1 p-6 overflow-y-auto font-mono text-xs text-slate-300 bg-slate-950 space-y-3 leading-relaxed">
        <div v-if="events.length === 0 && !rawLogs" class="text-slate-600 italic py-12 text-center">
          等待 Pi Agent 启动并传输事件流...
        </div>

        <template v-for="(evt, idx) in events" :key="idx">
          <!-- Tool Start -->
          <div v-if="evt.event_type === 'tool_start'" class="p-3 rounded-lg bg-slate-900 border border-emerald-500/30 text-emerald-300">
            <div class="flex items-center justify-between font-bold mb-1">
              <span class="flex items-center space-x-1.5">
                <span class="text-emerald-400">⚡ 工具调用:</span>
                <span class="px-1.5 py-0.5 rounded bg-emerald-500/20 text-emerald-300 font-mono">{{ evt.tool_name }}</span>
              </span>
              <span class="text-[10px] text-slate-500">{{ formatTime(evt.timestamp) }}</span>
            </div>
            <div v-if="evt.tool_args" class="text-slate-400 text-[11px] whitespace-pre-wrap bg-slate-950/80 p-2 rounded border border-slate-800 mt-1.5">
              {{ formatJson(evt.tool_args) }}
            </div>
          </div>

          <!-- Tool End -->
          <div v-else-if="evt.event_type === 'tool_end'" class="p-2.5 rounded-lg bg-slate-900/60 border border-slate-800 text-slate-300">
            <div class="flex items-center justify-between text-[11px]">
              <span class="text-slate-400">✓ 工具 [{{ evt.tool_name }}] 执行完成</span>
              <span class="text-[10px] text-slate-500">{{ formatTime(evt.timestamp) }}</span>
            </div>
            <div v-if="evt.tool_result" class="text-slate-400 text-[11px] whitespace-pre-wrap bg-slate-950 p-2 rounded border border-slate-800 mt-1 max-h-32 overflow-y-auto">
              {{ formatJson(evt.tool_result) }}
            </div>
          </div>

          <!-- Text Delta / Thinking -->
          <div v-else-if="evt.event_type === 'text_delta'" class="text-slate-200 whitespace-pre-wrap">
            {{ evt.message }}
          </div>

          <!-- Info / Agent Start / End -->
          <div v-else-if="evt.event_type === 'agent_start' || evt.event_type === 'agent_end' || evt.event_type === 'done'" class="text-emerald-400 font-semibold flex items-center space-x-1.5">
            <span>●</span>
            <span>{{ evt.message }}</span>
          </div>

          <!-- Error -->
          <div v-else-if="evt.event_type === 'error'" class="p-3 rounded-lg bg-red-500/10 border border-red-500/20 text-red-400">
            <span class="font-bold">❌ 异常: </span> {{ evt.message }}
          </div>

          <!-- Default Info -->
          <div v-else class="text-slate-400">
            <span class="text-slate-600">[{{ formatTime(evt.timestamp) }}]</span> {{ evt.message }}
          </div>
        </template>

        <!-- Static Logs fallback if viewing past execution -->
        <div v-if="rawLogs && events.length === 0" class="whitespace-pre-wrap text-slate-300">
          {{ rawLogs }}
        </div>
      </div>

      <!-- Footer -->
      <div class="px-6 py-3 border-t border-slate-800 flex items-center justify-between bg-slate-900/80 text-xs text-slate-400">
        <div>
          <span v-if="isRunning" class="flex items-center space-x-2 text-emerald-400">
            <svg class="animate-spin h-3.5 w-3.5" viewBox="0 0 24 24" fill="none">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
            </svg>
            <span>Pi Agent 正在通过 RPC 协议实时处理...</span>
          </span>
          <span v-else>
            执行已结束
          </span>
        </div>
        <button @click="close" class="px-4 py-1.5 rounded-lg text-sm bg-slate-800 text-slate-300 hover:bg-slate-700 transition-colors">
          关闭控制台
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onUnmounted, ref, watch } from 'vue';
import { api } from '../api/client';
import type { AgentLogEvent, Task, ToolCallRecord } from '../types';

const props = defineProps<{
  isOpen: boolean;
  task?: Task | null;
  executionId?: string | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'taskFinished'): void;
}>();

const events = ref<AgentLogEvent[]>([]);
const toolCalls = ref<ToolCallRecord[]>([]);
const currentTool = ref<string | null>(null);
const status = ref<'running' | 'success' | 'failed' | 'cancelled' | 'pending'>('running');
const rawLogs = ref<string>('');
const autoScroll = ref(true);
const copied = ref(false);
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

      // Load initial execution record
      try {
        const execution = await api.getExecution(execId as string);
        status.value = execution.status as any;
        rawLogs.value = execution.logs || '';
        if (execution.tool_calls) {
          try {
            toolCalls.value = JSON.parse(execution.tool_calls);
          } catch {
            // ignore
          }
        }
      } catch (err) {
        console.error('Failed to load initial execution:', err);
      }

      // Connect SSE if running
      if (unsubscribeSse) {
        unsubscribeSse();
        unsubscribeSse = null;
      }

      unsubscribeSse = api.subscribeExecutionEvents(
        execId as string,
        (evt: AgentLogEvent) => {
          events.value.push(evt);

          if (evt.event_type === 'tool_start') {
            currentTool.value = evt.tool_name || null;
            toolCalls.value.push({
              id: evt.execution_id + '-' + toolCalls.value.length,
              name: evt.tool_name || 'unknown',
              args: evt.tool_args,
              is_error: false,
              timestamp: evt.timestamp,
            });
          } else if (evt.event_type === 'tool_end') {
            currentTool.value = null;
          } else if (evt.event_type === 'done') {
            status.value = 'success';
            emit('taskFinished');
          } else if (evt.event_type === 'error') {
            status.value = 'failed';
            emit('taskFinished');
          } else if (evt.event_type === 'cancelled') {
            status.value = 'cancelled';
            emit('taskFinished');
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

async function abortTask() {
  if (!props.task) return;
  try {
    await api.abortTask(props.task.id);
    status.value = 'cancelled';
  } catch (err: any) {
    alert('取消失败: ' + (err.message || err));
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

function formatJson(val: any) {
  if (typeof val === 'string') return val;
  return JSON.stringify(val, null, 2);
}

function close() {
  emit('close');
}
</script>
