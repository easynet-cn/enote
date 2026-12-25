<script setup lang="ts">
withDefaults(
  defineProps<{
    size?: 'md' | 'sm'
    label?: string
    disabled?: boolean
  }>(),
  {
    size: 'md',
    label: undefined,
    disabled: false,
  },
)

const model = defineModel<boolean>({ required: true })
</script>

<template>
  <button
    type="button"
    role="switch"
    :aria-checked="model"
    :aria-label="label"
    :disabled="disabled"
    class="relative shrink-0 rounded-full transition-colors focus:outline-none focus:ring-2 focus:ring-indigo-500 disabled:opacity-50"
    :class="[size === 'sm' ? 'w-9 h-[18px]' : 'w-10 h-5', model ? 'bg-indigo-600' : 'bg-edge-dark']"
    @click="model = !model"
  >
    <span
      class="absolute top-0.5 left-0.5 rounded-full bg-white shadow-sm transition-transform"
      :class="[
        size === 'sm' ? 'w-3.5 h-3.5' : 'w-4 h-4',
        model ? (size === 'sm' ? 'translate-x-[18px]' : 'translate-x-5') : '',
      ]"
    />
  </button>
</template>
