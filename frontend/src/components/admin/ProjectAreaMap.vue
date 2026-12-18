<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { formatLatLng, type ProjectMapArea } from '@/utils/overview'

const props = defineProps<{
  area: ProjectMapArea
}>()

const TILE_SIZE = 256
const OSM_TILE_BASE = 'https://tile.openstreetmap.org'
const OSM_COPYRIGHT = 'https://www.openstreetmap.org/copyright'

const canvas = ref<HTMLElement | null>(null)
const width = ref(640)
const height = ref(300)
const failedTiles = ref(0)
let observer: ResizeObserver | null = null

function measure() {
  const element = canvas.value
  if (!element) return
  const rect = element.getBoundingClientRect()
  if (rect.width > 0) width.value = Math.round(rect.width)
  if (rect.height > 0) height.value = Math.round(rect.height)
}

onMounted(() => {
  measure()
  if (typeof ResizeObserver !== 'undefined') {
    observer = new ResizeObserver((entries) => {
      const entry = entries[0]
      if (!entry) return
      const measuredWidth = Math.round(entry.contentRect.width)
      const measuredHeight = Math.round(entry.contentRect.height)
      if (measuredWidth > 0) width.value = measuredWidth
      if (measuredHeight > 0) height.value = measuredHeight
    })
    if (canvas.value) observer.observe(canvas.value)
  }
})

onBeforeUnmount(() => {
  observer?.disconnect()
  observer = null
})

function project(lat: number, lng: number, zoom: number) {
  const scale = TILE_SIZE * 2 ** zoom
  const clampedLat = Math.max(-85.05112878, Math.min(85.05112878, lat))
  const sin = Math.sin((clampedLat * Math.PI) / 180)
  return {
    x: ((lng + 180) / 360) * scale,
    y: (0.5 - Math.log((1 + sin) / (1 - sin)) / (4 * Math.PI)) * scale,
  }
}

const bounds = computed(() => {
  const points = props.area.area
  if (points.length === 0) return null

  let minLat = Infinity
  let maxLat = -Infinity
  let minLng = Infinity
  let maxLng = -Infinity
  for (const point of points) {
    minLat = Math.min(minLat, point.lat)
    maxLat = Math.max(maxLat, point.lat)
    minLng = Math.min(minLng, point.lng)
    maxLng = Math.max(maxLng, point.lng)
  }
  return {
    minLat,
    maxLat,
    minLng,
    maxLng,
    centerLat: (minLat + maxLat) / 2,
    centerLng: (minLng + maxLng) / 2,
  }
})

const layout = computed(() => {
  const box = bounds.value
  if (!box) return null

  const mapWidth = Math.max(width.value, 240)
  const mapHeight = Math.max(height.value, 160)
  const padding = Math.max(22, Math.min(44, Math.min(mapWidth, mapHeight) * 0.12))

  let zoom = 18
  for (; zoom > 1; zoom -= 1) {
    const topLeft = project(box.maxLat, box.minLng, zoom)
    const bottomRight = project(box.minLat, box.maxLng, zoom)
    if (
      bottomRight.x - topLeft.x <= mapWidth - padding * 2 &&
      bottomRight.y - topLeft.y <= mapHeight - padding * 2
    ) {
      break
    }
  }

  const topLeft = project(box.maxLat, box.minLng, zoom)
  const bottomRight = project(box.minLat, box.maxLng, zoom)
  const centerX = (topLeft.x + bottomRight.x) / 2
  const centerY = (topLeft.y + bottomRight.y) / 2
  const originX = centerX - mapWidth / 2
  const originY = centerY - mapHeight / 2

  const tileCount = 2 ** zoom
  const minTileX = Math.floor(originX / TILE_SIZE)
  const maxTileX = Math.floor((originX + mapWidth - 1) / TILE_SIZE)
  const minTileY = Math.floor(originY / TILE_SIZE)
  const maxTileY = Math.floor((originY + mapHeight - 1) / TILE_SIZE)

  const tiles: Array<{ key: string; url: string; left: number; top: number }> = []
  for (let tileY = Math.max(0, minTileY); tileY <= Math.min(tileCount - 1, maxTileY); tileY += 1) {
    for (let tileX = minTileX; tileX <= maxTileX; tileX += 1) {
      const wrappedX = ((tileX % tileCount) + tileCount) % tileCount
      tiles.push({
        key: `${zoom}-${tileX}-${tileY}`,
        url: `${OSM_TILE_BASE}/${zoom}/${wrappedX}/${tileY}.png`,
        left: tileX * TILE_SIZE - originX,
        top: tileY * TILE_SIZE - originY,
      })
    }
  }

  const points = props.area.area.map((point) => {
    const projected = project(point.lat, point.lng, zoom)
    return { x: projected.x - originX, y: projected.y - originY }
  })
  const polygon = points.map((point) => `${point.x.toFixed(1)},${point.y.toFixed(1)}`).join(' ')
  const centroid = {
    x: points.reduce((sum, point) => sum + point.x, 0) / points.length,
    y: points.reduce((sum, point) => sum + point.y, 0) / points.length,
  }

  return {
    width: mapWidth,
    height: mapHeight,
    zoom,
    tiles,
    polygon,
    centroid,
    openStreetMapUrl: `https://www.openstreetmap.org/#map=${zoom}/${box.centerLat.toFixed(5)}/${box.centerLng.toFixed(5)}`,
  }
})

watch(layout, () => {
  failedTiles.value = 0
})

function handleTileError(event: Event) {
  const image = event.target as HTMLImageElement | null
  if (image) image.style.visibility = 'hidden'
  failedTiles.value += 1
}

const mapLabel = computed(() => {
  const box = bounds.value
  if (!box) return `Map of ${props.area.name}`
  return `OpenStreetMap showing the ${props.area.name} polygon in ${props.area.projectName}, centred at ${formatLatLng(box.centerLat, box.centerLng)}.`
})
</script>

<template>
  <article class="area-map">
    <header class="area-map__head">
      <h3>{{ area.name }}</h3>
      <p class="area-map__meta">
        <span>{{ area.projectName }}</span>
        <span aria-hidden="true">/</span>
        <span>{{ area.carbonCategoryName || 'Uncategorised' }}</span>
      </p>
    </header>

    <figure class="area-map__frame">
      <div ref="canvas" class="area-map__canvas">
        <div class="area-map__layer" role="img" :aria-label="mapLabel">
          <img
            v-for="tile in layout?.tiles ?? []"
            :key="tile.key"
            class="area-map__tile"
            :src="tile.url"
            :style="{ left: `${tile.left}px`, top: `${tile.top}px` }"
            alt=""
            draggable="false"
            loading="lazy"
            decoding="async"
            @error="handleTileError"
          />
          <svg
            v-if="layout"
            class="area-map__overlay"
            :viewBox="`0 0 ${layout.width} ${layout.height}`"
            preserveAspectRatio="none"
            aria-hidden="true"
            focusable="false"
          >
            <polygon class="area-map__polygon" :points="layout.polygon" />
            <circle
              class="area-map__centroid"
              :cx="layout.centroid.x"
              :cy="layout.centroid.y"
              r="5"
            />
          </svg>
        </div>

        <p v-if="failedTiles > 0" class="area-map__notice" role="status">
          Map tiles unavailable offline — polygon shown to scale.
        </p>

        <a class="area-map__attrib" :href="OSM_COPYRIGHT" target="_blank" rel="noopener noreferrer">
          © OpenStreetMap contributors
        </a>
      </div>

      <figcaption class="area-map__caption">
        <span class="area-map__coords">
          {{ bounds ? formatLatLng(bounds.centerLat, bounds.centerLng) : 'No coordinates' }}
        </span>
        <span class="area-map__caption-right">
          <span>{{ area.area.length }} vertices</span>
          <span aria-hidden="true">/</span>
          <a
            v-if="layout"
            class="area-map__link"
            :href="layout.openStreetMapUrl"
            target="_blank"
            rel="noopener noreferrer"
          >
            Open map
          </a>
        </span>
      </figcaption>
    </figure>
  </article>
</template>

<style scoped>
.area-map {
  min-width: 0;
}

.area-map__head {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding-bottom: 10px;
}

.area-map__head h3 {
  font-size: 0.9375rem;
  font-weight: 700;
  line-height: 1.35;
  letter-spacing: -0.01em;
  color: var(--ink);
}

.area-map__meta {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 6px;
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.5;
  letter-spacing: 0.04em;
  color: var(--ink-soft);
}

.area-map__frame {
  margin: 0;
  overflow: hidden;
  border: 1px solid var(--ink);
  border-radius: var(--radius);
  background: var(--paper);
}

.area-map__canvas {
  position: relative;
  height: clamp(230px, 26vw, 310px);
  overflow: hidden;
  background: #dfe5d7;
}

.area-map__layer {
  position: absolute;
  inset: 0;
  overflow: hidden;
}

.area-map__tile {
  position: absolute;
  width: 256px;
  height: 256px;
  max-width: none;
  pointer-events: none;
  user-select: none;
  filter: saturate(0.74) contrast(0.96) brightness(1.02);
}

.area-map__overlay {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
}

.area-map__polygon {
  fill: rgba(11, 58, 45, 0.24);
  stroke: var(--ledger);
  stroke-width: 2.25;
  stroke-linejoin: round;
}

.area-map__centroid {
  fill: var(--signal);
  stroke: var(--ledger);
  stroke-width: 1.5;
}

.area-map__notice {
  position: absolute;
  top: 8px;
  left: 8px;
  z-index: 2;
  max-width: 78%;
  padding: 4px 7px;
  border: 1px solid var(--rule);
  border-radius: var(--radius);
  background: rgba(250, 251, 246, 0.94);
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.45;
  letter-spacing: 0.03em;
  color: var(--ink-soft);
}

.area-map__attrib {
  position: absolute;
  right: 6px;
  bottom: 6px;
  z-index: 2;
  padding: 2px 6px;
  border-radius: var(--radius);
  background: rgba(250, 251, 246, 0.92);
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.4;
  color: var(--ink-soft);
  text-decoration: none;
}

.area-map__attrib:hover {
  color: var(--ledger);
  text-decoration: underline;
  text-underline-offset: 3px;
}

.area-map__attrib:focus-visible,
.area-map__link:focus-visible {
  outline: 2px solid var(--ledger);
  outline-offset: 2px;
}

.area-map__caption {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 6px 12px;
  padding: 9px 10px;
  border-top: 1px solid var(--rule);
  background: var(--paper);
  font-family: var(--font-mono);
  font-size: 0.625rem;
  line-height: 1.5;
  letter-spacing: 0.04em;
  color: var(--ink-soft);
  font-variant-numeric: tabular-nums;
}

.area-map__caption-right {
  display: inline-flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 6px;
}

.area-map__link {
  font-weight: 600;
  color: var(--ledger);
  text-decoration: underline;
  text-underline-offset: 3px;
}

.area-map__link:hover {
  color: var(--ledger-deep);
}

@media (max-width: 640px) {
  .area-map__canvas {
    height: 230px;
  }
}
</style>
