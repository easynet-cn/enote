<script setup lang="ts">
import { useSetupWizardState } from './wizardContext'

const wizard = useSetupWizardState()
</script>

<template>
  <div class="space-y-3">
    <div
      v-for="opt in wizard.backendOptions"
      :key="opt.value"
      @click="wizard.selectBackend(opt.value)"
      class="flex items-center gap-4 p-4 rounded-xl border-2 cursor-pointer transition-all"
      :class="
        wizard.backendKind === opt.value
          ? 'border-indigo-600 bg-indigo-50/50'
          : 'border-edge hover:border-slate-300'
      "
    >
      <div
        class="w-10 h-10 rounded-lg flex items-center justify-center"
        :class="
          wizard.backendKind === opt.value
            ? 'bg-indigo-100 text-indigo-600'
            : 'bg-surface-dim text-content-secondary'
        "
      >
        <component :is="opt.icon" class="w-5 h-5" />
      </div>
      <div class="flex-1">
        <div class="font-medium text-content">{{ opt.label }}</div>
        <div class="text-sm text-content-secondary">{{ opt.desc }}</div>
      </div>
      <div
        class="w-5 h-5 rounded-full border-2 flex items-center justify-center"
        :class="wizard.backendKind === opt.value ? 'border-indigo-600' : 'border-slate-300'"
      >
        <div
          v-if="wizard.backendKind === opt.value"
          class="w-2.5 h-2.5 rounded-full bg-indigo-600"
        />
      </div>
    </div>
  </div>
</template>
