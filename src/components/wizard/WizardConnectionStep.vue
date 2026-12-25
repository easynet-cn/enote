<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import WizardSqliteConfig from './WizardSqliteConfig.vue'
import WizardGitConfig from './WizardGitConfig.vue'
import WizardDatabaseConfig from './WizardDatabaseConfig.vue'
import WizardServerConfig from './WizardServerConfig.vue'
import { useSetupWizardState } from './wizardContext'

const wizard = useSetupWizardState()

const { t } = useI18n()
</script>

<template>
  <div class="space-y-4">
    <!-- Profile 名称 -->
    <div>
      <label class="block text-sm font-medium text-content-secondary mb-1">
        {{ t('setup.profileName') }}
      </label>
      <input
        v-model="wizard.form.name"
        type="text"
        :placeholder="t('setup.profileNamePlaceholder')"
        class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
        @input="wizard.userEdited.name = true"
      />
    </div>

    <!-- 数据库引擎切换（仅数据库后端） -->
    <div v-if="!wizard.isServerBackend && !wizard.isGitBackend">
      <label class="block text-sm font-medium text-content-secondary mb-1">
        {{ t('setup.dbEngine') }}
      </label>
      <div class="flex gap-1 bg-surface-dim rounded-lg p-1">
        <button
          v-for="db in wizard.databaseTypeOptions"
          :key="db.value"
          @click="wizard.selectDatabaseType(db.value)"
          class="flex-1 px-3 py-1.5 text-sm rounded-md transition-colors"
          :class="
            wizard.form.datasource.type === db.value
              ? 'bg-surface text-indigo-600 shadow-sm'
              : 'text-content-secondary hover:text-content'
          "
        >
          {{ db.label }}
        </button>
      </div>
    </div>

    <WizardSqliteConfig v-if="wizard.form.datasource.type === 'sqlite'" />
    <WizardGitConfig v-else-if="wizard.isGitBackend" />
    <WizardDatabaseConfig
      v-else-if="
        wizard.form.datasource.type === 'mysql' || wizard.form.datasource.type === 'postgres'
      "
    />
    <WizardServerConfig v-else-if="wizard.isServerBackend" />
  </div>
</template>
