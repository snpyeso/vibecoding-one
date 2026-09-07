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
          📋
        </div>
        <div>
          <h3 class="text-base font-bold font-serif text-ink-900">
            添加新需求
          </h3>
          <p class="text-xs text-ink-500 font-mono">
            所属项目: {{ projectName }}
          </p>
        </div>
      </div>

      <!-- Optional AI Assist Control (Gap B) -->
      <div class="mb-4 p-3 rounded-xl bg-paper-100/90 ink-card-sm border border-wash-indigo-border space-y-2">
        <div class="flex items-center justify-between">
          <div class="flex items-center space-x-1.5 text-xs font-serif font-bold text-ink-900">
            <span>✨</span>
            <span>AI 辅助填写 / 拆解 (可选)</span>
          </div>
          <button
            type="button"
            @click="showAiAssist = !showAiAssist"
            class="text-[11px] font-serif px-2 py-0.5 rounded ink-btn-sm bg-paper-200 text-ink-700 hover:text-ink-900"
          >
            {{ showAiAssist ? '收起 AI 助手' : '展开 AI 辅助' }}
          </button>
        </div>

        <div v-if="showAiAssist" class="space-y-2 pt-1 text-xs">
          <p class="text-[11px] text-ink-600 font-serif leading-relaxed">
            输入一句话或需求简要想法，AI 将自动分析并填充标题、规格详情与验收标准：
          </p>
          <div class="flex gap-2">
            <input
              v-model="aiPrompt"
              type="text"
              placeholder="例如：实现基于 JWT 的用户身份认证与鉴权中间件..."
              class="flex-1 px-3 py-1.5 ink-input text-xs"
              @keyup.enter="generateWithAi"
              :disabled="aiLoading"
            />
            <button
              type="button"
              @click="generateWithAi"
              :disabled="!aiPrompt.trim() || aiLoading"
              class="px-3 py-1.5 text-xs ink-btn wash-indigo-btn font-bold flex items-center space-x-1 flex-shrink-0"
            >
              <span>{{ aiLoading ? '⏳' : '🤖' }}</span>
              <span>{{ aiLoading ? '分析中...' : '智能填写' }}</span>
            </button>
          </div>

          <div v-if="aiError" class="p-2 rounded-lg wash-terracotta text-[11px] text-wash-terracotta-text">
            ⚠️ {{ aiError }}
          </div>

          <div v-if="aiSamplePrompts.length > 0" class="p-2 rounded-lg bg-paper-50 border border-wash-indigo-border text-[11px] space-y-1">
            <div class="font-bold text-ink-800 flex items-center justify-between">
              <span>💡 推荐附带的需求专属提示词 ({{ aiSamplePrompts.length }} 条):</span>
              <button
                type="button"
                @click="aiSamplePrompts = []"
                class="text-ink-400 hover:text-ink-700 text-[10px]"
              >
                清除提示词
              </button>
            </div>
            <div v-for="(sp, idx) in aiSamplePrompts" :key="idx" class="text-ink-700 font-mono text-[10px] truncate">
              • {{ sp }}
            </div>
          </div>
        </div>
      </div>

      <div class="space-y-3.5 text-xs">
        <div>
          <label class="block font-bold text-ink-800 mb-1">需求标题 *</label>
          <input
            v-model="title"
            type="text"
            placeholder="例如：Pi Coding Agent RPC 协议驱动与工具链调用"
            class="w-full px-3 py-1.5 ink-input text-xs"
          />
        </div>

        <div class="grid grid-cols-2 gap-2">
          <div>
            <label class="block font-bold text-ink-800 mb-1">优先级</label>
            <select v-model="priority" class="w-full px-2 py-1.5 ink-input text-xs bg-white font-serif">
              <option value="high">🔥 高</option>
              <option value="medium">⚡ 中</option>
              <option value="low">🌱 低</option>
            </select>
          </div>
          <div>
            <label class="block font-bold text-ink-800 mb-1">状态</label>
            <select v-model="status" class="w-full px-2 py-1.5 ink-input text-xs bg-white font-serif">
              <option value="pending">⏳ 待办</option>
              <option value="in_progress">⚡ 进行中</option>
              <option value="completed">✓ 已完成</option>
            </select>
          </div>
        </div>

        <div>
          <label class="block font-bold text-ink-800 mb-1">需求详情与验收标准 *</label>
          <textarea
            v-model="content"
            rows="8"
            placeholder="列出功能要求、技术实现要点与验收标准..."
            class="w-full p-2.5 ink-input text-xs leading-relaxed resize-y font-sans min-h-[10rem]"
          ></textarea>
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
          :disabled="!title.trim() || !content.trim() || saving"
          class="px-4 py-1.5 text-xs ink-btn wash-indigo-btn font-bold text-ink-900"
        >
          {{ saving ? '创建中...' : '🌿 添加需求' }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { api } from '../api/client';
import type { CreateRequirementRequest } from '../types';
import { getErrorMessage } from '../utils/errors';

const props = defineProps<{
  isOpen: boolean;
  projectId: string;
  projectName: string;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'create', payload: CreateRequirementRequest & { initial_prompts?: string[] }): void;
}>();

const showAiAssist = ref(true);
const aiPrompt = ref('');
const aiLoading = ref(false);
const aiError = ref('');
const aiSamplePrompts = ref<string[]>([]);

const title = ref('');
const content = ref('');
const priority = ref('medium');
const status = ref('pending');
const saving = ref(false);

async function generateWithAi() {
  if (!aiPrompt.value.trim() || aiLoading.value) return;
  aiLoading.value = true;
  aiError.value = '';
  try {
    const res = await api.generateRequirementAi({
      project_id: props.projectId,
      prompt: aiPrompt.value.trim(),
    });
    if (res.title) title.value = res.title;
    if (res.content) content.value = res.content;
    if (res.priority) priority.value = res.priority;
    if (res.sample_prompts && res.sample_prompts.length > 0) {
      aiSamplePrompts.value = res.sample_prompts;
    }
  } catch (err) {
    aiError.value = getErrorMessage(err, 'AI 生成失败，请检查设置中的 API Key 或继续手动填写');
  } finally {
    aiLoading.value = false;
  }
}

function save() {
  if (!title.value.trim() || !content.value.trim()) return;
  emit('create', {
    project_id: props.projectId,
    title: title.value.trim(),
    content: content.value.trim(),
    priority: priority.value,
    status: status.value,
    initial_prompts: aiSamplePrompts.value.length > 0 ? aiSamplePrompts.value : undefined,
  });
  resetForm();
}

function resetForm() {
  title.value = '';
  content.value = '';
  priority.value = 'medium';
  status.value = 'pending';
  aiPrompt.value = '';
  aiError.value = '';
  aiSamplePrompts.value = [];
}

function close() {
  resetForm();
  emit('close');
}
</script>
