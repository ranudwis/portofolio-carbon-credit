<script setup lang="ts">
import { computed } from 'vue'
import { iconPaths, type IconName } from '@/icons'

const props = defineProps<{
  name: IconName
}>()

const paths = computed(() => iconPaths[props.name])
</script>

<template>
  <svg
    class="ui-icon"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.5"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    focusable="false"
  >
    <path v-for="(d, index) in paths" :key="index" :d="d" />
  </svg>
</template>

<style scoped>
.ui-icon {
  display: block;
  width: 1em;
  height: 1em;
  flex: none;
}
</style>
