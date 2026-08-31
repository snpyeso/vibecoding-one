import { createRouter, createWebHistory } from 'vue-router';
import ProjectsView from '../views/ProjectsView.vue';
import RequirementsView from '../views/RequirementsView.vue';
import TasksView from '../views/TasksView.vue';
import PromptPipelineView from '../views/PromptPipelineView.vue';
import SettingsView from '../views/SettingsView.vue';

const routes = [
  {
    path: '/',
    name: 'Projects',
    component: ProjectsView,
  },
  {
    path: '/requirements',
    name: 'Requirements',
    component: RequirementsView,
  },
  {
    path: '/tasks',
    name: 'Tasks',
    component: TasksView,
  },
  {
    path: '/prompt-pipeline',
    name: 'PromptPipeline',
    component: PromptPipelineView,
  },
  {
    path: '/settings',
    name: 'Settings',
    component: SettingsView,
  },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

export default router;
