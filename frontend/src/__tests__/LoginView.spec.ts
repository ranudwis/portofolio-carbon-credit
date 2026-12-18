import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createRouter, createMemoryHistory } from 'vue-router'
import LoginView from '@/views/LoginView.vue'
import { useAuthStore } from '@/stores/auth'
import {
  listTenants,
  listUsers,
  listUserRoles,
  login,
  resetDatabase,
  seed,
} from '@/backend/pkg/backend'

vi.mock('@/backend/pkg/backend', () => ({
  listTenants: vi.fn<() => unknown>(),
  listUsers: vi.fn<() => unknown>(),
  listUserRoles: vi.fn<() => unknown>(),
  login: vi.fn<() => unknown>(),
  resetDatabase: vi.fn<() => unknown>(),
  seed: vi.fn<() => unknown>(),
}))

const tenants = [
  { id: 'tenant-main', title: 'Main Company' },
  { id: 'tenant-polluting', title: 'Polluting Company' },
]

const usersByTenant: Record<
  string,
  Array<{ id: string; tenant_id: string; name: string; username: string }>
> = {
  'tenant-main': [
    {
      id: 'user-admin-main',
      tenant_id: 'tenant-main',
      name: 'Admin of Main Company',
      username: 'admin-main-company',
    },
  ],
  'tenant-polluting': [
    {
      id: 'user-admin-polluting',
      tenant_id: 'tenant-polluting',
      name: 'Admin of Polluting Company',
      username: 'admin-polluting-company',
    },
  ],
}

async function mountLogin() {
  const pinia = createPinia()
  setActivePinia(pinia)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'login', component: LoginView },
      { path: '/transcripts', name: 'transcripts', component: { template: '<div />' } },
      { path: '/portfolio', name: 'portfolio', component: { template: '<div />' } },
    ],
  })
  await router.push('/')
  await router.isReady()
  const wrapper = mount(LoginView, {
    global: { plugins: [pinia, router] },
  })
  await flushPromises()
  return { wrapper, router }
}

describe('LoginView', () => {
  beforeEach(() => {
    sessionStorage.clear()
    vi.clearAllMocks()
    vi.mocked(listTenants).mockResolvedValue(tenants as never)
    vi.mocked(listUsers).mockImplementation(async (tenantId: string) => {
      return (usersByTenant[tenantId] ?? []) as never
    })
    vi.mocked(seed).mockResolvedValue(undefined)
    vi.mocked(resetDatabase).mockResolvedValue(undefined)
    vi.mocked(listUserRoles).mockResolvedValue(['Analytic', 'ProjectComponentManage'])
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('explains the app and lists tenants with their users', async () => {
    const { wrapper } = await mountLogin()

    const heading = wrapper.get('h1')
    expect(heading.text()).toContain('Carbon credit')
    expect(heading.text()).toContain('portfolio')

    const text = wrapper.text()
    expect(text).toContain('full-stack portfolio app')
    expect(text).toContain('Rust compiled to WebAssembly')
    expect(text).toContain('does not sync across devices or browsers')
    expect(text).toContain('Login is kept in this tab only')

    const link = wrapper.get('a.github-link')
    expect(link.attributes('href')).toBe('https://github.com/ranudwis/portofolio-carbon-credit')
    expect(link.attributes('target')).toBe('_blank')
    expect(link.attributes('rel')).toContain('noopener')

    const transcriptLink = wrapper.get('a.transcript-link')
    expect(transcriptLink.text()).toContain('View transcript history')
    expect(transcriptLink.attributes('href')).toBe('/transcripts')

    expect(wrapper.findAll('.tenant__name').map((node) => node.text())).toEqual([
      'Main Company',
      'Polluting Company',
    ])
    expect(wrapper.findAll('button.user').map((node) => node.text())).toEqual([
      expect.stringContaining('admin-main-company'),
      expect.stringContaining('admin-polluting-company'),
    ])
  })

  it('signs in on username click and opens the session immediately', async () => {
    vi.mocked(login).mockResolvedValue({
      id: 'user-admin-main',
      tenant_id: 'tenant-main',
      name: 'Admin of Main Company',
      username: 'admin-main-company',
    } as never)

    const { wrapper, router } = await mountLogin()
    const firstUser = wrapper.get('button.user')

    await firstUser.trigger('click')
    await flushPromises()

    expect(login).toHaveBeenCalledWith('admin-main-company')
    expect(listUserRoles).toHaveBeenCalledWith('user-admin-main')
    expect(useAuthStore().session).toEqual({
      id: 'user-admin-main',
      tenantId: 'tenant-main',
      tenantTitle: 'Main Company',
      name: 'Admin of Main Company',
      username: 'admin-main-company',
      roles: ['Analytic', 'ProjectComponentManage'],
    })
    expect(JSON.parse(sessionStorage.getItem('carbon.session') ?? 'null')).toMatchObject({
      username: 'admin-main-company',
      tenantTitle: 'Main Company',
    })
    expect(router.currentRoute.value.name).toBe('portfolio')
  })

  it('shows an error and stays on the login page when login fails', async () => {
    vi.mocked(login).mockRejectedValue({ status: 404, message: 'user not found' })

    const { wrapper, router } = await mountLogin()
    await wrapper.get('button.user').trigger('click')
    await flushPromises()

    expect(wrapper.get('.signin-error').text()).toContain('user not found')
    expect(router.currentRoute.value.name).toBe('login')
    expect(useAuthStore().session).toBeNull()
    expect(sessionStorage.getItem('carbon.session')).toBeNull()
  })

  it('offers to seed demo data when the register is empty', async () => {
    vi.mocked(listTenants).mockResolvedValue([] as never)

    const { wrapper } = await mountLogin()
    expect(wrapper.text()).toContain('No demo accounts in this browser')

    vi.mocked(listTenants).mockResolvedValue(tenants as never)
    await wrapper.get('.text-button').trigger('click')
    await flushPromises()

    expect(seed).toHaveBeenCalled()
    expect(wrapper.text()).toContain('admin-main-company')
  })

  it('resets the database through the backend endpoint and reloads the register', async () => {
    const { wrapper } = await mountLogin()
    expect(listTenants).toHaveBeenCalledTimes(1)

    await wrapper.get('.reset-button').trigger('click')
    await flushPromises()

    expect(resetDatabase).toHaveBeenCalledTimes(1)
    expect(listTenants).toHaveBeenCalledTimes(2)
    expect(wrapper.text()).toContain('admin-main-company')
  })
})
