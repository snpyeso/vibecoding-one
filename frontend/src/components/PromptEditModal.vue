<template>
  <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-ink-900/60 backdrop-blur-sm">
    <div class="bg-paper-50 ink-card-lg max-w-xl w-full p-6 text-ink-900 relative">
      <button
        @click="close"
        class="absolute top-4 right-4 w-7 h-7 rounded-full ink-btn-sm bg-paper-100 flex items-center justify-center text-ink-700 hover:text-ink-900"
      >
        ✕
      </button>

      <div class="flex items-center space-x-3 mb-4 pb-2 border-b-2 border-ink-800">
        <div class="w-9 h-9 rounded-xl wash-ochre ink-card-sm flex items-center justify-center text-lg">
          📜
        </div>
        <div>
          <h3 class="text-base font-bold font-serif text-ink-900">
            {{ isEditing ? '编辑固定提示词' : '添加固定提示词' }}
          </h3>
          <p class="text-xs text-ink-500 font-mono">
            {{ ownerLabel }} • 自动参与四级继承装配
          </p>
        </div>
      </div>

      <div class="space-y-4">
        <div>
          <label class="block text-xs font-bold text-ink-800 mb-1.5">
            提示词内容
          </label>
          <textarea
            v-model="content"
            rows="10"
            placeholder="例如：【设计规范】必须采用模块化架构，所有改动需配套测试..."
            class="w-full p-3 text-xs ink-input font-sans leading-relaxed min-h-[12rem] resize-y"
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
          :disabled="!content.trim() || saving"
          class="px-4 py-1.5 text-xs ink-btn wash-ochre-btn font-bold text-ink-900"
        >
          {{ saving ? '保存中...' : '💾 保存提示词' }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import type { Prompt } from '../types';

const props = defineProps<{
  isOpen: boolean;
  prompt?: Prompt | null;
  ownerType: 'project' | 'requirement' | 'task';
  ownerId: string;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'save', content: string): void;
}>();

const content = ref('');
const saving = ref(false);

const isEditing = computed(() => !!props.prompt);

const ownerLabel = computed(() => {
  switch (props.ownerType) {
    case 'project':
      return '项目通用级';
    case 'requirement':
      return '需求规格级';
    case 'task':
      return '任务专属级';
    default:
      return '提示词';
  }
});

watch(
  () => props.prompt,
  (p) => {
    if (p) {
      content.value = p.content;
    } else {
      content.value = '';
    }
  },
  { immediate: true }
);

function save() {
  if (!content.value.trim()) return;
  emit('save', content.value.trim());
}

function close() {
  emit('close');
}
</script>
