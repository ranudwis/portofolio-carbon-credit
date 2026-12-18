import { ref } from 'vue'
import { defineStore } from 'pinia'
import { login as backendLogin } from '@/backend/pkg/backend'

export interface SessionUser {
  id: string
  tenantId: string
  tenantTitle: string
  name: string
  username: string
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
      typeof (parsed as SessionUser).username === 'string'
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
    const next: SessionUser = {
      id: user.id,
      tenantId: user.tenant_id,
      tenantTitle,
      name: user.name,
      username: user.username,
    }
    session.value = next
    writeSession(next)
    return next
  }

  function logout() {
    session.value = null
    writeSession(null)
  }

  return { session, login, logout }
})
