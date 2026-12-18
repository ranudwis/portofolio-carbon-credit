<script setup lang="ts">
import { computed } from 'vue'

const CENTER = 320

function wavyRing(base: number, amplitude: number, lobes: number, phase = 0): string {
  if (amplitude === 0) {
    return `M ${CENTER + base} ${CENTER} A ${base} ${base} 0 1 1 ${CENTER - base} ${CENTER} A ${base} ${base} 0 1 1 ${CENTER + base} ${CENTER} Z`
  }

  const steps = 420
  const points: string[] = []
  for (let index = 0; index <= steps; index += 1) {
    const angle = (index / steps) * Math.PI * 2
    const radius = base + amplitude * Math.cos(lobes * angle + phase)
    const x = CENTER + radius * Math.cos(angle)
    const y = CENTER + radius * Math.sin(angle)
    points.push(`${index === 0 ? 'M' : 'L'}${x.toFixed(1)} ${y.toFixed(1)}`)
  }
  return `${points.join(' ')} Z`
}

interface RingSpec {
  base: number
  amplitude: number
  lobes: number
  phase?: number
  opacity: number
  width?: number
}

const ringSpecs: RingSpec[] = [
  { base: 306, amplitude: 5, lobes: 16, opacity: 0.3 },
  { base: 296, amplitude: 10, lobes: 16, phase: Math.PI / 16, opacity: 0.55 },
  { base: 284, amplitude: 8, lobes: 24, opacity: 0.42 },
  { base: 272, amplitude: 12, lobes: 24, phase: Math.PI / 24, opacity: 0.32 },
  { base: 256, amplitude: 16, lobes: 12, opacity: 0.5, width: 1 },
  { base: 242, amplitude: 12, lobes: 12, phase: Math.PI / 12, opacity: 0.3 },
  { base: 228, amplitude: 6, lobes: 36, opacity: 0.4 },
  { base: 214, amplitude: 0, lobes: 1, opacity: 0.55, width: 1.2 },
  { base: 204, amplitude: 0, lobes: 1, opacity: 0.3 },
  { base: 190, amplitude: 5, lobes: 48, opacity: 0.32 },
  { base: 156, amplitude: 34, lobes: 12, opacity: 0.5, width: 1 },
  { base: 148, amplitude: 30, lobes: 12, phase: Math.PI / 12, opacity: 0.32 },
  { base: 128, amplitude: 22, lobes: 18, opacity: 0.42 },
  { base: 112, amplitude: 16, lobes: 18, phase: Math.PI / 18, opacity: 0.3 },
  { base: 88, amplitude: 4, lobes: 32, opacity: 0.38 },
  { base: 60, amplitude: 0, lobes: 1, opacity: 0.35 },
  { base: 38, amplitude: 6, lobes: 8, opacity: 0.5 },
  { base: 12, amplitude: 0, lobes: 1, opacity: 0.45 },
]

const rings = computed(() =>
  ringSpecs.map((spec) => ({
    d: wavyRing(spec.base, spec.amplitude, spec.lobes, spec.phase ?? 0),
    opacity: spec.opacity,
    width: spec.width ?? 0.8,
  })),
)
</script>

<template>
  <svg class="guilloche" viewBox="0 0 640 640" fill="none" aria-hidden="true" focusable="false">
    <g stroke="currentColor">
      <path
        v-for="(ring, index) in rings"
        :key="index"
        :d="ring.d"
        :stroke-width="ring.width"
        :stroke-opacity="ring.opacity"
      />
    </g>
  </svg>
</template>

<style scoped>
.guilloche {
  display: block;
  width: 100%;
  height: auto;
}
</style>
