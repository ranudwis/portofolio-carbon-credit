import { ref } from 'vue'
import { defineStore } from 'pinia'
import { listUserRoles, login as backendLogin } from '@/backend/pkg/backend'

export const ROLE_PROJECT_COMPONENT_MANAGE = 'ProjectComponentManage'

export interface SessionUser {
  id: string
  tenantId: string
  tenantTitle: string
  name: string
  username: string
  roles: string[]
}

const SESSION_KEY = 'carbon.session'

function readSession(): SessionUser | null {
  try {
    const raw = sessionStorage.getItem(SESSION_KEY)
    if (!raw) return null
    const parsed: unknown = JSON.parse(raw)
    if (
      typeof parsed === 'object' &&
      parsed !== null &&
      typeof (parsed as SessionUser).id === 'string' &&
      typeof (parsed as SessionUser).tenantId === 'string' &&
      typeof (parsed as SessionUser).tenantTitle === 'string' &&
      typeof (parsed as SessionUser).name === 'string' &&
      typeof (parsed as SessionUser).username === 'string' &&
      Array.isArray((parsed as SessionUser).roles) &&
      (parsed as SessionUser).roles.every((role) => typeof role === 'string')
    ) {
      return parsed as SessionUser
    }
    return null
  } catch {
    return null
  }
}

function writeSession(session: SessionUser | null) {
  try {
    if (session) {
      sessionStorage.setItem(SESSION_KEY, JSON.stringify(session))
    } else {
      sessionStorage.removeItem(SESSION_KEY)
    }
  } catch {
    // Storage can be unavailable; the session still lives in memory for this tab.
  }
}

export const useAuthStore = defineStore('auth', () => {
  const session = ref<SessionUser | null>(readSession())

  async function login(username: string, tenantTitle: string): Promise<SessionUser> {
    const user = await backendLogin(username)
    const roles = await listUserRoles(user.id)
    const next: SessionUser = {
      id: user.id,
      tenantId: user.tenant_id,
      tenantTitle,
      name: user.name,
      username: user.username,
      roles,
    }
    session.value = next
    writeSession(next)
    return next
  }

  function logout() {
    session.value = null
    writeSession(null)
  }

  function hasRole(role: string): boolean {
    return session.value?.roles.includes(role) ?? false
  }

  return { session, login, logout, hasRole }
})
