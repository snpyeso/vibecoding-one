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
        <div class="w-9 h-9 rounded-xl wash-sage ink-card-sm flex items-center justify-center text-lg">
          ✍️
        </div>
        <div>
          <h3 class="text-base font-bold font-serif text-ink-900">
            新建任务
          </h3>
          <p class="text-xs text-ink-500 font-mono">
            所属需求: {{ requirementTitle }}
          </p>
        </div>
      </div>

      <div class="space-y-3.5 text-xs">
        <div>
          <label class="block font-bold text-ink-800 mb-1">任务标题 *</label>
          <input
            v-model="title"
            type="text"
            placeholder="例如：实现 Pi Coding Agent RPC 交互与工具链事件监听"
            class="w-full px-3 py-1.5 ink-input text-xs"
          />
        </div>

        <div class="space-y-2">
          <div>
            <label class="block font-bold text-ink-800 mb-1">任务类型</label>
            <div class="grid grid-cols-2 gap-1.5">
              <button
                type="button"
                @click="taskType = 'develop'"
                :class="[
                  'p-1.5 rounded-lg ink-btn-sm text-xs flex items-center justify-center space-x-1',
                  taskType === 'develop' ? 'wash-sage-btn font-bold' : 'bg-paper-100 text-ink-600'
                ]"
              >
                <span>🌿</span>
                <span>开发</span>
              </button>
              <button
                type="button"
                @click="taskType = 'test'"
                :class="[
                  'p-1.5 rounded-lg ink-btn-sm text-xs flex items-center justify-center space-x-1',
                  taskType === 'test' ? 'wash-terracotta-btn font-bold' : 'bg-paper-100 text-ink-600'
                ]"
              >
                <span>🧪</span>
                <span>测试</span>
              </button>
            </div>
          </div>

          <!-- Target Repositories Selection with Checkboxes (Multi-Git) -->
          <div>
            <div class="flex items-center justify-between mb-1">
              <label class="block font-bold text-ink-800">目标代码库 (支持多选)</label>
              <div class="space-x-2 text-[10px] text-ink-600">
                <button
                  type="button"
                  @click="selectAllRepos"
                  class="hover:underline font-mono text-ink-800"
                >
                  全选
                </button>
                <span>|</span>
                <button
                  type="button"
                  @click="selectedRepoIds = []"
                  class="hover:underline font-mono text-ink-800"
                >
                  清空
                </button>
              </div>
            </div>
            
            <div class="p-2 rounded-lg bg-paper-100 border border-ink-300 space-y-1.5 max-h-32 overflow-y-auto">
              <label
                v-for="r in repos"
                :key="r.id"
                class="flex items-center space-x-2 p-1 rounded hover:bg-paper-200 cursor-pointer text-xs font-mono select-none"
              >
                <input
                  type="checkbox"
                  :value="r.id"
                  v-model="selectedRepoIds"
                  class="rounded border-ink-400 text-ink-800 focus:ring-0"
                />
                <span class="font-bold text-ink-900">[{{ r.label }}]</span>
                <span class="text-ink-600 truncate text-[11px]">{{ r.local_dir }}</span>
                <span v-if="r.is_default" class="text-[9px] px-1 py-0.2 rounded bg-paper-300 text-ink-700">默认</span>
              </label>
            </div>
          </div>
        </div>

        <div>
          <label class="block font-bold text-ink-800 mb-1">任务说明与目标 *</label>
          <textarea
            v-model="description"
            rows="4"
            placeholder="简述任务要完成的工程代码或测试目标..."
            class="w-full p-2.5 ink-input text-xs leading-relaxed resize-y font-sans min-h-[5.5rem]"
          ></textarea>
        </div>

        <div>
          <label class="block font-bold text-ink-800 mb-1">初始附加输入 (可选)</label>
          <textarea
            v-model="userInput"
            rows="3"
            placeholder="执行时的初始输入提示或专项要求..."
            class="w-full p-2.5 ink-input text-xs resize-y font-sans leading-relaxed min-h-[4.5rem]"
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
          :disabled="!title.trim() || !description.trim() || saving"
          class="px-4 py-1.5 text-xs ink-btn wash-sage-btn font-bold text-ink-900"
        >
          {{ saving ? '创建中...' : '🌿 添加任务' }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue';
import type { CreateTaskRequest, ProjectRepo } from '../types';

const props = defineProps<{
  isOpen: boolean;
  projectId: string;
  requirementId: string;
  requirementTitle: string;
  repos?: ProjectRepo[];
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'create', payload: CreateTaskRequest): void;
}>();

const title = ref('');
const taskType = ref('develop');
const selectedRepoIds = ref<string[]>([]);
const description = ref('');
const userInput = ref('');
const saving = ref(false);

watch(
  () => props.repos,
  (r) => {
    if (r && r.length > 0) {
      selectedRepoIds.value = r.map((item) => item.id);
    } else {
      selectedRepoIds.value = [];
    }
  },
  { immediate: true }
);

function selectAllRepos() {
  if (props.repos) {
    selectedRepoIds.value = props.repos.map((r) => r.id);
  }
}

function save() {
  if (!title.value.trim() || !description.value.trim()) return;
  emit('create', {
    project_id: props.projectId,
    requirement_id: props.requirementId,
    repo_ids: selectedRepoIds.value.length > 0 ? selectedRepoIds.value : undefined,
    title: title.value.trim(),
    task_type: taskType.value,
    description: description.value.trim(),
    user_input: userInput.value.trim() || undefined,
  });
  title.value = '';
  description.value = '';
  userInput.value = '';
}

function close() {
  emit('close');
}
</script>
