<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Check, X, Loader2 } from '@lucide/vue'
import { useSetupWizardState } from './wizardContext'

const wizard = useSetupWizardState()

const { t } = useI18n()
</script>

<template>
  <div class="flex flex-col items-center justify-center py-8">
    <div v-if="wizard.saving" class="flex flex-col items-center gap-4">
      <Loader2 class="w-8 h-8 text-indigo-600 animate-spin" />
      <p class="text-content-secondary">{{ t('setup.saving') }}</p>
    </div>
    <div v-else-if="wizard.saveError" class="flex flex-col items-center gap-4 text-center">
      <div class="w-12 h-12 bg-red-100 rounded-full flex items-center justify-center">
        <X class="w-6 h-6 text-red-600" />
      </div>
      <p class="text-red-600">{{ wizard.saveError }}</p>
      <button
        @click="wizard.currentStep = 1"
        class="px-4 py-2 bg-indigo-600 text-white rounded-lg hover:bg-indigo-700 transition-colors"
      >
        {{ t('setup.prev') }}
      </button>
    </div>
    <div v-else class="flex flex-col items-center gap-4">
      <div class="w-12 h-12 bg-green-100 rounded-full flex items-center justify-center">
        <Check class="w-6 h-6 text-green-600" />
      </div>
      <p class="text-content font-medium">{{ t('setup.testSuccess') }}</p>
    </div>
  </div>
</template>
