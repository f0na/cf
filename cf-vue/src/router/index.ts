import { createRouter, createWebHistory } from 'vue-router'
import { useAuthStore } from '@/stores/auth'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      name: 'home',
      component: () => import('@/views/HomeView.vue'),
    },
    {
      path: '/login',
      name: 'login',
      component: () => import('@/views/LoginView.vue'),
      meta: { guest: true },
    },
    {
      path: '/register',
      name: 'register',
      component: () => import('@/views/RegisterView.vue'),
      meta: { guest: true },
    },
  ],
})

router.beforeEach(async (to) => {
  const authStore = useAuthStore()

  // 如果有 token 但没有用户信息，尝试获取
  if (authStore.token && !authStore.user) {
    await authStore.fetchUser()
  }

  // 如果已登录，不允许访问登录/注册页
  if (to.meta.guest && authStore.isLoggedIn) {
    return '/'
  }
})

export default router