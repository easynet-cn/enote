<script setup lang="ts">
import { open } from '@tauri-apps/plugin-dialog'

const props = defineProps<{
  label: string
  modelValue: string
}>()

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void
}>()

const selectFile = async () => {
  const path = await open({
    title: props.label,
    filters: [{ name: 'Certificate', extensions: ['pem', 'crt', 'key'] }],
  })
  if (path) {
    emit('update:modelValue', path as string)
  }
}
</script>

<template>
  <div class="flex items-center gap-2">
    <label class="text-sm text-content-secondary w-24 flex-shrink-0">{{ label }}</label>
    <input
      :value="modelValue"
      @input="emit('update:modelValue', ($event.target as HTMLInputElement).value)"
      class="flex-1 px-3 py-1.5 text-sm border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
      placeholder="..."
    />
    <button
      @click="selectFile"
      class="px-2 py-1.5 text-xs bg-surface-dim text-content-secondary rounded hover:bg-slate-200 transition-colors"
    >
      ...
    </button>
  </div>
</template>
