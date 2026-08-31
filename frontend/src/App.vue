<template>
  <div class="min-h-screen bg-slate-950 text-slate-100 flex flex-col selection:bg-emerald-500 selection:text-white">
    <!-- Navbar -->
    <Navbar />

    <!-- Main Content -->
    <main class="flex-1 max-w-7xl w-full mx-auto px-4 sm:px-6 lg:px-8 py-8">
      <router-view />
    </main>

    <!-- Footer -->
    <footer class="border-t border-slate-900 bg-slate-950/80 py-4 text-center text-xs text-slate-500">
      DevForge 敏捷研发工作台 &copy; 2026 | 基于 Vue 3 + TypeScript + Rust + SQLite + Pi Coding Agent (pi.dev / @earendil-works/pi-coding-agent)
    </footer>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from 'vue';
import Navbar from './components/Navbar.vue';
import { useAppStore } from './stores/app';

const appStore = useAppStore();

onMounted(async () => {
  await appStore.fetchProjects();
  await appStore.fetchSettings();
});
</script>
