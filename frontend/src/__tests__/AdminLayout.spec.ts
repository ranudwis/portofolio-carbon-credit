import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import OpenVue from 'openvue/config'
import AdminLayout from '@/layouts/AdminLayout.vue'
import OverviewView from '@/views/admin/OverviewView.vue'
import ModulePlaceholderView from '@/views/admin/ModulePlaceholderView.vue'
import { modulePages } from '@/navigation'
import { useAuthStore } from '@/stores/auth'
import { ClearingPreset } from '@/theme'

vi.mock('@/backend/pkg/backend', () => ({
  login: vi.fn<() => unknown>(),
}))

const session = {
  id: 'user-admin-main',
  tenantId: 'tenant-main',
  tenantTitle: 'Main Company',
  name: 'Admin of Main Company',
  username: 'admin-main-company',
}

async function mountAdmin() {
  const pinia = createPinia()
  setActivePinia(pinia)
  const auth = useAuthStore()
  auth.session = { ...session }

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/',
        name: 'login',
        component: { template: '<div>Login</div>' },
      },
      {
        path: '/transcripts',
        name: 'transcripts',
        component: { template: '<div>Transcripts</div>' },
      },
      {
        path: '/portfolio',
        component: AdminLayout,
        children: [
          { path: '', name: 'portfolio', component: OverviewView },
          ...modulePages.map((page) => ({
            path: page.path,
            name: page.routeName,
            component: ModulePlaceholderView,
          })),
        ],
      },
    ],
  })

  await router.push('/portfolio')
  await router.isReady()

  const wrapper = mount(AdminLayout, {
    attachTo: document.body,
    global: {
      plugins: [
        pinia,
        router,
        [
          OpenVue,
          {
            ripple: false,
            theme: { preset: ClearingPreset, options: { darkModeSelector: 'none' } },
          },
        ],
      ],
    },
  })
  await flushPromises()

  return { wrapper, router, auth }
}

describe('AdminLayout', () => {
  beforeEach(() => {
    sessionStorage.clear()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('renders the counter-book shell with real session facts and OpenVue controls', async () => {
    const { wrapper } = await mountAdmin()

    expect(wrapper.get('h1').text()).toBe('Overview')
    expect(wrapper.text()).toContain('Main Company')
    expect(wrapper.text()).toContain('Admin of Main Company')
    expect(wrapper.text()).toContain('admin-main-company')

    const nav = wrapper.get('nav[aria-label="Workspace sections"]')
    expect(nav.findAll('a.nav-link').map((link) => link.text().trim())).toEqual([
      'Overview',
      'Projects',
      'Data',
      'Reports',
      'Accounts',
      'Transactions',
      'Members',
      'Settings',
    ])
    expect(nav.get('a[aria-current="page"]').text()).toContain('Overview')

    expect(wrapper.findAll('.index-row')).toHaveLength(modulePages.length)
    expect(wrapper.get('.overview').text()).toContain('7 sections / 0 wired')
    expect(wrapper.get('.sidebar').text()).toContain(
      'This project is designed by me and developed by an LLM.',
    )
    expect(wrapper.get('.sidebar a.sidebar__link[href="/transcripts"]').text()).toContain(
      'Transcript history',
    )
    const githubLink = wrapper.get('.sidebar a.sidebar__link[target="_blank"]')
    expect(githubLink.attributes('href')).toBe(
      'https://github.com/ranudwis/portofolio-carbon-credit',
    )
    expect(githubLink.text()).toContain('View source on GitHub')
    expect(wrapper.find('.p-card').exists()).toBe(true)
    expect(wrapper.find('.p-breadcrumb').exists()).toBe(true)
    expect(wrapper.find('.p-avatar').exists()).toBe(true)
  })

  it('opens a reserved section from the register index and returns to overview', async () => {
    const { wrapper, router } = await mountAdmin()

    await wrapper.findAll('.index-row')[0]!.trigger('click')
    await flushPromises()

    expect(router.currentRoute.value.name).toBe('projects')
    expect(router.currentRoute.value.path).toBe('/portfolio/projects')
    expect(wrapper.get('h1').text()).toBe('Projects')
    expect(wrapper.text()).toContain('No screen is wired here yet.')
    expect(wrapper.get('.reserved-mark').text()).toBe('Reserved')
    expect(wrapper.get('.crumb--current').text()).toBe('Projects')
    expect(
      wrapper.get('nav[aria-label="Workspace sections"] a[aria-current="page"]').text(),
    ).toContain('Projects')

    await wrapper.get('.back-button').trigger('click')
    await flushPromises()

    expect(router.currentRoute.value.name).toBe('portfolio')
    expect(wrapper.get('h1').text()).toBe('Overview')
  })

  it('signs out from the account menu and clears the tab session', async () => {
    const { wrapper, router, auth } = await mountAdmin()

    await wrapper.get('.account-trigger').trigger('click')
    await flushPromises()

    const menu = document.body.querySelector('.account-menu')
    expect(menu?.textContent).toContain('Admin of Main Company')

    const signOut = Array.from(document.body.querySelectorAll('.p-menu-item-content')).find(
      (item) => item.textContent?.includes('Sign out'),
    )
    expect(signOut).toBeTruthy()
    ;(signOut as HTMLElement).click()
    await flushPromises()

    expect(auth.session).toBeNull()
    expect(sessionStorage.getItem('carbon.session')).toBeNull()
    expect(router.currentRoute.value.name).toBe('login')
  })

  it('opens the navigation drawer and switches section from it', async () => {
    const { wrapper, router } = await mountAdmin()

    await wrapper.get('.topbar__menu').trigger('click')
    await flushPromises()

    const drawer = document.body.querySelector('.admin-drawer')
    expect(drawer).toBeTruthy()
    const dataLink = Array.from(drawer!.querySelectorAll('a.nav-link')).find((link) =>
      link.textContent?.includes('Data'),
    )
    expect(dataLink).toBeTruthy()
    ;(dataLink as HTMLElement).click()
    await flushPromises()

    expect(router.currentRoute.value.name).toBe('data')
    expect(wrapper.get('h1').text()).toBe('Data')
  })
})
