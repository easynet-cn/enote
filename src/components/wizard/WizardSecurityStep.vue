<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Shield, AlertTriangle, Check, Globe } from '@lucide/vue'
import { useSetupWizardState } from './wizardContext'

const wizard = useSetupWizardState()

const { t } = useI18n()
</script>

<template>
  <div class="space-y-6">
    <!-- Server 后端提示 -->
    <div v-if="wizard.isServerBackend" class="p-4 bg-blue-50 border border-blue-200 rounded-xl">
      <p class="text-sm text-blue-700">
        <Globe class="w-4 h-4 inline mr-1" />
        {{ t('setup.serverEncryptionNote') }}
      </p>
    </div>
    <div
      v-if="!wizard.isServerBackend"
      class="p-5 rounded-xl border-2 transition-all"
      :class="
        wizard.form.security.contentEncryption ? 'border-indigo-600 bg-indigo-50/50' : 'border-edge'
      "
    >
      <div class="flex items-center justify-between mb-2">
        <div class="flex items-center gap-2">
          <Shield class="w-5 h-5 text-indigo-600" />
          <span class="font-medium text-content">{{ t('setup.contentEncryption') }}</span>
        </div>
        <button
          @click="wizard.toggleEncryption"
          class="relative w-11 h-6 rounded-full transition-colors"
          :class="wizard.form.security.contentEncryption ? 'bg-indigo-600' : 'bg-slate-300'"
        >
          <div
            class="absolute top-0.5 w-5 h-5 bg-white rounded-full shadow-sm transition-transform"
            :class="wizard.form.security.contentEncryption ? 'translate-x-5.5' : 'translate-x-0.5'"
          />
        </button>
      </div>
      <p class="text-sm text-content-secondary">{{ t('setup.contentEncryptionDesc') }}</p>

      <div v-if="wizard.form.security.contentEncryption" class="mt-4 space-y-3">
        <div class="flex items-center gap-2 p-3 bg-amber-50 text-amber-700 rounded-lg text-sm">
          <AlertTriangle class="w-4 h-4 flex-shrink-0" />
          <span>{{ t('setup.contentEncryptionWarning') }}</span>
        </div>

        <div
          v-if="wizard.encryptionKeyGenerated"
          class="flex items-center gap-2 p-3 bg-green-50 text-green-700 rounded-lg text-sm"
        >
          <Check class="w-4 h-4 flex-shrink-0" />
          <span>{{ t('setup.keyGenerated') }}</span>
        </div>
      </div>
    </div>
  </div>
</template>
