<template>
  <header class="border-b border-slate-800 bg-slate-900/80 backdrop-blur sticky top-0 z-40">
    <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 flex items-center justify-between h-16">
      <!-- Brand / Logo -->
      <div class="flex items-center space-x-3">
        <router-link to="/" class="flex items-center space-x-2 group">
          <div class="w-9 h-9 rounded-lg bg-emerald-500/10 border border-emerald-500/30 flex items-center justify-center text-emerald-400 group-hover:scale-105 transition-transform shadow-lg shadow-emerald-500/10">
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 10V3L4 14h7v7l9-11h-7z" />
            </svg>
          </div>
          <div>
            <span class="font-bold text-lg text-slate-100 tracking-tight">Dev<span class="text-emerald-400">Forge</span></span>
            <span class="hidden sm:inline-block ml-2 text-xs text-slate-400 font-medium px-2 py-0.5 rounded bg-slate-800 border border-slate-700/60">智能研发工作台</span>
          </div>
        </router-link>
      </div>

      <!-- Navigation Tabs -->
      <nav class="hidden md:flex items-center space-x-1">
        <router-link
          v-for="item in navItems"
          :key="item.path"
          :to="item.path"
          class="px-3.5 py-2 rounded-lg text-sm font-medium transition-colors flex items-center space-x-1.5"
          :class="[
            $route.path === item.path
              ? 'bg-slate-800 text-emerald-400 shadow-sm border border-slate-700/60'
              : 'text-slate-300 hover:text-slate-100 hover:bg-slate-800/60'
          ]"
        >
          <span>{{ item.icon }}</span>
          <span>{{ item.label }}</span>
        </router-link>
      </nav>

      <!-- Active Project Selector & Status -->
      <div class="flex items-center space-x-3">
        <div v-if="appStore.projects.length > 0" class="flex items-center space-x-2 bg-slate-800/80 border border-slate-700/60 rounded-lg px-3 py-1.5 text-xs text-slate-300">
          <span class="text-slate-400">当前项目:</span>
          <select
            class="bg-transparent text-emerald-400 font-medium focus:outline-none cursor-pointer"
            :value="appStore.currentProject?.id"
            @change="handleProjectChange"
          >
            <option v-for="p in appStore.projects" :key="p.id" :value="p.id" class="bg-slate-900 text-slate-200">
              {{ p.name }}
            </option>
          </select>
        </div>

        <div class="hidden sm:flex items-center space-x-1.5 px-2.5 py-1 rounded-full bg-emerald-500/10 border border-emerald-500/20 text-xs text-emerald-400 font-medium">
          <span class="w-1.5 h-1.5 rounded-full bg-emerald-400 animate-pulse"></span>
          <span>Pi RPC 引擎已就绪</span>
        </div>
      </div>
    </div>
  </header>
</template>

<script setup lang="ts">
import { useAppStore } from '../stores/app';

const appStore = useAppStore();

const navItems = [
  { path: '/', label: '项目管理', icon: '🚀' },
  { path: '/requirements', label: '需求看板', icon: '📋' },
  { path: '/tasks', label: '任务工作台', icon: '⚡' },
  { path: '/prompt-pipeline', label: '提示词装配', icon: '🔍' },
  { path: '/settings', label: '系统设置', icon: '⚙️' },
];

function handleProjectChange(e: Event) {
  const target = e.target as HTMLSelectElement;
  const found = appStore.projects.find((p) => p.id === target.value);
  if (found) {
    appStore.setCurrentProject(found);
  }
}
</script>
