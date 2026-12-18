<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import BrandMark from '@/components/BrandMark.vue'
import GuillocheSeal from '@/components/GuillocheSeal.vue'
import UiIcon from '@/components/UiIcon.vue'
import { navigationGroups, overviewLink } from '@/navigation'
import { useAuthStore } from '@/stores/auth'

defineProps<{
  dismissable?: boolean
}>()

const emit = defineEmits<{
  close: []
  navigate: []
}>()

const GITHUB_URL = 'https://github.com/ranudwis/portofolio-carbon-credit'

const route = useRoute()
const auth = useAuthStore()
const session = computed(() => auth.session)
</script>

<template>
  <aside class="sidebar">
    <GuillocheSeal class="sidebar__seal" />

    <div class="sidebar__inner">
      <header class="sidebar__head">
        <RouterLink
          :to="{ name: overviewLink.routeName }"
          class="brand"
          aria-label="Carbon credit portfolio — overview"
          @click="emit('navigate')"
        >
          <BrandMark class="brand__mark" />
          <span class="brand__text">
            <span class="brand__name">Carbon credit portfolio</span>
            <span class="brand__meta">Local register</span>
          </span>
        </RouterLink>

        <Button
          v-if="dismissable"
          type="button"
          text
          autofocus
          class="sidebar__close"
          aria-label="Close navigation"
          @click="emit('close')"
        >
          <UiIcon name="close" />
        </Button>
      </header>

      <section v-if="session" class="tenant" aria-label="Current tenant">
        <p class="tenant__title">{{ session.tenantTitle }}</p>
      </section>

      <nav class="sidebar__nav" aria-label="Workspace sections">
        <ul class="nav-list">
          <li>
            <RouterLink
              :to="{ name: overviewLink.routeName }"
              class="nav-link"
              :class="{ 'is-active': route.name === overviewLink.routeName }"
              :aria-current="route.name === overviewLink.routeName ? 'page' : undefined"
              @click="emit('navigate')"
            >
              <UiIcon :name="overviewLink.icon" class="nav-link__icon" />
              <span class="nav-link__label">{{ overviewLink.label }}</span>
              <UiIcon name="arrow-right" class="nav-link__arrow" />
            </RouterLink>
          </li>
        </ul>

        <div v-for="group in navigationGroups" :key="group.label" class="nav-group">
          <p class="nav-group__label">{{ group.label }}</p>
          <ul class="nav-list">
            <li v-for="item in group.items" :key="item.name">
              <RouterLink
                :to="{ name: item.routeName }"
                class="nav-link"
                :class="{ 'is-active': route.name === item.routeName }"
                :aria-current="route.name === item.routeName ? 'page' : undefined"
                @click="emit('navigate')"
              >
                <UiIcon :name="item.icon" class="nav-link__icon" />
                <span class="nav-link__label">{{ item.label }}</span>
                <UiIcon name="arrow-right" class="nav-link__arrow" />
              </RouterLink>
            </li>
          </ul>
        </div>
      </nav>

      <footer class="sidebar__foot">
        <p class="sidebar__credit">This project is designed by me and developed by an LLM.</p>
        <div class="sidebar__links">
          <RouterLink :to="{ name: 'transcripts' }" class="sidebar__link" @click="emit('navigate')">
            <svg
              class="sidebar__link-icon"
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
            <span class="sidebar__link-label">Transcript history</span>
            <svg
              class="sidebar__link-arrow"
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
          <a class="sidebar__link" :href="GITHUB_URL" target="_blank" rel="noopener noreferrer">
            <svg
              class="sidebar__link-icon"
              viewBox="0 0 16 16"
              fill="currentColor"
              aria-hidden="true"
              focusable="false"
            >
              <path
                d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z"
              />
            </svg>
            <span class="sidebar__link-label">View source on GitHub</span>
            <svg
              class="sidebar__link-arrow"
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
        </div>
        <p class="sidebar__note">Local register · IndexedDB <code>carbon</code></p>
      </footer>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  position: relative;
  isolation: isolate;
  overflow: hidden;
  height: 100%;
  min-height: 0;
  background: var(--ledger);
  color: var(--on-ledger);
}

.sidebar__seal {
  position: absolute;
  z-index: 0;
  right: -172px;
  bottom: -178px;
  width: 380px;
  color: var(--ledger-line);
  pointer-events: none;
}

.sidebar__inner {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  padding: 24px 16px 20px;
}

.sidebar__head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 0 6px 20px;
}

.brand {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
  border-radius: var(--radius);
  color: inherit;
  text-decoration: none;
}

.brand:focus-visible {
  outline: 2px solid var(--signal);
  outline-offset: 4px;
}

.brand__mark {
  width: 26px;
  height: 26px;
  color: var(--signal);
}

.brand__text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.brand__name {
  font-size: 0.875rem;
  font-weight: 650;
  line-height: 1.2;
  letter-spacing: -0.01em;
  color: var(--on-ledger);
}

.brand__meta {
  font-family: var(--font-mono);
  font-size: 0.5625rem;
  font-weight: 600;
  line-height: 1.3;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--on-ledger-muted);
}

.sidebar__close.p-button {
  flex: none;
  width: 34px;
  height: 34px;
  padding: 0;
  border: 1px solid var(--ledger-line);
  border-radius: var(--radius);
  background: transparent;
  color: var(--on-ledger);
  box-shadow: none;
}

.sidebar__close.p-button:focus-visible {
  outline: 2px solid var(--signal);
  outline-offset: 2px;
  box-shadow: none;
}

.tenant {
  margin: 0 6px 20px;
  padding: 14px 0;
  border-top: 1px solid var(--ledger-line);
  border-bottom: 1px solid var(--ledger-line);
}

.tenant__title {
  font-size: 1.0625rem;
  font-weight: 700;
  line-height: 1.3;
  letter-spacing: -0.01em;
  color: var(--on-ledger);
  overflow-wrap: anywhere;
}

.sidebar__nav {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 18px;
  min-height: 0;
  overflow-y: auto;
  padding-bottom: 16px;
  scrollbar-color: rgba(238, 244, 228, 0.35) transparent;
  scrollbar-width: thin;
}

.nav-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.nav-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.nav-group__label {
  padding: 0 10px;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: rgba(185, 204, 190, 0.86);
}

.nav-link {
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: 38px;
  padding: 8px 10px;
  border-radius: var(--radius);
  color: var(--on-ledger-muted);
  font-size: 0.875rem;
  font-weight: 500;
  line-height: 1.3;
  text-decoration: none;
  transition:
    background-color 160ms var(--ease-swift),
    color 160ms var(--ease-swift);
}

.nav-link__icon {
  width: 17px;
  height: 17px;
  opacity: 0.9;
}

.nav-link__label {
  flex: 1;
  min-width: 0;
}

.nav-link__arrow {
  width: 14px;
  height: 14px;
  opacity: 0;
  transform: translateX(-3px);
  transition:
    opacity 160ms var(--ease-swift),
    transform 160ms var(--ease-swift);
}

.nav-link.is-active {
  background: var(--signal);
  color: var(--ledger-deep);
  font-weight: 650;
}

.nav-link.is-active .nav-link__icon {
  opacity: 1;
}

.nav-link.is-active .nav-link__arrow {
  opacity: 1;
  transform: translateX(0);
}

.nav-link:focus-visible {
  outline: 2px solid var(--signal);
  outline-offset: 2px;
}

.nav-link.is-active:focus-visible {
  outline-color: var(--on-ledger);
}

.sidebar__foot {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  gap: 10px;
  margin: 0 6px;
  padding-top: 16px;
  border-top: 1px solid var(--ledger-line);
}

.sidebar__credit {
  font-size: 0.75rem;
  line-height: 1.5;
  color: var(--on-ledger-muted);
}

.sidebar__links {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.sidebar__link {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 34px;
  padding: 7px 9px;
  border: 1px solid var(--ledger-line);
  border-radius: var(--radius);
  font-size: 0.75rem;
  font-weight: 600;
  line-height: 1.3;
  color: var(--on-ledger);
  text-decoration: none;
  transition:
    background-color 160ms var(--ease-swift),
    border-color 160ms var(--ease-swift),
    color 160ms var(--ease-swift);
}

.sidebar__link:focus-visible {
  outline: 2px solid var(--signal);
  outline-offset: 2px;
}

.sidebar__link-icon {
  width: 15px;
  height: 15px;
  flex: none;
}

.sidebar__link-label {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}

.sidebar__link-arrow {
  width: 13px;
  height: 13px;
  flex: none;
  opacity: 0.75;
  transition: transform 160ms var(--ease-swift);
}

.sidebar__note {
  font-family: var(--font-mono);
  font-size: 0.5625rem;
  line-height: 1.5;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: rgba(185, 204, 190, 0.86);
}

.sidebar__note code {
  font-family: inherit;
  color: var(--on-ledger);
}

@media (hover: hover) {
  .sidebar__close.p-button:hover {
    border-color: var(--on-ledger);
    background: var(--on-ledger);
    color: var(--ledger-deep);
  }

  .nav-link:not(.is-active):hover {
    background: rgba(238, 244, 228, 0.08);
    color: var(--on-ledger);
  }

  .nav-link:not(.is-active):hover .nav-link__arrow {
    opacity: 1;
    transform: translateX(0);
  }

  .sidebar__link:hover {
    background: var(--signal);
    border-color: var(--signal);
    color: var(--ledger-deep);
  }

  .sidebar__link:hover .sidebar__link-arrow {
    transform: translateX(2px);
  }
}

@media (max-height: 660px) {
  .sidebar__inner {
    padding-top: 18px;
    padding-bottom: 16px;
  }

  .sidebar__head {
    padding-bottom: 14px;
  }

  .tenant {
    margin-bottom: 14px;
    padding: 10px 0;
  }

  .sidebar__nav {
    gap: 14px;
  }
}

@media (prefers-reduced-motion: reduce) {
  .nav-link,
  .nav-link__arrow,
  .sidebar__link,
  .sidebar__link-arrow {
    transition: none;
  }
}
</style>
