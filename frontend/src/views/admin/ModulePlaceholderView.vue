<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import AdminPageHeader from '@/components/admin/AdminPageHeader.vue'
import UiIcon from '@/components/UiIcon.vue'
import { modulePages } from '@/navigation'

const route = useRoute()
const router = useRouter()

const modulePage = computed(() => modulePages.find((page) => page.routeName === route.name) ?? null)

function backToOverview() {
  void router.push({ name: 'portfolio' })
}
</script>

<template>
  <div v-if="modulePage" class="placeholder-view">
    <AdminPageHeader :title="modulePage.label" :lead="modulePage.summary" />

    <Card class="reserved-sheet">
      <template #content>
        <header class="reserved-sheet__head">
          <h2>No screen is wired here yet.</h2>
          <Tag value="Reserved" class="reserved-mark" />
        </header>

        <p class="reserved-sheet__copy">{{ modulePage.placeholder }}</p>
        <p class="reserved-sheet__note">
          The route, navigation entry and page frame are ready. Features and data views come later.
        </p>

        <Button type="button" class="back-button" @click="backToOverview">
          <UiIcon name="arrow-left" class="back-button__icon" />
          <span>Back to overview</span>
        </Button>
      </template>
    </Card>
  </div>
</template>

<style scoped>
.reserved-sheet.p-card {
  max-width: 780px;
  margin-top: 28px;
  border: 1px solid var(--rule);
  border-radius: var(--radius);
  background: var(--paper);
  box-shadow: none;
}

.reserved-sheet :deep(.p-card-body) {
  padding: 26px 28px;
}

.reserved-sheet :deep(.p-card-content) {
  padding: 0;
}

.reserved-sheet__head {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px 16px;
}

.reserved-sheet__head h2 {
  font-size: 1.375rem;
  font-weight: 720;
  line-height: 1.15;
  letter-spacing: -0.022em;
  color: var(--ink);
  text-wrap: balance;
}

.reserved-mark.p-tag {
  padding: 4px 8px 3px;
  border: 1px solid rgba(11, 58, 45, 0.4);
  border-radius: var(--radius);
  background: transparent;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.2;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  white-space: nowrap;
  color: var(--ledger);
}

.reserved-sheet__copy {
  max-width: 58ch;
  margin-top: 12px;
  font-size: 0.9375rem;
  line-height: 1.6;
  color: var(--ink-soft);
}

.reserved-sheet__note {
  max-width: 58ch;
  margin-top: 10px;
  font-size: 0.8125rem;
  line-height: 1.55;
  color: var(--ink-soft);
}

.back-button.p-button {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  margin-top: 22px;
  padding: 9px 14px;
  border: 1px solid var(--ledger);
  border-radius: var(--radius);
  background: var(--ledger);
  color: var(--on-ledger);
  font-size: 0.8125rem;
  font-weight: 600;
  line-height: 1.4;
  box-shadow: none;
  transition:
    background-color 160ms var(--ease-swift),
    border-color 160ms var(--ease-swift),
    color 160ms var(--ease-swift);
}

.back-button.p-button:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: 2px;
  box-shadow: none;
}

.back-button__icon {
  width: 16px;
  height: 16px;
}

@media (hover: hover) {
  .back-button.p-button:hover {
    border-color: var(--ledger);
    background: transparent;
    color: var(--ledger);
  }
}

@media (max-width: 480px) {
  .reserved-sheet :deep(.p-card-body) {
    padding: 20px;
  }

  .reserved-sheet__head h2 {
    font-size: 1.25rem;
  }
}

@media (prefers-reduced-motion: reduce) {
  .back-button.p-button {
    transition: none;
  }
}
</style>
