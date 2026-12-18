import { describe, it, expect, vi, beforeEach } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { ROLE_PROJECT_COMPONENT_MANAGE, useAuthStore } from '@/stores/auth'
import { listUserRoles, login } from '@/backend/pkg/backend'

vi.mock('@/backend/pkg/backend', () => ({
  login: vi.fn<() => unknown>(),
  listUserRoles: vi.fn<() => unknown>(),
}))

describe('auth store', () => {
  beforeEach(() => {
    sessionStorage.clear()
    vi.clearAllMocks()
    setActivePinia(createPinia())
    vi.mocked(listUserRoles).mockResolvedValue(['Analytic', ROLE_PROJECT_COMPONENT_MANAGE])
  })

  it('stores the session and roles in sessionStorage for the current tab only', async () => {
    vi.mocked(login).mockResolvedValue({
      id: 'user-admin-main',
      tenant_id: 'tenant-main',
      name: 'Admin of Main Company',
      username: 'admin-main-company',
    } as never)

    const auth = useAuthStore()
    await auth.login('admin-main-company', 'Main Company')

    expect(login).toHaveBeenCalledWith('admin-main-company')
    expect(listUserRoles).toHaveBeenCalledWith('user-admin-main')
    expect(auth.session).toEqual({
      id: 'user-admin-main',
      tenantId: 'tenant-main',
      tenantTitle: 'Main Company',
      name: 'Admin of Main Company',
      username: 'admin-main-company',
      roles: ['Analytic', ROLE_PROJECT_COMPONENT_MANAGE],
    })
    expect(auth.hasRole(ROLE_PROJECT_COMPONENT_MANAGE)).toBe(true)
    expect(auth.hasRole('CreditRetire')).toBe(false)
    expect(JSON.parse(sessionStorage.getItem('carbon.session') ?? 'null')).toEqual(auth.session)

    // A reload in the same tab picks the session back up from sessionStorage.
    setActivePinia(createPinia())
    const restored = useAuthStore()
    expect(restored.session).toEqual(auth.session)
    expect(restored.hasRole(ROLE_PROJECT_COMPONENT_MANAGE)).toBe(true)
  })

  it('clears the session on logout', async () => {
    vi.mocked(login).mockResolvedValue({
      id: 'user-admin-main',
      tenant_id: 'tenant-main',
      name: 'Admin of Main Company',
      username: 'admin-main-company',
    } as never)

    const auth = useAuthStore()
    await auth.login('admin-main-company', 'Main Company')
    auth.logout()

    expect(auth.session).toBeNull()
    expect(sessionStorage.getItem('carbon.session')).toBeNull()
  })

  it('ignores a malformed stored session', () => {
    sessionStorage.setItem('carbon.session', '{not json')
    const auth = useAuthStore()
    expect(auth.session).toBeNull()
  })

  it('ignores a stored session without roles', () => {
    sessionStorage.setItem(
      'carbon.session',
      JSON.stringify({
        id: 'user-admin-main',
        tenantId: 'tenant-main',
        tenantTitle: 'Main Company',
        name: 'Admin of Main Company',
        username: 'admin-main-company',
      }),
    )
    const auth = useAuthStore()
    expect(auth.session).toBeNull()
  })
})
