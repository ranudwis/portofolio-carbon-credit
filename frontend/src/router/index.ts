import { createRouter, createWebHistory } from 'vue-router'
import { modulePages, type ModuleName } from '@/navigation'
import { useAuthStore } from '@/stores/auth'

declare module 'vue-router' {
  interface RouteMeta {
    requiresAuth?: boolean
    title?: string
    module?: ModuleName
  }
}

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  scrollBehavior(_to, _from, savedPosition) {
    return savedPosition ?? { top: 0 }
  },
  routes: [
    {
      path: '/',
      name: 'login',
      component: () => import('@/views/LoginView.vue'),
    },
    {
      path: '/transcripts',
      name: 'transcripts',
      component: () => import('@/views/TranscriptsView.vue'),
      meta: { title: 'Transcript history' },
    },
    {
      path: '/portfolio',
      component: () => import('@/layouts/AdminLayout.vue'),
      meta: { requiresAuth: true },
      children: [
        {
          path: '',
          name: 'portfolio',
          component: () => import('@/views/admin/OverviewView.vue'),
          meta: { title: 'Overview' },
        },
        ...modulePages.map((page) => ({
          path: page.path,
          name: page.routeName,
          component: () => import('@/views/admin/ModulePlaceholderView.vue'),
          meta: { title: page.label, module: page.name },
        })),
      ],
    },
    {
      path: '/:pathMatch(.*)*',
      redirect: '/',
    },
  ],
})

router.beforeEach((to) => {
  const auth = useAuthStore()

  if (to.meta.requiresAuth && !auth.session) {
    return { name: 'login' }
  }

  if (to.name === 'login' && auth.session) {
    return { name: 'portfolio' }
  }

  return true
})

router.afterEach((to) => {
  const title = to.meta.title
  document.title = title ? `${title} · Carbon credit portfolio` : 'Carbon credit portfolio'
})

export default router
