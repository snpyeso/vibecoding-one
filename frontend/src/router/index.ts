import { createRouter, createWebHistory } from 'vue-router';
import CockpitView from '../views/CockpitView.vue';

const routes = [
  {
    path: '/',
    name: 'Cockpit',
    component: CockpitView,
  },
  {
    path: '/:pathMatch(.*)*',
    redirect: '/',
  },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

export default router;
