<template>
  <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/80 backdrop-blur-sm">
    <div class="bg-slate-900 border border-slate-800 rounded-xl shadow-2xl max-w-2xl w-full overflow-hidden flex flex-col max-h-[85vh]">
      <!-- Modal Header -->
      <div class="px-6 py-4 border-b border-slate-800 flex items-center justify-between bg-slate-900/50">
        <div class="flex items-center space-x-2">
          <span class="text-xl">🌿</span>
          <h3 class="text-lg font-semibold text-slate-100">Git 仓库状态信息</h3>
        </div>
        <button @click="close" class="text-slate-400 hover:text-slate-200 transition-colors p-1 rounded-lg hover:bg-slate-800">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
          </svg>
        </button>
      </div>

      <!-- Modal Body -->
      <div class="p-6 overflow-y-auto space-y-4">
        <div v-if="loading" class="flex items-center justify-center py-12 text-slate-400 space-x-2">
          <svg class="animate-spin h-5 w-5 text-emerald-400" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
            <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
            <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
          </svg>
          <span>正在检查 Git 仓库状态...</span>
        </div>

        <div v-else-if="error" class="p-4 rounded-lg bg-red-500/10 border border-red-500/20 text-red-400 text-sm">
          {{ error }}
        </div>

        <div v-else-if="gitInfo" class="space-y-4 text-sm">
          <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div class="bg-slate-800/60 p-3.5 rounded-lg border border-slate-700/50">
              <span class="text-xs text-slate-400 block mb-1">当前分支 (Current Branch)</span>
              <div class="flex items-center space-x-2">
                <span class="px-2 py-0.5 rounded bg-emerald-500/20 text-emerald-400 font-mono font-semibold">
                  {{ gitInfo.current_branch }}
                </span>
                <span v-if="gitInfo.is_clean" class="text-xs text-emerald-400 flex items-center space-x-1">
                  <span>✓</span> <span>工作区干净 (Clean)</span>
                </span>
                <span v-else class="text-xs text-amber-400 flex items-center space-x-1">
                  <span>!</span> <span>有未提交修改 (Dirty)</span>
                </span>
              </div>
            </div>

            <div class="bg-slate-800/60 p-3.5 rounded-lg border border-slate-700/50">
              <span class="text-xs text-slate-400 block mb-1">远端地址 (Remote URL)</span>
              <span class="font-mono text-slate-200 truncate block text-xs" :title="gitInfo.remote_url || '无'">
                {{ gitInfo.remote_url || '未关联远端 URL' }}
              </span>
            </div>
          </div>

          <div class="bg-slate-800/60 p-3.5 rounded-lg border border-slate-700/50">
            <span class="text-xs text-slate-400 block mb-1">最新提交 (Latest Commit)</span>
            <div class="font-mono text-xs text-emerald-400 mb-1">{{ gitInfo.latest_commit_hash }}</div>
            <div class="text-slate-200 text-sm font-medium">{{ gitInfo.latest_commit_message || '无提交信息' }}</div>
          </div>

          <div class="bg-slate-800/60 p-3.5 rounded-lg border border-slate-700/50">
            <div class="flex items-center justify-between mb-2">
              <span class="text-xs text-slate-400">变更文件列表 ({{ gitInfo.modified_files.length }})</span>
            </div>
            <div v-if="gitInfo.modified_files.length === 0" class="text-slate-500 text-xs py-2 italic">
              当前工作区无修改或待提交的文件
            </div>
            <ul v-else class="space-y-1 font-mono text-xs max-h-40 overflow-y-auto">
              <li
                v-for="file in gitInfo.modified_files"
                :key="file"
                class="px-2 py-1 rounded bg-slate-900/80 border border-slate-700/40 text-slate-300 flex items-center space-x-2"
              >
                <span class="text-amber-400">•</span>
                <span>{{ file }}</span>
              </li>
            </ul>
          </div>
        </div>
      </div>

      <!-- Modal Footer -->
      <div class="px-6 py-4 border-t border-slate-800 flex justify-end space-x-3 bg-slate-900/50">
        <button @click="close" class="px-4 py-2 rounded-lg text-sm text-slate-300 hover:bg-slate-800 transition-colors">
          关闭
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue';
import { api } from '../api/client';
import type { GitStatusInfo } from '../types';

const props = defineProps<{
  isOpen: boolean;
  projectId?: string;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const gitInfo = ref<GitStatusInfo | null>(null);
const loading = ref(false);
const error = ref<string | null>(null);

watch(
  () => props.isOpen,
  async (open) => {
    if (open && props.projectId) {
      loading.value = true;
      error.value = null;
      try {
        gitInfo.value = await api.getProjectGitStatus(props.projectId);
      } catch (err: any) {
        error.value = err.message || '获取 Git 状态失败';
      } finally {
        loading.value = false;
      }
    }
  }
);

function close() {
  emit('close');
}
</script>
