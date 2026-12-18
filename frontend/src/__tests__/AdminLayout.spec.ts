import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import OpenVue from 'openvue/config'
import AdminLayout from '@/layouts/AdminLayout.vue'
import OverviewView from '@/views/admin/OverviewView.vue'
import ModulePlaceholderView from '@/views/admin/ModulePlaceholderView.vue'
import { modulePages } from '@/navigation'
import { ROLE_PROJECT_COMPONENT_MANAGE, useAuthStore } from '@/stores/auth'
import { ClearingPreset } from '@/theme'

const backendMocks = vi.hoisted(() => ({
  login: vi.fn<() => unknown>(),
  listUserRoles: vi.fn<() => unknown>(),
  getOverview: vi.fn<() => unknown>(),
  listProjectMap: vi.fn<() => unknown>(),
}))

vi.mock('@/backend/pkg/backend', () => ({
  login: backendMocks.login,
  listUserRoles: backendMocks.listUserRoles,
  getOverview: backendMocks.getOverview,
  listProjectMap: backendMocks.listProjectMap,
}))

const session = {
  id: 'user-admin-main',
  tenantId: 'tenant-main',
  tenantTitle: 'Main Company',
  name: 'Admin of Main Company',
  username: 'admin-main-company',
}

const allRoles = [
  'Analytic',
  'ReportCreate',
  'CreditMoveToOtherTenant',
  'CreditRetire',
  'IssuanceCreate',
  ROLE_PROJECT_COMPONENT_MANAGE,
]

const overviewFixture = {
  holding_total: 250,
  retired_total: 100,
  holding_lots: [
    {
      project_id: 'project-dummy-forestation',
      project_name: 'Dummy Forestation',
      project_component_id: 'component-forest-1',
      project_component_name: 'Dummy Forestation Component 1',
      carbon_category_id: 'category-removal',
      carbon_category_name: 'removal',
      vintage: '2026-12-17T18:00:00+07:00',
      report_id: 'report-2026-12',
      period_start: '2026-12-01',
      period_end: '2026-12-31',
      amount: 250,
    },
  ],
  retired_lots: [
    {
      project_id: 'project-dummy-forestation',
      project_name: 'Dummy Forestation',
      project_component_id: 'component-forest-1',
      project_component_name: 'Dummy Forestation Component 1',
      carbon_category_id: 'category-removal',
      carbon_category_name: 'removal',
      vintage: '2026-12-17T18:00:00+07:00',
      report_id: 'report-2026-12',
      period_start: '2026-12-01',
      period_end: '2026-12-31',
      amount: 100,
    },
  ],
  events: [
    {
      id: 'event-issuance',
      created: '2026-11-17T18:00:00+07:00',
      kind: 'issuance',
      counterparty: '',
      report_id: 'report-2026-11',
      period_start: '2026-11-01',
      period_end: '2026-11-30',
      holding_delta: 1000,
      retired_delta: 0,
      holding_balance: 1000,
      retired_balance: 0,
      lines: [
        {
          id: 'line-1',
          project_component_id: 'component-forest-1',
          project_component_name: 'Dummy Forestation Component 1',
          holding_delta: 1000,
          retired_delta: 0,
        },
        {
          id: 'line-2',
          project_component_id: 'component-forest-2',
          project_component_name: 'Dummy Forestation Component 2',
          holding_delta: 0,
          retired_delta: 0,
        },
      ],
    },
    {
      id: 'event-transfer',
      created: '2026-12-17T18:05:00+07:00',
      kind: 'transfer',
      counterparty: 'Polluting Company',
      report_id: undefined,
      period_start: undefined,
      period_end: undefined,
      holding_delta: -650,
      retired_delta: 0,
      holding_balance: 350,
      retired_balance: 0,
      lines: [
        {
          id: 'line-3',
          project_component_id: 'component-forest-1',
          project_component_name: 'Dummy Forestation Component 1',
          holding_delta: -650,
          retired_delta: 0,
        },
        {
          id: 'line-4',
          project_component_id: 'component-forest-2',
          project_component_name: 'Dummy Forestation Component 2',
          holding_delta: 0,
          retired_delta: 0,
        },
      ],
    },
    {
      id: 'event-retirement',
      created: '2026-12-17T18:10:00+07:00',
      kind: 'retirement',
      counterparty: '',
      report_id: undefined,
      period_start: undefined,
      period_end: undefined,
      holding_delta: -100,
      retired_delta: 100,
      holding_balance: 250,
      retired_balance: 100,
      lines: [
        {
          id: 'line-5',
          project_component_id: 'component-forest-1',
          project_component_name: 'Dummy Forestation Component 1',
          holding_delta: -100,
          retired_delta: 100,
        },
        {
          id: 'line-6',
          project_component_id: 'component-forest-2',
          project_component_name: 'Dummy Forestation Component 2',
          holding_delta: 0,
          retired_delta: 0,
        },
      ],
    },
  ],
}

const mapFixture = [
  {
    id: 'component-forest-1',
    project_id: 'project-dummy-forestation',
    project_name: 'Dummy Forestation',
    name: 'Dummy Forestation Component 1',
    carbon_category_id: 'category-removal',
    carbon_category_name: 'removal',
    area: [
      { lat: -2.78, lng: 111.92 },
      { lat: -2.78, lng: 111.98 },
      { lat: -2.73, lng: 111.98 },
      { lat: -2.73, lng: 111.92 },
    ],
  },
]

async function mountAdmin(options: { roles?: string[] } = {}) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const auth = useAuthStore()
  auth.session = { ...session, roles: options.roles ?? allRoles }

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
    vi.clearAllMocks()
    backendMocks.getOverview.mockResolvedValue(overviewFixture as never)
    backendMocks.listProjectMap.mockResolvedValue(mapFixture as never)
    backendMocks.listUserRoles.mockResolvedValue(allRoles)
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('renders the credit overview with real session facts and OpenVue controls', async () => {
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

    expect(wrapper.get('.position').text()).toContain('Credit position')
    expect(wrapper.findAll('.position__col')).toHaveLength(2)
    expect(wrapper.findAll('.position__value').map((node) => node.text())).toEqual(['250', '100'])
    const band = wrapper.get('.position__band').text()
    expect(band).toContain('Holding credit')
    expect(band).toContain('Retired credit')
    expect(band).toContain('Dummy Forestation · Dummy Forestation Component 1')
    expect(band).toContain('Vintage Dec 2026')

    expect(wrapper.find('.credit-chart svg').exists()).toBe(true)
    expect(wrapper.findAll('.event')).toHaveLength(3)
    const events = wrapper.get('.events').text()
    expect(events).toContain('Issuance · November 2026 report')
    expect(events).toContain('Transfer to Polluting Company')
    expect(events).toContain('Retirement')
    expect(events).toContain('+1,000')
    expect(events).toContain('−650')

    expect(wrapper.get('.project-map').text()).toContain('Project map')
    expect(wrapper.get('.project-map').text()).toContain('OpenStreetMap')
    expect(wrapper.findAll('.area-map')).toHaveLength(1)
    expect(wrapper.get('.area-map').text()).toContain('Dummy Forestation Component 1')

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
    expect(wrapper.find('.p-breadcrumb').exists()).toBe(true)
    expect(wrapper.find('.p-avatar').exists()).toBe(true)
    expect(backendMocks.listProjectMap).toHaveBeenCalledWith('tenant-main')
  })

  it('hides the project map when the user lacks ProjectComponentManage', async () => {
    const { wrapper } = await mountAdmin({ roles: ['Analytic', 'CreditRetire'] })

    expect(wrapper.get('.position').text()).toContain('Credit position')
    expect(wrapper.find('.project-map').exists()).toBe(false)
    expect(wrapper.find('.area-map').exists()).toBe(false)
    expect(backendMocks.listProjectMap).not.toHaveBeenCalled()
  })

  it('opens a reserved section from the navigation and returns to overview', async () => {
    const { wrapper, router } = await mountAdmin()

    const projectsLink = wrapper
      .get('nav[aria-label="Workspace sections"]')
      .findAll('a.nav-link')
      .find((link) => link.text().includes('Projects'))!
    await projectsLink.trigger('click')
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
    expect(wrapper.get('.position').text()).toContain('Credit position')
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
