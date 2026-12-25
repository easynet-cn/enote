<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useSetupWizardState } from './wizardContext'

const wizard = useSetupWizardState()

const { t } = useI18n()
</script>

<template>
  <div>
    <label class="block text-sm font-medium text-content-secondary mb-1">
      {{ t('setup.dbPath') }}
    </label>
    <div class="flex gap-2">
      <input
        v-model="wizard.form.datasource.path"
        type="text"
        :placeholder="t('setup.dbPathPlaceholder')"
        class="flex-1 px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
        @input="wizard.userEdited.path = true"
      />
      <button
        @click="wizard.selectDbPathNew"
        class="px-3 py-2 bg-indigo-600 text-white rounded-lg hover:bg-indigo-700 transition-colors text-sm"
        :title="t('setup.createNewDb')"
      >
        {{ t('setup.createNewDb') }}
      </button>
      <button
        @click="wizard.selectDbPathExisting"
        class="px-3 py-2 bg-surface-dim text-content-secondary rounded-lg hover:bg-slate-200 transition-colors text-sm"
        :title="t('setup.openExistingDb')"
      >
        {{ t('setup.openExistingDb') }}
      </button>
    </div>
    <p class="text-xs text-content-tertiary mt-1">{{ t('setup.defaultPath') }}</p>
  </div>
</template>
