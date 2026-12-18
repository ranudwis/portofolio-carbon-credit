<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import type { MenuItem } from 'openvue/menuitem'
import AdminSidebar from '@/components/admin/AdminSidebar.vue'
import BrandMark from '@/components/BrandMark.vue'
import UiIcon from '@/components/UiIcon.vue'
import { modulePages, overviewLink } from '@/navigation'
import { useAuthStore } from '@/stores/auth'

const route = useRoute()
const router = useRouter()
const auth = useAuthStore()

const mobileNavOpen = ref(false)
const navTrigger = ref<{ $el?: HTMLElement } | null>(null)
const accountMenu = ref<{ toggle: (event: Event) => void } | null>(null)
const accountOpen = ref(false)

const session = computed(() => auth.session)

const initials = computed(() => {
  const parts = (session.value?.name ?? '').trim().split(/\s+/).filter(Boolean)
  const first = parts[0]?.[0] ?? ''
  const last = parts.length > 1 ? (parts[parts.length - 1]?.[0] ?? '') : ''
  return `${first}${last}`.toUpperCase() || 'U'
})

const currentModule = computed(
  () => modulePages.find((page) => page.routeName === route.name) ?? null,
)

const breadcrumbItems = computed(() => {
  if (!currentModule.value) {
    return [{ label: overviewLink.label }]
  }

  return [
    { label: overviewLink.label, to: { name: overviewLink.routeName } },
    { label: currentModule.value.label },
  ]
})

const accountItems = computed<MenuItem[]>(() => [
  {
    label: 'Sign out',
    command: () => {
      void signOut()
    },
  },
])

function toggleAccount(event: Event) {
  accountMenu.value?.toggle(event)
}

function closeMobileNav() {
  mobileNavOpen.value = false
}

function restoreNavFocus() {
  navTrigger.value?.$el?.focus()
}

async function signOut() {
  auth.logout()
  await router.push({ name: 'login' })
}

watch(
  () => route.fullPath,
  () => {
    mobileNavOpen.value = false
  },
)
</script>

<template>
  <div v-if="session" class="admin-shell">
    <a class="skip-link" href="#main-content">Skip to content</a>

    <div class="admin-shell__spine">
      <AdminSidebar />
    </div>

    <div class="admin-shell__work">
      <header class="topbar">
        <div class="topbar__left">
          <Button
            ref="navTrigger"
            type="button"
            text
            class="topbar__menu"
            aria-label="Open navigation"
            @click="mobileNavOpen = true"
          >
            <UiIcon name="menu" class="topbar__menu-icon" />
          </Button>

          <BrandMark class="topbar__mark" />

          <Breadcrumb :model="breadcrumbItems" class="topbar__crumbs" aria-label="Breadcrumb">
            <template #item="{ item }">
              <RouterLink v-if="item.to" :to="item.to" class="crumb crumb--link">
                {{ item.label }}
              </RouterLink>
              <span v-else class="crumb crumb--current" aria-current="page">{{ item.label }}</span>
            </template>
            <template #separator>
              <span class="crumb-sep" aria-hidden="true">/</span>
            </template>
          </Breadcrumb>
        </div>

        <div class="topbar__right">
          <Button
            type="button"
            text
            class="account-trigger"
            :aria-label="`Account menu for ${session.name}`"
            aria-haspopup="menu"
            :aria-expanded="accountOpen"
            @click="toggleAccount"
          >
            <Avatar :label="initials" shape="square" class="account-trigger__avatar" />
            <span class="account-trigger__text">
              <span class="account-trigger__name">{{ session.name }}</span>
              <span class="account-trigger__username">{{ session.username }}</span>
            </span>
            <UiIcon
              name="chevron-down"
              class="account-trigger__chevron"
              :class="{ 'is-open': accountOpen }"
            />
          </Button>
        </div>
      </header>

      <main id="main-content" class="admin-shell__main" tabindex="-1">
        <div class="admin-shell__page">
          <RouterView />
        </div>
      </main>
    </div>

    <Drawer
      v-model:visible="mobileNavOpen"
      position="left"
      :show-close-icon="false"
      :pt="{ root: { class: 'admin-drawer' } }"
      @after-hide="restoreNavFocus"
    >
      <AdminSidebar dismissable @close="closeMobileNav" @navigate="closeMobileNav" />
    </Drawer>

    <Menu
      ref="accountMenu"
      :model="accountItems"
      popup
      :pt="{ root: { class: 'account-menu' } }"
      @show="accountOpen = true"
      @hide="accountOpen = false"
    >
      <template #start>
        <div class="account-menu__head">
          <Avatar :label="initials" shape="square" class="account-menu__avatar" />
          <div class="account-menu__identity">
            <p class="account-menu__name">{{ session.name }}</p>
            <p class="account-menu__username">{{ session.username }}</p>
            <p class="account-menu__tenant">{{ session.tenantTitle }}</p>
          </div>
        </div>
      </template>
    </Menu>
  </div>
</template>

<style scoped>
.admin-shell {
  display: grid;
  grid-template-columns: 272px minmax(0, 1fr);
  min-height: 100vh;
  background: var(--paper);
  color: var(--ink);
}

.admin-shell__spine {
  position: sticky;
  top: 0;
  z-index: 30;
  height: 100vh;
  height: 100dvh;
}

.admin-shell__work {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 100vh;
}

.skip-link {
  position: fixed;
  top: 12px;
  left: 12px;
  z-index: 100;
  padding: 8px 12px;
  border: 1px solid var(--ink);
  border-radius: var(--radius);
  background: var(--paper);
  color: var(--ink);
  font-size: 0.8125rem;
  font-weight: 600;
  text-decoration: none;
  transform: translateY(-200%);
  transition: transform 160ms var(--ease-swift);
}

.skip-link:focus {
  transform: translateY(0);
  outline: 2px solid var(--ledger);
  outline-offset: 2px;
}

.topbar {
  position: sticky;
  top: 0;
  z-index: 20;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 20px;
  height: 64px;
  padding: 0 40px;
  border-bottom: 1px solid var(--rule);
  background: var(--paper);
}

.topbar__left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.topbar__right {
  display: flex;
  flex: none;
  align-items: center;
  gap: 12px;
}

.topbar__menu.p-button {
  display: none;
  flex: none;
  width: 36px;
  height: 36px;
  padding: 0;
  border: 1px solid var(--rule);
  border-radius: var(--radius);
  background: transparent;
  color: var(--ink);
  box-shadow: none;
}

.topbar__menu.p-button:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: 2px;
  box-shadow: none;
}

.topbar__menu-icon {
  width: 18px;
  height: 18px;
}

.topbar__mark {
  display: none;
  width: 22px;
  height: 22px;
  color: var(--ledger);
}

.topbar__crumbs {
  min-width: 0;
  padding: 0;
  border: 0;
  background: transparent;
}

.topbar__crumbs :deep(.p-breadcrumb-list) {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.topbar__crumbs :deep(.p-breadcrumb-item) {
  display: inline-flex;
  align-items: center;
}

.topbar__crumbs :deep(.p-breadcrumb-separator) {
  display: inline-flex;
  align-items: center;
}

.crumb {
  display: inline-block;
  border-radius: var(--radius);
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--ink-soft);
  text-decoration: none;
}

.crumb--link:hover {
  color: var(--ledger);
  text-decoration: underline;
  text-underline-offset: 4px;
}

.crumb--link:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: 4px;
}

.crumb--current {
  color: var(--ink);
}

.crumb-sep {
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  line-height: 1.5;
  color: var(--ink-soft);
}

.account-trigger.p-button {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  height: 44px;
  padding: 4px 10px 4px 6px;
  border: 1px solid transparent;
  border-radius: var(--radius);
  background: transparent;
  color: var(--ink);
  box-shadow: none;
  transition:
    background-color 160ms var(--ease-swift),
    border-color 160ms var(--ease-swift);
}

.account-trigger.p-button:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: 2px;
  box-shadow: none;
}

.account-trigger__avatar.p-avatar {
  width: 32px;
  height: 32px;
  flex: none;
  border-radius: var(--radius);
  background: var(--ledger);
  color: var(--signal);
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  font-weight: 700;
  letter-spacing: 0.04em;
}

.account-trigger__text {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 1px;
  min-width: 0;
  text-align: left;
}

.account-trigger__name {
  max-width: 20ch;
  overflow: hidden;
  font-size: 0.8125rem;
  font-weight: 650;
  line-height: 1.3;
  color: var(--ink);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.account-trigger__username {
  max-width: 24ch;
  overflow: hidden;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.3;
  letter-spacing: 0.01em;
  color: var(--ink-soft);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.account-trigger__chevron {
  width: 14px;
  height: 14px;
  color: var(--ink-soft);
  transition: transform 160ms var(--ease-swift);
}

.account-trigger__chevron.is-open {
  transform: rotate(180deg);
}

.admin-shell__main {
  flex: 1;
  min-width: 0;
  padding: 32px 40px 48px;
}

.admin-shell__main:focus {
  outline: none;
}

.admin-shell__page {
  width: 100%;
  max-width: 1180px;
  margin: 0 auto;
}

:global(.p-drawer-left .p-drawer.admin-drawer) {
  width: min(86vw, 304px) !important;
  height: 100dvh !important;
  border: 0;
  background: var(--ledger);
  color: var(--on-ledger);
}

:global(.admin-drawer .p-drawer-header) {
  display: none;
}

:global(.admin-drawer .p-drawer-content) {
  flex: 1;
  min-height: 0;
  width: 100%;
  height: 100%;
  overflow: hidden;
  padding: 0;
}

:global(.admin-drawer .sidebar) {
  height: 100%;
}

:global(.p-drawer-mask.p-drawer-left .p-drawer-enter-active),
:global(.p-drawer-mask.p-drawer-left .p-drawer-leave-active) {
  animation-duration: 220ms;
}

:global(.account-menu) {
  border: 1px solid rgba(17, 29, 23, 0.24);
}

:global(.account-menu .p-menu-item-label) {
  font-size: 0.8125rem;
  font-weight: 600;
  line-height: 1.4;
  color: var(--ink);
}

.account-menu__head {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  margin: 2px 2px 6px;
  padding: 8px 8px 12px;
  border-bottom: 1px solid var(--rule);
}

.account-menu__avatar.p-avatar {
  width: 34px;
  height: 34px;
  flex: none;
  border-radius: var(--radius);
  background: var(--ledger);
  color: var(--signal);
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  font-weight: 700;
  letter-spacing: 0.04em;
}

.account-menu__identity {
  min-width: 0;
}

.account-menu__name {
  font-size: 0.875rem;
  font-weight: 650;
  line-height: 1.35;
  color: var(--ink);
}

.account-menu__username {
  margin-top: 1px;
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  line-height: 1.5;
  color: var(--ink-soft);
  overflow-wrap: anywhere;
}

.account-menu__tenant {
  margin-top: 2px;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

@media (max-width: 1024px) {
  .admin-shell {
    grid-template-columns: minmax(0, 1fr);
  }

  .admin-shell__spine {
    display: none;
  }

  .topbar__menu.p-button {
    display: inline-flex;
  }

  .topbar__mark {
    display: block;
    flex: none;
  }

  .topbar {
    padding: 0 24px;
  }

  .admin-shell__main {
    padding: 28px 24px 40px;
  }
}

@media (hover: hover) {
  .topbar__menu.p-button:hover {
    border-color: var(--ledger);
    background: var(--ledger);
    color: var(--on-ledger);
  }

  .account-trigger.p-button:hover {
    border-color: var(--rule);
    background: #e7ebdf;
    color: var(--ink);
  }
}

@media (max-width: 640px) {
  .topbar {
    height: 58px;
    gap: 12px;
    padding: 0 16px;
  }

  .topbar__left {
    gap: 8px;
  }

  .account-trigger.p-button {
    height: 40px;
    gap: 4px;
    padding: 4px 6px;
  }

  .account-trigger__text {
    display: none;
  }

  .crumb,
  .crumb-sep {
    font-size: 0.625rem;
    letter-spacing: 0.08em;
  }

  .topbar__crumbs :deep(.p-breadcrumb-list) {
    gap: 6px;
  }

  .admin-shell__main {
    padding: 22px 16px 36px;
  }
}

@media (prefers-reduced-motion: reduce) {
  .skip-link,
  .account-trigger.p-button,
  .account-trigger__chevron {
    transition: none;
  }

  :global(.p-drawer-mask.p-drawer-left .p-drawer-enter-active),
  :global(.p-drawer-mask.p-drawer-left .p-drawer-leave-active),
  :global(.p-anchored-overlay-enter-active),
  :global(.p-anchored-overlay-leave-active) {
    animation: none !important;
    transition: none !important;
  }
}
</style>
