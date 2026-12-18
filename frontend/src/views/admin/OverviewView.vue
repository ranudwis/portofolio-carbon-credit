<script setup lang="ts">
import { computed } from 'vue'
import AdminPageHeader from '@/components/admin/AdminPageHeader.vue'
import UiIcon from '@/components/UiIcon.vue'
import { modulePages } from '@/navigation'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()
const session = computed(() => auth.session)
</script>

<template>
  <div v-if="session" class="overview">
    <AdminPageHeader
      title="Overview"
      lead="The admin shell is in place. Module screens are still open — open a section to see the space reserved for it."
    />

    <div class="overview__grid">
      <section class="register-index" aria-labelledby="register-index-title">
        <header class="section-head">
          <h2 id="register-index-title">Register index</h2>
          <p class="section-head__meta">
            {{ modulePages.length }} sections <span aria-hidden="true">/</span> 0 wired
          </p>
        </header>

        <ul class="index-list">
          <li v-for="page in modulePages" :key="page.name" class="index-list__item">
            <RouterLink :to="{ name: page.routeName }" class="index-row">
              <UiIcon :name="page.icon" class="index-row__icon" />
              <span class="index-row__text">
                <span class="index-row__title">{{ page.label }}</span>
                <span class="index-row__summary">{{ page.summary }}</span>
              </span>
              <UiIcon name="arrow-right" class="index-row__arrow" />
            </RouterLink>
          </li>
        </ul>
      </section>

      <aside class="overview__side" aria-label="Session and runtime">
        <Card class="session-slip">
          <template #content>
            <header class="slip-head">
              <h2>Session</h2>
            </header>

            <dl class="slip-rows">
              <div class="slip-row">
                <dt>Tenant</dt>
                <dd>
                  {{ session.tenantTitle }}
                  <span class="slip-mono">{{ session.tenantId }}</span>
                </dd>
              </div>
              <div class="slip-row">
                <dt>User</dt>
                <dd>{{ session.name }}</dd>
              </div>
              <div class="slip-row">
                <dt>Username</dt>
                <dd class="slip-mono slip-mono--strong">{{ session.username }}</dd>
              </div>
              <div class="slip-row">
                <dt>Data</dt>
                <dd>Stored only in this browser</dd>
              </div>
            </dl>
          </template>
        </Card>

        <section class="runtime" aria-labelledby="runtime-title">
          <header class="section-head section-head--compact">
            <h2 id="runtime-title">Runtime</h2>
          </header>

          <dl class="spec">
            <div class="spec__row">
              <dt>Backend</dt>
              <dd>Rust compiled to WebAssembly, running in this browser.</dd>
            </div>
            <div class="spec__row">
              <dt>Storage</dt>
              <dd>IndexedDB <code>carbon</code> on this device.</dd>
            </div>
            <div class="spec__row">
              <dt>Session</dt>
              <dd>Kept in this tab only. Closing the tab ends it.</dd>
            </div>
          </dl>
        </section>
      </aside>
    </div>
  </div>
</template>

<style scoped>
.overview__grid {
  display: grid;
  grid-template-columns: minmax(0, 1.5fr) minmax(320px, 0.95fr);
  align-items: start;
  gap: 36px 40px;
  margin-top: 28px;
}

.section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 10px;
  border-bottom: 2px solid var(--ink);
}

.section-head h2 {
  font-size: 1.0625rem;
  font-weight: 700;
  line-height: 1.4;
  letter-spacing: -0.01em;
  color: var(--ink);
}

.section-head__meta {
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  line-height: 1.5;
  letter-spacing: 0.04em;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
  color: var(--ink-soft);
}

.index-list {
  display: flex;
  flex-direction: column;
}

.index-list__item {
  border-bottom: 1px solid var(--rule);
}

.index-row {
  display: grid;
  grid-template-columns: 20px minmax(0, 1fr) 16px;
  align-items: center;
  gap: 14px;
  min-height: 64px;
  padding: 12px 14px;
  border-radius: var(--radius);
  color: var(--ink);
  text-decoration: none;
  transition:
    background-color 180ms var(--ease-swift),
    color 180ms var(--ease-swift);
}

.index-row__icon {
  width: 20px;
  height: 20px;
  color: var(--ink-soft);
  transition: color 180ms var(--ease-swift);
}

.index-row__text {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.index-row__title {
  font-size: 0.9375rem;
  font-weight: 650;
  line-height: 1.35;
  letter-spacing: -0.005em;
}

.index-row__summary {
  font-size: 0.8125rem;
  line-height: 1.45;
  color: var(--ink-soft);
  transition: color 180ms var(--ease-swift);
}

.index-row__arrow {
  width: 16px;
  height: 16px;
  color: var(--ink-soft);
  transition:
    color 180ms var(--ease-swift),
    transform 180ms var(--ease-swift);
}

.index-row:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: 2px;
}

.overview__side {
  display: flex;
  flex-direction: column;
  gap: 28px;
  min-width: 0;
}

.session-slip.p-card {
  border: 1px solid var(--ink);
  border-radius: var(--radius);
  background: var(--paper);
  box-shadow: 0 24px 48px -36px rgba(7, 42, 33, 0.55);
}

.session-slip :deep(.p-card-body) {
  padding: 22px;
}

.session-slip :deep(.p-card-content) {
  padding: 0;
}

.slip-head {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px 16px;
  padding-bottom: 12px;
  border-bottom: 2px solid var(--ink);
}

.slip-head h2 {
  font-size: 1.0625rem;
  font-weight: 700;
  line-height: 1.4;
  letter-spacing: -0.01em;
  color: var(--ink);
}

.slip-rows {
  margin-top: 6px;
}

.slip-row {
  display: grid;
  grid-template-columns: 82px minmax(0, 1fr);
  align-items: baseline;
  gap: 14px;
  padding: 11px 0;
  border-bottom: 1px solid var(--rule);
}

.slip-row:last-child {
  padding-bottom: 2px;
  border-bottom: 0;
}

.slip-row dt {
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

.slip-row dd {
  font-size: 0.875rem;
  line-height: 1.5;
  overflow-wrap: anywhere;
}

.slip-mono {
  font-family: var(--font-mono);
  font-size: 0.75rem;
  letter-spacing: -0.01em;
  white-space: nowrap;
  color: var(--ink-soft);
}

.slip-row dd.slip-mono--strong {
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--ink);
}

.slip-row dd .slip-mono {
  margin-left: 6px;
}

.runtime {
  min-width: 0;
}

.section-head--compact {
  padding-bottom: 10px;
}

.spec {
  display: flex;
  flex-direction: column;
}

.spec__row {
  display: grid;
  grid-template-columns: 82px minmax(0, 1fr);
  gap: 14px;
  padding: 12px 0;
  border-bottom: 1px solid var(--rule);
}

.spec__row:last-child {
  padding-bottom: 0;
  border-bottom: 0;
}

.spec dt {
  padding-top: 2px;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

.spec dd {
  font-size: 0.8125rem;
  line-height: 1.55;
  color: var(--ink-soft);
}

.spec code {
  font-family: var(--font-mono);
  font-size: 0.75rem;
  color: var(--ink);
}

@media (hover: hover) {
  .index-row:hover {
    background: var(--ledger);
    color: var(--on-ledger);
  }

  .index-row:hover .index-row__icon {
    color: var(--signal);
  }

  .index-row:hover .index-row__summary {
    color: var(--on-ledger-muted);
  }

  .index-row:hover .index-row__arrow {
    color: var(--signal);
    transform: translateX(3px);
  }
}

@media (max-width: 1200px) {
  .overview__grid {
    grid-template-columns: minmax(0, 1fr);
    gap: 32px;
  }

  .overview__side {
    display: grid;
    grid-template-columns: minmax(0, 380px) minmax(0, 1fr);
    align-items: start;
    gap: 32px;
  }
}

@media (max-width: 760px) {
  .overview__side {
    grid-template-columns: minmax(0, 1fr);
    gap: 28px;
  }
}

@media (max-width: 480px) {
  .index-row {
    gap: 12px;
    padding: 12px 10px;
  }

  .section-head {
    flex-wrap: wrap;
    gap: 4px 12px;
  }

  .slip-row,
  .spec__row {
    grid-template-columns: 74px minmax(0, 1fr);
    gap: 12px;
  }

  .session-slip :deep(.p-card-body) {
    padding: 18px;
  }
}

@media (prefers-reduced-motion: reduce) {
  .index-row,
  .index-row__icon,
  .index-row__summary,
  .index-row__arrow {
    transition: none;
  }
}
</style>
