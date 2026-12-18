<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import AdminPageHeader from '@/components/admin/AdminPageHeader.vue'
import CreditChart from '@/components/admin/CreditChart.vue'
import ProjectAreaMap from '@/components/admin/ProjectAreaMap.vue'
import { ROLE_PROJECT_COMPONENT_MANAGE, useAuthStore } from '@/stores/auth'
import {
  formatCredits,
  formatDateTime,
  formatSignedCredits,
  formatVintage,
  lineDeltaLabel,
  loadOverview,
  loadProjectMap,
  movementTitle,
  type CreditLot,
  type CreditOverview,
  type ProjectMapArea,
} from '@/utils/overview'

interface PositionColumn {
  key: 'holding' | 'retired'
  label: string
  total: number
  lots: CreditLot[]
  empty: string
}

const auth = useAuthStore()
const session = computed(() => auth.session)
const canManageProjectComponents = computed(() => auth.hasRole(ROLE_PROJECT_COMPONENT_MANAGE))

const overview = ref<CreditOverview | null>(null)
const overviewLoading = ref(true)
const overviewError = ref<string | null>(null)

const projectMap = ref<ProjectMapArea[] | null>(null)
const mapLoading = ref(false)
const mapError = ref<string | null>(null)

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

async function loadOverviewData() {
  if (!session.value) return
  overviewLoading.value = true
  overviewError.value = null
  try {
    overview.value = await loadOverview(session.value.tenantId)
  } catch (error) {
    overview.value = null
    overviewError.value = describeError(error)
  } finally {
    overviewLoading.value = false
  }
}

async function loadMapData() {
  if (!session.value || !canManageProjectComponents.value) {
    projectMap.value = null
    return
  }
  mapLoading.value = true
  mapError.value = null
  try {
    projectMap.value = await loadProjectMap(session.value.tenantId)
  } catch (error) {
    projectMap.value = null
    mapError.value = describeError(error)
  } finally {
    mapLoading.value = false
  }
}

onMounted(() => {
  void loadOverviewData()
  void loadMapData()
})

const positionColumns = computed<PositionColumn[]>(() => {
  const data = overview.value
  if (!data) return []
  return [
    {
      key: 'holding',
      label: 'Holding credit',
      total: data.holdingTotal,
      lots: data.holdingLots,
      empty: 'No holding credits in this tenant yet.',
    },
    {
      key: 'retired',
      label: 'Retired credit',
      total: data.retiredTotal,
      lots: data.retiredLots,
      empty: 'No credits have been retired by this tenant yet.',
    },
  ]
})

const asOfLabel = computed(() => {
  const events = overview.value?.events ?? []
  if (events.length === 0) return 'No movements yet'
  return `As of ${formatDateTime(events[events.length - 1]!.created)}`
})

const movementMeta = computed(() => {
  const count = overview.value?.events.length ?? 0
  return `${count} ${count === 1 ? 'movement' : 'movements'}`
})

const mapMeta = computed(() => {
  if (mapLoading.value) return 'Loading areas'
  return `${projectMap.value?.length ?? 0} ${projectMap.value?.length === 1 ? 'area' : 'areas'}`
})
</script>

<template>
  <div v-if="session" class="overview">
    <AdminPageHeader
      title="Overview"
      lead="Holding and retired credits by project and report vintage, with every addition and subtraction that built the balance."
    />

    <div v-if="overviewLoading" class="overview-state" role="status" aria-live="polite">
      <p>Reading the credit register…</p>
    </div>

    <div v-else-if="overviewError" class="overview-state overview-state--error" role="alert">
      <p class="overview-state__title">Could not read the credit register.</p>
      <p class="overview-state__detail">{{ overviewError }}</p>
      <Button type="button" class="retry-button" @click="loadOverviewData">Try again</Button>
    </div>

    <template v-else-if="overview">
      <section class="position" aria-labelledby="position-title">
        <div class="position__band">
          <header class="position__mast">
            <h2 id="position-title">Credit position</h2>
            <p class="position__asof">{{ asOfLabel }}</p>
          </header>

          <div class="position__grid">
            <section
              v-for="column in positionColumns"
              :key="column.key"
              class="position__col"
              :aria-labelledby="`position-${column.key}`"
            >
              <header class="position__col-head">
                <h3 :id="`position-${column.key}`">{{ column.label }}</h3>
              </header>

              <p class="position__total">
                <span class="position__value">{{ formatCredits(column.total) }}</span>
                <span class="position__unit">credits</span>
              </p>

              <h4 class="lots__title">By project &amp; vintage</h4>

              <ul v-if="column.lots.length" class="lots">
                <li
                  v-for="lot in column.lots"
                  :key="`${lot.projectComponentId}-${lot.reportId}-${lot.vintage}`"
                  class="lot"
                >
                  <div class="lot__text">
                    <p class="lot__component">
                      {{ lot.projectName }} · {{ lot.projectComponentName }}
                    </p>
                    <p class="lot__meta">
                      <span>{{ lot.carbonCategoryName || 'Uncategorised' }}</span>
                      <span aria-hidden="true">/</span>
                      <span>Vintage {{ formatVintage(lot.vintage) }}</span>
                    </p>
                  </div>
                  <p class="lot__amount">{{ formatCredits(lot.amount) }}</p>
                </li>
              </ul>
              <p v-else class="lots__empty">{{ column.empty }}</p>
            </section>
          </div>
        </div>
      </section>

      <section class="movement" aria-labelledby="movement-title">
        <header class="section-head">
          <h2 id="movement-title">Credit movement</h2>
          <p class="section-head__meta">{{ movementMeta }}</p>
        </header>

        <div v-if="overview.events.length" class="movement__grid">
          <CreditChart :events="overview.events" />

          <ol class="events" aria-label="Credit movements">
            <li v-for="event in overview.events" :key="event.id" class="event">
              <p class="event__date">{{ formatDateTime(event.created) }}</p>
              <h3 class="event__title">{{ movementTitle(event) }}</h3>

              <dl class="event__deltas">
                <div v-if="event.holdingDelta !== 0" class="event__delta">
                  <dt>Holding</dt>
                  <dd :class="event.holdingDelta > 0 ? 'is-add' : 'is-sub'">
                    {{ formatSignedCredits(event.holdingDelta) }}
                  </dd>
                </div>
                <div v-if="event.retiredDelta !== 0" class="event__delta">
                  <dt>Retired</dt>
                  <dd :class="event.retiredDelta > 0 ? 'is-add' : 'is-sub'">
                    {{ formatSignedCredits(event.retiredDelta) }}
                  </dd>
                </div>
              </dl>

              <ul
                v-if="event.lines.length > 1"
                class="event__lines"
                :aria-label="`Components affected by ${movementTitle(event)}`"
              >
                <li v-for="line in event.lines" :key="line.id" class="event__line">
                  <span class="event__line-name">{{ line.projectComponentName }}</span>
                  <span class="event__line-delta">{{ lineDeltaLabel(line) }}</span>
                </li>
              </ul>

              <p class="event__balance">
                After: {{ formatCredits(event.holdingBalance) }} holding
                <span aria-hidden="true">/</span>
                {{ formatCredits(event.retiredBalance) }} retired
              </p>
            </li>
          </ol>
        </div>

        <p v-else class="section-empty">No credit movements recorded for this tenant yet.</p>
      </section>

      <section
        v-if="canManageProjectComponents"
        class="project-map"
        aria-labelledby="project-map-title"
      >
        <header class="section-head">
          <h2 id="project-map-title">Project map</h2>
          <p class="section-head__meta">
            <span>OpenStreetMap</span>
            <span aria-hidden="true">/</span>
            <span>{{ mapMeta }}</span>
          </p>
        </header>

        <div v-if="mapLoading" class="section-state" role="status" aria-live="polite">
          <p>Reading project areas…</p>
        </div>

        <div v-else-if="mapError" class="section-state section-state--error" role="alert">
          <p class="section-state__title">Could not read the project map.</p>
          <p class="section-state__detail">{{ mapError }}</p>
          <Button type="button" class="retry-button" @click="loadMapData">Try again</Button>
        </div>

        <div v-else-if="projectMap && projectMap.length" class="map-grid">
          <ProjectAreaMap v-for="area in projectMap" :key="area.id" :area="area" />
        </div>

        <p v-else class="section-empty">No project component areas recorded for this tenant.</p>
      </section>
    </template>
  </div>
</template>

<style scoped>
.position {
  margin-top: 24px;
}

.position__band {
  padding: 24px clamp(22px, 3vw, 34px) 28px;
  border-radius: var(--radius);
  background: var(--ledger);
  color: var(--on-ledger);
}

.position__mast {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px 16px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--ledger-line);
}

.position__mast h2 {
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--signal);
}

.position__asof {
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.5;
  letter-spacing: 0.06em;
  font-variant-numeric: tabular-nums;
  color: var(--on-ledger-muted);
}

.position__grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  margin-top: 4px;
}

.position__col {
  min-width: 0;
  padding: 22px 30px 4px;
}

.position__col:first-child {
  padding-left: 0;
  border-right: 1px solid var(--ledger-line);
}

.position__col:last-child {
  padding-right: 0;
}

.position__col-head h3 {
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--signal);
}

.position__total {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 6px 12px;
  margin-top: 10px;
}

.position__value {
  font-family: var(--font-sans);
  font-size: clamp(2.5rem, 4.6vw, 4rem);
  font-weight: 760;
  font-stretch: 102%;
  line-height: 0.95;
  letter-spacing: -0.035em;
  font-variant-numeric: tabular-nums;
  color: var(--on-ledger);
  overflow-wrap: anywhere;
}

.position__unit {
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--on-ledger-muted);
}

.lots__title {
  margin-top: 24px;
  padding-top: 14px;
  border-top: 1px solid var(--ledger-line);
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--on-ledger-muted);
}

.lots {
  margin-top: 2px;
}

.lot {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 6px 16px;
  padding: 11px 0;
  border-bottom: 1px solid var(--ledger-line);
}

.lot:last-child {
  padding-bottom: 2px;
  border-bottom: 0;
}

.lot__text {
  min-width: 0;
}

.lot__component {
  font-size: 0.875rem;
  font-weight: 650;
  line-height: 1.35;
  color: var(--on-ledger);
  overflow-wrap: anywhere;
}

.lot__meta {
  display: flex;
  flex-wrap: wrap;
  gap: 3px 6px;
  margin-top: 3px;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.5;
  letter-spacing: 0.04em;
  color: var(--on-ledger-muted);
}

.lot__amount {
  flex: none;
  font-family: var(--font-mono);
  font-size: 0.8125rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: -0.01em;
  font-variant-numeric: tabular-nums;
  color: var(--on-ledger);
}

.lots__empty {
  margin-top: 10px;
  font-size: 0.875rem;
  line-height: 1.5;
  color: var(--on-ledger-muted);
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
  display: inline-flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 6px;
  font-family: var(--font-mono);
  font-size: 0.6875rem;
  line-height: 1.5;
  letter-spacing: 0.04em;
  font-variant-numeric: tabular-nums;
  color: var(--ink-soft);
}

.movement,
.project-map {
  margin-top: 36px;
}

.movement__grid {
  display: grid;
  grid-template-columns: minmax(0, 1.55fr) minmax(300px, 0.95fr);
  align-items: start;
  gap: 24px 36px;
  margin-top: 18px;
}

.events {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.event {
  padding: 14px 0;
  border-bottom: 1px solid var(--rule);
}

.event:first-child {
  padding-top: 2px;
}

.event:last-child {
  border-bottom: 0;
}

.event__date {
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  font-variant-numeric: tabular-nums;
  color: var(--ink-soft);
}

.event__title {
  margin-top: 4px;
  font-size: 0.9375rem;
  font-weight: 650;
  line-height: 1.35;
  letter-spacing: -0.005em;
  color: var(--ink);
}

.event__deltas {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 18px;
  margin-top: 8px;
}

.event__delta {
  display: flex;
  align-items: baseline;
  gap: 8px;
}

.event__delta dt {
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

.event__delta dd {
  font-family: var(--font-mono);
  font-size: 0.8125rem;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: -0.01em;
  font-variant-numeric: tabular-nums;
  color: var(--ink);
}

.event__delta dd.is-add {
  color: var(--ledger);
}

.event__lines {
  display: flex;
  flex-direction: column;
  gap: 4px;
  margin-top: 8px;
}

.event__line {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 2px 12px;
  font-size: 0.75rem;
  line-height: 1.45;
  color: var(--ink-soft);
}

.event__line-name {
  min-width: 0;
  overflow-wrap: anywhere;
}

.event__line-delta {
  flex: none;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.5;
  letter-spacing: -0.01em;
  font-variant-numeric: tabular-nums;
  color: var(--ink-soft);
}

.event__balance {
  margin-top: 8px;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.6;
  letter-spacing: 0.04em;
  font-variant-numeric: tabular-nums;
  color: var(--ink-soft);
}

.overview-state,
.section-state {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 8px;
  margin-top: 24px;
  padding: 14px 16px;
  border: 1px solid var(--rule);
  border-radius: var(--radius);
  font-size: 0.875rem;
  line-height: 1.55;
  color: var(--ink-soft);
}

.overview-state--error,
.section-state--error {
  border-color: rgba(181, 56, 34, 0.42);
  background: rgba(181, 56, 34, 0.06);
}

.overview-state__title,
.section-state__title {
  font-weight: 650;
  color: var(--stamp);
}

.section-empty {
  margin-top: 18px;
  padding: 14px 0;
  border-top: 1px solid var(--rule);
  border-bottom: 1px solid var(--rule);
  font-size: 0.875rem;
  line-height: 1.55;
  color: var(--ink-soft);
}

.retry-button.p-button {
  margin-top: 4px;
  padding: 8px 12px;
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
    color 160ms var(--ease-swift);
}

.retry-button.p-button:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: 2px;
  box-shadow: none;
}

.map-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 360px), 1fr));
  gap: 28px 24px;
  margin-top: 20px;
}

@media (hover: hover) {
  .retry-button.p-button:hover {
    background: transparent;
    color: var(--ledger);
  }
}

@media (max-width: 1100px) {
  .movement__grid {
    grid-template-columns: minmax(0, 1fr);
    gap: 20px;
  }

  .events {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 340px), 1fr));
    column-gap: 32px;
  }

  .event {
    padding-top: 14px;
  }
}

@media (max-width: 900px) {
  .position__grid {
    grid-template-columns: minmax(0, 1fr);
  }

  .position__col {
    padding: 22px 0 4px;
  }

  .position__col:first-child {
    padding-bottom: 22px;
    border-right: 0;
    border-bottom: 1px solid var(--ledger-line);
  }
}

@media (max-width: 640px) {
  .position__band {
    padding: 20px 18px 22px;
  }

  .position__value {
    font-size: clamp(2.25rem, 10.5vw, 3.25rem);
  }

  .lot {
    flex-wrap: wrap;
  }

  .section-head {
    flex-wrap: wrap;
    gap: 4px 12px;
  }

  .section-head__meta {
    justify-content: flex-start;
  }

  .events {
    display: flex;
  }
}

@media (prefers-reduced-motion: reduce) {
  .retry-button.p-button {
    transition: none;
  }
}
</style>
