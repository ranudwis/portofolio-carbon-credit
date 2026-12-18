<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import {
  formatCompactCredits,
  formatCredits,
  formatDateTime,
  formatShortDate,
  formatSignedCredits,
  formatTime,
  type CreditEvent,
} from '@/utils/overview'

const props = defineProps<{
  events: CreditEvent[]
}>()

const root = ref<HTMLElement | null>(null)
const width = ref(640)
let observer: ResizeObserver | null = null

function measure() {
  const element = root.value
  if (!element) return
  const measured = Math.round(element.getBoundingClientRect().width)
  if (measured > 0) width.value = measured
}

onMounted(() => {
  measure()
  if (typeof ResizeObserver !== 'undefined') {
    observer = new ResizeObserver((entries) => {
      const entry = entries[0]
      if (!entry) return
      const measured = Math.round(entry.contentRect.width)
      if (measured > 0) width.value = measured
    })
    if (root.value) observer.observe(root.value)
  }
})

onBeforeUnmount(() => {
  observer?.disconnect()
  observer = null
})

function niceCeil(value: number): number {
  if (!Number.isFinite(value) || value <= 0) return 1
  const exponent = Math.floor(Math.log10(value))
  const fraction = value / 10 ** exponent
  const nice =
    fraction <= 1 ? 1 : fraction <= 2 ? 2 : fraction <= 2.5 ? 2.5 : fraction <= 5 ? 5 : 10
  return nice * 10 ** exponent
}

const chart = computed(() => {
  const events = props.events
  if (events.length === 0) return null

  const chartWidth = Math.max(width.value, 280)
  const chartHeight = chartWidth < 520 ? 260 : 300
  const margin = { top: 18, right: 20, bottom: 34, left: 62 }
  const innerWidth = Math.max(chartWidth - margin.left - margin.right, 120)
  const innerHeight = Math.max(chartHeight - margin.top - margin.bottom, 90)
  const count = events.length

  const maxBalance = events.reduce(
    (maximum, event) => Math.max(maximum, event.holdingBalance, event.retiredBalance),
    0,
  )
  const yMax = niceCeil(maxBalance * 1.08)
  const step = yMax / 4
  const yAt = (value: number) => margin.top + innerHeight * (1 - value / yMax)
  const xAt = (index: number) => margin.left + ((index + 0.5) / count) * innerWidth

  const yTicks = [0, 1, 2, 3, 4].map((index) => {
    const value = step * index
    return { value, y: yAt(value), label: formatCompactCredits(value) }
  })

  const stepPath = (getValue: (event: CreditEvent) => number) => {
    let path = `M ${margin.left} ${yAt(0)}`
    events.forEach((event, index) => {
      const x = xAt(index)
      const previous = index === 0 ? 0 : getValue(events[index - 1]!)
      path += ` L ${x.toFixed(2)} ${yAt(previous).toFixed(2)} L ${x.toFixed(2)} ${yAt(getValue(event)).toFixed(2)}`
    })
    path += ` L ${(margin.left + innerWidth).toFixed(2)} ${yAt(getValue(events[count - 1]!)).toFixed(2)}`
    return path
  }

  const markers = events.flatMap((event, index) => {
    const items: Array<{
      key: string
      x: number
      y: number
      series: 'holding' | 'retired'
      title: string
    }> = []
    if (event.holdingDelta !== 0) {
      items.push({
        key: `${event.id}-holding`,
        x: xAt(index),
        y: yAt(event.holdingBalance),
        series: 'holding',
        title: `${formatDateTime(event.created)} · holding ${formatSignedCredits(event.holdingDelta)} → ${formatCredits(event.holdingBalance)}`,
      })
    }
    if (event.retiredDelta !== 0) {
      items.push({
        key: `${event.id}-retired`,
        x: xAt(index),
        y: yAt(event.retiredBalance),
        series: 'retired',
        title: `${formatDateTime(event.created)} · retired ${formatSignedCredits(event.retiredDelta)} → ${formatCredits(event.retiredBalance)}`,
      })
    }
    return items
  })

  const spacing = innerWidth / count
  const labelStep = Math.max(1, Math.ceil(56 / spacing))
  const xTicks = events
    .map((event, index) => {
      if (index % labelStep !== 0 && index !== count - 1) return null
      const previous: CreditEvent | null = index > 0 ? (events[index - 1] ?? null) : null
      const sameDay =
        previous !== null && previous.created.slice(0, 10) === event.created.slice(0, 10)
      return {
        key: `${event.id}-tick`,
        x: xAt(index),
        label: sameDay ? formatTime(event.created) : formatShortDate(event.created),
        aria: formatDateTime(event.created),
      }
    })
    .filter((tick): tick is NonNullable<typeof tick> => tick !== null)

  return {
    width: chartWidth,
    height: chartHeight,
    margin,
    zeroY: yAt(0),
    yTicks,
    xTicks,
    holdingPath: stepPath((event) => event.holdingBalance),
    retiredPath: stepPath((event) => event.retiredBalance),
    markers,
  }
})

const summary = computed(() => {
  const events = props.events
  if (events.length === 0) return 'No credit movements recorded.'
  const last = events[events.length - 1]!
  return `Stepped line chart of credit balances across ${events.length} ${events.length === 1 ? 'movement' : 'movements'}. Holding balance ends at ${formatCredits(last.holdingBalance)} credits and retired balance ends at ${formatCredits(last.retiredBalance)} credits.`
})
</script>

<template>
  <figure ref="root" class="credit-chart">
    <div class="credit-chart__legend" aria-hidden="true">
      <span class="credit-chart__key">
        <span class="credit-chart__swatch credit-chart__swatch--holding"></span>
        Holding
      </span>
      <span class="credit-chart__key">
        <span class="credit-chart__swatch credit-chart__swatch--retired"></span>
        Retired
      </span>
    </div>

    <svg
      v-if="chart"
      :width="chart.width"
      :height="chart.height"
      :viewBox="`0 0 ${chart.width} ${chart.height}`"
      role="img"
      :aria-label="summary"
    >
      <title>Credit balance over time</title>

      <g class="credit-chart__grid">
        <line
          v-for="tick in chart.yTicks"
          :key="`grid-${tick.value}`"
          :x1="chart.margin.left"
          :x2="chart.width - chart.margin.right"
          :y1="tick.y"
          :y2="tick.y"
        />
      </g>

      <line
        class="credit-chart__baseline"
        :x1="chart.margin.left"
        :x2="chart.width - chart.margin.right"
        :y1="chart.zeroY"
        :y2="chart.zeroY"
      />

      <g class="credit-chart__tick-marks">
        <line
          v-for="tick in chart.xTicks"
          :key="`tick-${tick.key}`"
          :x1="tick.x"
          :x2="tick.x"
          :y1="chart.zeroY"
          :y2="chart.zeroY + 4"
        />
      </g>

      <g class="credit-chart__axis-labels" aria-hidden="true">
        <text
          v-for="tick in chart.yTicks"
          :key="`y-${tick.value}`"
          :x="chart.margin.left - 10"
          :y="tick.y + 3.5"
          text-anchor="end"
        >
          {{ tick.label }}
        </text>
        <text
          v-for="tick in chart.xTicks"
          :key="`x-${tick.key}`"
          :x="tick.x"
          :y="chart.zeroY + 20"
          text-anchor="middle"
        >
          {{ tick.label }}
        </text>
      </g>

      <path class="credit-chart__line credit-chart__line--retired" :d="chart.retiredPath" />
      <path class="credit-chart__line credit-chart__line--holding" :d="chart.holdingPath" />

      <g v-for="marker in chart.markers" :key="marker.key">
        <title>{{ marker.title }}</title>
        <circle
          :cx="marker.x"
          :cy="marker.y"
          r="4.5"
          :class="`credit-chart__marker credit-chart__marker--${marker.series}`"
        />
      </g>
    </svg>
  </figure>
</template>

<style scoped>
.credit-chart {
  min-width: 0;
  margin: 0;
}

.credit-chart__legend {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 20px;
  margin-bottom: 12px;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  font-weight: 600;
  line-height: 1.4;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--ink-soft);
}

.credit-chart__key {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.credit-chart__swatch {
  display: inline-block;
  width: 22px;
  height: 0;
  border-top: 2px solid var(--ledger);
}

.credit-chart__swatch--retired {
  border-top: 2px dashed var(--ink-soft);
}

.credit-chart svg {
  display: block;
  width: 100%;
  max-width: 100%;
  height: auto;
  overflow: visible;
}

.credit-chart__grid line {
  stroke: var(--rule);
  stroke-width: 1;
}

.credit-chart__baseline {
  stroke: var(--ink-soft);
  stroke-width: 1;
  opacity: 0.55;
}

.credit-chart__tick-marks line {
  stroke: var(--ink-soft);
  stroke-width: 1;
  opacity: 0.55;
}

.credit-chart__axis-labels text {
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 500;
  letter-spacing: 0.02em;
  fill: var(--ink-soft);
  font-variant-numeric: tabular-nums;
}

.credit-chart__line {
  fill: none;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.credit-chart__line--holding {
  stroke: var(--ledger);
  stroke-width: 2.5;
}

.credit-chart__line--retired {
  stroke: var(--ink-soft);
  stroke-width: 1.5;
  stroke-dasharray: 5 4;
}

.credit-chart__marker {
  stroke-width: 2;
}

.credit-chart__marker--holding {
  fill: var(--paper);
  stroke: var(--ledger);
}

.credit-chart__marker--retired {
  fill: var(--paper);
  stroke: var(--ink-soft);
}
</style>
