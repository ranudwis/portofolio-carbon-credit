<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import BrandMark from '@/components/BrandMark.vue'
import GuillocheSeal from '@/components/GuillocheSeal.vue'
import { listTenants, listUsers, resetDatabase, seed } from '@/backend/pkg/backend'
import { useAuthStore } from '@/stores/auth'

interface UserRow {
  id: string
  name: string
  username: string
}

interface TenantGroup {
  id: string
  title: string
  users: UserRow[]
}

const GITHUB_URL = 'https://github.com/ranudwis/portofolio-carbon-credit'

const router = useRouter()
const auth = useAuthStore()

const groups = ref<TenantGroup[]>([])
const loading = ref(true)
const loadError = ref<string | null>(null)
const seeding = ref(false)
const resetting = ref(false)
const signingIn = ref<string | null>(null)
const signInError = ref<string | null>(null)

function describeError(error: unknown): string {
  if (typeof error === 'object' && error !== null) {
    const candidate = error as { message?: unknown }
    if (typeof candidate.message === 'string' && candidate.message.trim()) {
      return candidate.message
    }
  }
  if (typeof error === 'string' && error.trim()) return error
  return 'Something went wrong while reading the local database.'
}

async function loadRegister() {
  loading.value = true
  loadError.value = null
  try {
    const tenants = await listTenants()
    const next: TenantGroup[] = []
    for (const tenant of tenants) {
      const users = await listUsers(tenant.id)
      next.push({
        id: tenant.id,
        title: tenant.title,
        users: users.map((user) => ({
          id: user.id,
          name: user.name,
          username: user.username,
        })),
      })
    }
    groups.value = next
  } catch (error) {
    groups.value = []
    loadError.value = describeError(error)
  } finally {
    loading.value = false
  }
}

async function loadDemoData() {
  if (seeding.value) return
  seeding.value = true
  loadError.value = null
  try {
    await seed()
    await loadRegister()
  } catch (error) {
    loadError.value = describeError(error)
  } finally {
    seeding.value = false
  }
}

async function resetDemoData() {
  if (resetting.value || seeding.value) return
  resetting.value = true
  loadError.value = null
  signInError.value = null
  try {
    await resetDatabase()
    await loadRegister()
  } catch (error) {
    loadError.value = describeError(error)
  } finally {
    resetting.value = false
  }
}

async function signIn(group: TenantGroup, user: UserRow) {
  if (signingIn.value) return

  signingIn.value = user.username
  signInError.value = null

  try {
    await auth.login(user.username, group.title)
    await router.push({ name: 'portfolio' })
  } catch (error) {
    signingIn.value = null
    signInError.value = describeError(error)
  }
}

onMounted(() => {
  void loadRegister()
})
</script>

<template>
  <div class="login">
    <section class="cover" aria-labelledby="cover-title">
      <GuillocheSeal class="cover__seal" />
      <div class="cover__frame" aria-hidden="true"></div>

      <div class="cover__inner">
        <header class="cover__top">
          <div class="brand">
            <BrandMark class="brand__mark" />
            <span class="brand__name">Local register</span>
          </div>
        </header>

        <div class="cover__main">
          <h1 id="cover-title" class="cover__title">
            <span>Carbon credit</span>
            <span>portfolio<span class="cover__dot" aria-hidden="true">.</span></span>
          </h1>

          <p class="cover__lead">
            A full-stack portfolio app for a multi-tenant carbon credit platform. The backend is
            Rust compiled to WebAssembly and runs entirely in the browser.
          </p>

          <dl class="spec">
            <div class="spec__row">
              <dt>Server</dt>
              <dd>
                Rust compiled to WebAssembly. The same crate can be recompiled as a backend service
                for production.
              </dd>
            </div>
            <div class="spec__row">
              <dt>Data</dt>
              <dd>
                All data is stored in this browser’s IndexedDB and does not sync across devices or
                browsers.
              </dd>
            </div>
            <div class="spec__row">
              <dt>Session</dt>
              <dd>Login is kept in this tab only. Closing the tab ends the session.</dd>
            </div>
          </dl>
        </div>

        <footer class="cover__foot">
          <p class="cover__credit">This project is designed by me and developed by an LLM.</p>
          <div class="cover__actions">
            <a class="github-link" :href="GITHUB_URL" target="_blank" rel="noopener noreferrer">
              <svg
                class="github-link__icon"
                viewBox="0 0 16 16"
                fill="currentColor"
                aria-hidden="true"
                focusable="false"
              >
                <path
                  d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z"
                />
              </svg>
              <span>View source on GitHub</span>
              <svg
                class="github-link__arrow"
                viewBox="0 0 16 16"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
                aria-hidden="true"
                focusable="false"
              >
                <path d="M5 11 11 5M6 5h5v5" />
              </svg>
            </a>
            <RouterLink :to="{ name: 'transcripts' }" class="transcript-link">
              <svg
                class="transcript-link__icon"
                viewBox="0 0 16 16"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
                focusable="false"
              >
                <path d="M3 2.5h7.5L13 5v8.5H3z" />
                <path d="M5.5 7h5M5.5 9.5h5" />
              </svg>
              <span>View transcript history</span>
              <svg
                class="github-link__arrow"
                viewBox="0 0 16 16"
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
                aria-hidden="true"
                focusable="false"
              >
                <path d="M2 8h12M9 3l5 5-5 5" />
              </svg>
            </RouterLink>
          </div>
          <span class="cover__micro" aria-hidden="true">
            Carbon credit portfolio · Local register · Browser data · Tab-only session · Carbon
            credit portfolio · Local register · Browser data · Tab-only session
          </span>
        </footer>
      </div>
    </section>

    <main class="register">
      <div class="register__main">
        <h2 class="register__title">Choose a demo user</h2>
        <p class="register__lead">
          Click a username to open a session. No password — every account here is seeded demo data.
        </p>

        <div v-if="loading" class="register__state" role="status" aria-live="polite">
          <p>Reading the local register…</p>
        </div>

        <div v-else-if="loadError" class="register__state register__state--error" role="alert">
          <p class="register__state-title">Could not read the local register.</p>
          <p class="register__state-detail">{{ loadError }}</p>
          <button type="button" class="text-button" :disabled="seeding" @click="loadRegister">
            {{ seeding ? 'Trying again…' : 'Try again' }}
          </button>
        </div>

        <div v-else-if="groups.length === 0" class="register__state">
          <p class="register__state-title">No demo accounts in this browser.</p>
          <p class="register__state-detail">
            The local IndexedDB database has no tenants yet. Load the seeded demo data to fill the
            register.
          </p>
          <button type="button" class="text-button" :disabled="seeding" @click="loadDemoData">
            {{ seeding ? 'Seeding…' : 'Load demo data' }}
          </button>
        </div>

        <template v-else>
          <div v-if="signInError" class="signin-error" role="alert">
            <span class="signin-error__label">Sign-in failed</span>
            <span
              >Could not open that session: {{ signInError }}. Pick another user or try again.</span
            >
          </div>

          <div class="tenants">
            <section
              v-for="group in groups"
              :key="group.id"
              class="tenant"
              :aria-labelledby="`tenant-${group.id}`"
            >
              <header class="tenant__head">
                <h3 :id="`tenant-${group.id}`" class="tenant__name">{{ group.title }}</h3>
                <p class="tenant__meta">
                  <span>{{ group.id }}</span>
                  <span aria-hidden="true">/</span>
                  <span
                    >{{ group.users.length }}
                    {{ group.users.length === 1 ? 'user' : 'users' }}</span
                  >
                </p>
              </header>

              <p v-if="group.users.length === 0" class="tenant__empty">
                No users belong to this tenant.
              </p>

              <ul v-else class="users">
                <li v-for="user in group.users" :key="user.id" class="users__item">
                  <button
                    type="button"
                    class="user"
                    :class="{ 'is-signing': signingIn === user.username }"
                    :disabled="signingIn !== null"
                    :aria-busy="signingIn === user.username"
                    @click="signIn(group, user)"
                  >
                    <span class="user__text">
                      <span class="user__username">{{ user.username }}</span>
                      <span class="user__name">{{ user.name }}</span>
                    </span>
                    <span class="user__action">
                      <span>{{ signingIn === user.username ? 'Signing in' : 'Sign in' }}</span>
                      <svg
                        class="user__arrow"
                        viewBox="0 0 16 16"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.5"
                        aria-hidden="true"
                        focusable="false"
                      >
                        <path d="M2 8h12M9 3l5 5-5 5" />
                      </svg>
                    </span>
                  </button>
                </li>
              </ul>
            </section>
          </div>
        </template>
      </div>

      <footer class="register__foot">
        <p>Seeded demo · synthetic data · stored in IndexedDB <code>carbon</code></p>
        <button
          type="button"
          class="reset-button"
          :disabled="resetting || seeding"
          :aria-busy="resetting"
          title="Delete the local IndexedDB database and re-seed the demo data"
          @click="resetDemoData"
        >
          {{ resetting ? 'Resetting…' : 'Reset database' }}
        </button>
      </footer>
    </main>
  </div>
</template>

<style scoped>
.login {
  display: grid;
  grid-template-columns: minmax(480px, 46%) minmax(0, 1fr);
  min-height: 100vh;
}

/* ── Cover ─────────────────────────────────────────────── */

.cover {
  position: relative;
  isolation: isolate;
  overflow: hidden;
  background: var(--ledger);
  color: var(--on-ledger);
}

.cover__seal {
  position: absolute;
  z-index: 0;
  right: clamp(-230px, -13vw, -120px);
  bottom: clamp(-250px, -17vw, -150px);
  width: clamp(440px, 42vw, 660px);
  color: var(--ledger-line);
  pointer-events: none;
}

.cover__frame {
  position: absolute;
  inset: 14px;
  z-index: 0;
  border: 1px solid rgba(238, 244, 228, 0.2);
  pointer-events: none;
}

.cover__frame::before {
  content: '';
  position: absolute;
  inset: 4px;
  border: 1px solid rgba(238, 244, 228, 0.09);
}

.cover__inner {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  gap: 32px;
  min-height: 100vh;
  padding: clamp(34px, 3.8vw, 56px);
}

.cover :focus-visible {
  outline-color: var(--signal);
}

.cover__top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.brand {
  display: flex;
  align-items: center;
  gap: 10px;
  color: var(--signal);
}

.brand__name {
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  font-weight: 500;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--on-ledger-muted);
}

.cover__main {
  display: flex;
  flex-direction: column;
  gap: clamp(22px, 3vh, 34px);
}

.cover__title {
  display: flex;
  flex-direction: column;
  font-size: clamp(3rem, 5vw, 4.5rem);
  font-weight: 760;
  font-stretch: 102%;
  line-height: 0.93;
  letter-spacing: -0.032em;
  color: var(--on-ledger);
  text-wrap: balance;
}

.cover__dot {
  color: var(--signal);
}

.cover__lead {
  max-width: 44ch;
  font-size: 1.0625rem;
  line-height: 1.55;
  color: var(--on-ledger);
}

.spec {
  display: flex;
  flex-direction: column;
  max-width: 46ch;
}

.spec__row {
  display: grid;
  grid-template-columns: 72px minmax(0, 1fr);
  gap: 16px;
  padding: 13px 0 14px;
  border-top: 1px solid rgba(238, 244, 228, 0.18);
}

.spec__row:last-child {
  border-bottom: 1px solid rgba(238, 244, 228, 0.18);
}

.spec dt {
  padding-top: 3px;
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--signal);
}

.spec dd {
  font-size: 0.9rem;
  line-height: 1.55;
  color: var(--on-ledger-muted);
}

.cover__foot {
  display: flex;
  flex-direction: column;
  gap: 20px;
  margin-top: auto;
}

.cover__credit {
  font-size: 0.8125rem;
  line-height: 1.5;
  color: var(--on-ledger-muted);
}

.cover__actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}

.github-link,
.transcript-link {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 10px 14px;
  border: 1px solid rgba(238, 244, 228, 0.34);
  border-radius: var(--radius);
  background: transparent;
  font-size: 0.875rem;
  font-weight: 600;
  line-height: 1.4;
  color: var(--on-ledger);
  text-decoration: none;
  transition:
    background-color 160ms var(--ease-swift),
    border-color 160ms var(--ease-swift),
    color 160ms var(--ease-swift);
}

.transcript-link__icon {
  width: 16px;
  height: 16px;
  flex: none;
}

.github-link:hover,
.transcript-link:hover {
  background: var(--signal);
  border-color: var(--signal);
  color: var(--ledger-deep);
}

.transcript-link:hover .github-link__arrow {
  transform: translateX(2px);
}

.github-link__icon {
  width: 17px;
  height: 17px;
  flex: none;
}

.github-link__arrow {
  width: 14px;
  height: 14px;
  flex: none;
  transition: transform 160ms var(--ease-swift);
}

.github-link:hover .github-link__arrow {
  transform: translate(2px, -2px);
}

.cover__micro {
  overflow: hidden;
  font-family: var(--font-mono);
  font-size: 0.5625rem;
  letter-spacing: 0.16em;
  text-transform: uppercase;
  white-space: nowrap;
  color: rgba(238, 244, 228, 0.62);
  mask-image: linear-gradient(90deg, #000 82%, transparent);
}

/* ── Register ──────────────────────────────────────────── */

.register {
  display: flex;
  flex-direction: column;
  min-height: 100vh;
  padding: clamp(28px, 4vw, 56px) clamp(24px, 5vw, 80px) 28px;
  background: var(--paper);
  color: var(--ink);
}

.register__main {
  width: 100%;
  max-width: 600px;
  margin-block: auto;
  padding-block: 12px;
}

.register__title {
  font-size: clamp(1.85rem, 2.6vw, 2.25rem);
  font-weight: 720;
  line-height: 1.05;
  letter-spacing: -0.03em;
  color: var(--ink);
  text-wrap: balance;
}

.register__lead {
  max-width: 46ch;
  margin-top: 12px;
  font-size: 0.9375rem;
  line-height: 1.55;
  color: var(--ink-soft);
}

.tenants {
  display: flex;
  flex-direction: column;
  gap: 30px;
  margin-top: clamp(28px, 4vh, 44px);
}

.tenant__head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 10px;
  border-bottom: 2px solid var(--ink);
}

.tenant__name {
  font-size: 1.0625rem;
  font-weight: 700;
  letter-spacing: -0.01em;
  color: var(--ink);
}

.tenant__meta {
  display: flex;
  gap: 8px;
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  letter-spacing: 0.06em;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
  color: var(--ink-soft);
}

.tenant__empty {
  padding: 16px;
  font-size: 0.875rem;
  color: var(--ink-soft);
}

.users {
  display: flex;
  flex-direction: column;
}

.users__item {
  border-bottom: 1px solid var(--rule);
}

.user {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 20px;
  width: 100%;
  min-height: 68px;
  padding: 14px 16px;
  border: 0;
  border-radius: var(--radius);
  background: transparent;
  text-align: left;
  color: var(--ink);
  transition:
    background-color 180ms var(--ease-swift),
    color 180ms var(--ease-swift);
}

.user:hover:not(:disabled),
.user.is-signing {
  background: var(--ledger);
  color: var(--on-ledger);
}

.user:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: 2px;
}

.user:disabled {
  cursor: default;
}

.user:disabled:not(.is-signing) {
  opacity: 0.45;
}

.user__text {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.user__username {
  font-family: var(--font-mono);
  font-size: 0.9375rem;
  font-weight: 600;
  letter-spacing: -0.015em;
  overflow-wrap: anywhere;
}

.user__name {
  font-size: 0.8125rem;
  color: var(--ink-soft);
  transition: color 180ms var(--ease-swift);
}

.user:hover:not(:disabled) .user__name,
.user.is-signing .user__name {
  color: var(--on-ledger-muted);
}

.user__action {
  display: inline-flex;
  align-items: center;
  flex: none;
  gap: 8px;
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--ink-soft);
  transition: color 180ms var(--ease-swift);
}

.user:hover:not(:disabled) .user__action {
  color: var(--signal);
}

.user__arrow {
  width: 15px;
  height: 15px;
  flex: none;
  transition: transform 180ms var(--ease-swift);
}

.user:hover:not(:disabled) .user__arrow {
  transform: translateX(3px);
}

/* States */
.register__state {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 8px;
  margin-top: 36px;
  padding: 22px 0;
  border-top: 1px solid var(--rule);
  border-bottom: 1px solid var(--rule);
  font-size: 0.9375rem;
  color: var(--ink-soft);
}

.register__state-title {
  font-size: 1rem;
  font-weight: 650;
  color: var(--ink);
}

.register__state--error .register__state-title {
  color: var(--stamp);
}

.register__state-detail {
  max-width: 48ch;
  line-height: 1.55;
}

.text-button {
  margin-top: 6px;
  padding: 8px 12px;
  border: 1px solid var(--ledger);
  border-radius: var(--radius);
  background: var(--ledger);
  color: var(--on-ledger);
  font-size: 0.8125rem;
  font-weight: 600;
  transition:
    background-color 160ms var(--ease-swift),
    color 160ms var(--ease-swift);
}

.text-button:hover:not(:disabled) {
  background: transparent;
  color: var(--ledger);
}

.text-button:disabled {
  cursor: default;
  opacity: 0.6;
}

.signin-error {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 10px;
  margin-top: 24px;
  padding: 12px 14px;
  border: 1px solid rgba(181, 56, 34, 0.42);
  border-radius: var(--radius);
  background: rgba(181, 56, 34, 0.06);
  font-size: 0.875rem;
  line-height: 1.5;
  color: var(--ink);
}

.signin-error__label {
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--stamp);
}

.register__foot {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-top: 32px;
  padding-top: 16px;
  border-top: 1px solid var(--rule);
  font-family: var(--font-mono);
  font-size: 0.625rem;
  letter-spacing: 0.06em;
  color: var(--ink-soft);
}

.register__foot code {
  font-family: inherit;
  color: var(--ink);
}

.reset-button {
  padding: 7px 11px;
  border: 1px solid var(--rule);
  border-radius: var(--radius);
  background: transparent;
  font-family: inherit;
  font-size: 0.625rem;
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--ink-soft);
  transition:
    background-color 160ms var(--ease-swift),
    border-color 160ms var(--ease-swift),
    color 160ms var(--ease-swift);
}

.reset-button:hover:not(:disabled) {
  border-color: var(--stamp);
  color: var(--stamp);
}

.reset-button:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: 2px;
}

.reset-button:disabled {
  cursor: default;
  opacity: 0.6;
}

/* ── Responsive ────────────────────────────────────────── */

@media (max-width: 960px) {
  .login {
    grid-template-columns: 1fr;
  }

  .cover__inner {
    min-height: 0;
    gap: 26px;
    padding: 30px 28px 34px;
  }

  .cover__seal {
    right: -190px;
    bottom: -230px;
    width: 420px;
  }

  .cover__title {
    font-size: clamp(2.6rem, 8vw, 3.6rem);
  }

  .cover__micro {
    display: none;
  }

  .register {
    min-height: 0;
    padding: 34px 28px 28px;
  }

  .register__main {
    max-width: none;
    margin-block: 0;
    padding-block: 0;
  }

  .register__foot {
    margin-top: 40px;
  }
}

@media (max-width: 520px) {
  .cover__inner {
    padding: 26px 24px 30px;
  }

  .cover__frame {
    inset: 8px;
  }

  .cover__frame::before {
    display: none;
  }

  .cover__title {
    font-size: clamp(2.35rem, 11.5vw, 3rem);
  }

  .cover__lead {
    font-size: 1rem;
  }

  .spec__row {
    grid-template-columns: 62px minmax(0, 1fr);
    gap: 12px;
  }

  .register {
    padding: 30px 24px 24px;
  }

  .tenant__head {
    flex-wrap: wrap;
    gap: 4px 12px;
  }

  .user {
    gap: 10px;
    padding: 14px 12px;
  }

  .user__username {
    font-size: 0.8125rem;
  }
}

@media (prefers-reduced-motion: reduce) {
  .github-link,
  .github-link__arrow,
  .user,
  .user__name,
  .user__action,
  .user__arrow,
  .text-button,
  .reset-button {
    transition: none;
  }
}
</style>
