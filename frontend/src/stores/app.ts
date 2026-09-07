import { defineStore } from 'pinia';
import { ref } from 'vue';
import { api } from '../api/client';
import type { MaskedSettings, Project } from '../types';
import { getErrorMessage } from '../utils/errors';

export const useAppStore = defineStore('app', () => {
  const projects = ref<Project[]>([]);
  const currentProject = ref<Project | null>(null);
  const settings = ref<MaskedSettings | null>(null);
  const loading = ref(false);
  const error = ref<string | null>(null);

  async function fetchProjects() {
    try {
      loading.value = true;
      const data = await api.listProjects();
      projects.value = data;
      if (data.length > 0 && !currentProject.value) {
        currentProject.value = data[0];
      }
    } catch (err) {
      error.value = getErrorMessage(err, '获取项目列表失败');
    } finally {
      loading.value = false;
    }
  }

  async function fetchSettings() {
    try {
      const data = await api.getSettings();
      settings.value = data;
    } catch (err) {
      console.error('获取设置失败:', err);
    }
  }

  function setCurrentProject(project: Project) {
    currentProject.value = project;
  }

  return {
    projects,
    currentProject,
    settings,
    loading,
    error,
    fetchProjects,
    fetchSettings,
    setCurrentProject,
  };
});
