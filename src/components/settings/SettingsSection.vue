<script setup lang="ts">
defineProps<{
  title?: string
  description?: string
}>()
</script>

<template>
  <section class="rounded-xl border border-edge bg-surface p-4">
    <div v-if="title || $slots.actions" class="mb-3 flex items-start justify-between gap-3">
      <div v-if="title">
        <h3 class="text-sm font-semibold text-content">{{ title }}</h3>
        <p v-if="description" class="mt-0.5 text-xs text-content-tertiary">{{ description }}</p>
      </div>
      <slot name="actions" />
    </div>
    <div class="space-y-3">
      <slot />
    </div>
  </section>
</template>
