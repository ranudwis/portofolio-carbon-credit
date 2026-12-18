<script setup lang="ts">
defineProps<{
  title: string
  lead: string
}>()
</script>

<template>
  <header class="page-head">
    <h1>{{ title }}</h1>
    <p class="page-head__lead">{{ lead }}</p>
  </header>
</template>

<style scoped>
.page-head {
  padding-bottom: 18px;
  border-bottom: 2px solid var(--ink);
}

.page-head h1 {
  font-size: 1.875rem;
  font-weight: 720;
  line-height: 1.1;
  letter-spacing: -0.028em;
  color: var(--ink);
  text-wrap: balance;
}

.page-head__lead {
  max-width: 62ch;
  margin-top: 10px;
  font-size: 0.9375rem;
  line-height: 1.55;
  color: var(--ink-soft);
}
</style>
