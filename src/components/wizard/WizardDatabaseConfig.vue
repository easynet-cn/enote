<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { AppSelect } from '../ui'
import FileInput from './FileInput.vue'
import { useSetupWizardState } from './wizardContext'

const wizard = useSetupWizardState()

const { t } = useI18n()
</script>

<template>
  <div class="space-y-4">
    <div class="grid grid-cols-3 gap-3">
      <div class="col-span-2">
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.host') }}
        </label>
        <input
          v-model="wizard.form.datasource.host"
          :placeholder="t('setup.hostPlaceholder')"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          @input="wizard.userEdited.host = true"
        />
      </div>
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.port') }}
        </label>
        <input
          v-model.number="wizard.form.datasource.port"
          type="number"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
        />
      </div>
    </div>

    <div>
      <label class="block text-sm font-medium text-content-secondary mb-1">
        {{ t('setup.database') }}
      </label>
      <input
        v-model="wizard.form.datasource.database"
        :placeholder="t('setup.databasePlaceholder')"
        class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
        @input="wizard.userEdited.database = true"
      />
    </div>

    <!-- 认证方式 -->
    <div>
      <label class="block text-sm font-medium text-content-secondary mb-1">
        {{ t('setup.authMethod') }}
      </label>
      <div class="flex gap-1 bg-surface-dim rounded-lg p-1">
        <button
          @click="wizard.form.datasource.authMethod = 'password'"
          class="flex-1 px-3 py-1.5 text-sm rounded-md transition-colors"
          :class="
            wizard.form.datasource.authMethod === 'password'
              ? 'bg-surface text-indigo-600 shadow-sm'
              : 'text-content-secondary hover:text-content'
          "
        >
          {{ t('setup.authPassword') }}
        </button>
        <button
          @click="wizard.form.datasource.authMethod = 'certificate'"
          class="flex-1 px-3 py-1.5 text-sm rounded-md transition-colors"
          :class="
            wizard.form.datasource.authMethod === 'certificate'
              ? 'bg-surface text-indigo-600 shadow-sm'
              : 'text-content-secondary hover:text-content'
          "
        >
          {{ t('setup.authCertificate') }}
        </button>
      </div>
    </div>

    <!-- 密码认证 -->
    <template v-if="wizard.form.datasource.authMethod === 'password'">
      <div class="grid grid-cols-2 gap-3">
        <div>
          <label class="block text-sm font-medium text-content-secondary mb-1">
            {{ t('setup.username') }}
          </label>
          <input
            v-model="wizard.form.datasource.username"
            :placeholder="t('setup.usernamePlaceholder')"
            class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
            @input="wizard.userEdited.username = true"
          />
        </div>
        <div>
          <label class="block text-sm font-medium text-content-secondary mb-1">
            {{ t('setup.password') }}
          </label>
          <input
            v-model="wizard.secrets.dbPassword"
            type="password"
            :placeholder="t('setup.passwordPlaceholder')"
            class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          />
        </div>
      </div>
    </template>

    <!-- 证书认证 -->
    <template v-if="wizard.form.datasource.authMethod === 'certificate'">
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.username') }}
        </label>
        <input
          v-model="wizard.form.datasource.username"
          :placeholder="t('setup.usernamePlaceholder')"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          @input="wizard.userEdited.username = true"
        />
      </div>

      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.sslMode') }}
        </label>
        <AppSelect
          v-model="wizard.form.datasource.ssl.mode"
          :options="wizard.sslModeSelectOptions"
          size="md"
          class="w-full"
        />
      </div>

      <div class="space-y-2">
        <FileInput :label="t('setup.caCert')" v-model="wizard.form.datasource.ssl.caCert" />
        <FileInput :label="t('setup.clientCert')" v-model="wizard.form.datasource.ssl.clientCert" />
        <FileInput :label="t('setup.clientKey')" v-model="wizard.form.datasource.ssl.clientKey" />
      </div>
    </template>
  </div>
</template>
