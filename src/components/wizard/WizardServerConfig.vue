<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useSetupWizardState } from './wizardContext'

const wizard = useSetupWizardState()

const { t } = useI18n()
</script>

<template>
  <div class="space-y-4">
    <div>
      <label class="block text-sm font-medium text-content-secondary mb-1">
        {{ t('setup.serverUrl') }}
      </label>
      <input
        v-model="wizard.form.server!.url"
        type="url"
        :placeholder="t('setup.serverUrlPlaceholder')"
        class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
      />
    </div>

    <div>
      <label class="block text-sm font-medium text-content-secondary mb-1">
        {{ t('setup.serverAuthMethod') }}
      </label>
      <select
        v-model="wizard.form.server!.authMethod.type"
        class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
      >
        <option value="none">{{ t('setup.serverAuthNone') }}</option>
        <option value="bearer">{{ t('setup.serverAuthBearer') }}</option>
        <option value="basic">{{ t('setup.serverAuthBasic') }}</option>
        <option value="jwt">{{ t('setup.serverAuthJwt') }}</option>
        <option value="custom-header">{{ t('setup.serverAuthCustomHeader') }}</option>
        <option value="oauth2">{{ t('setup.serverAuthOAuth2') }}</option>
      </select>
    </div>

    <!-- Bearer Token -->
    <div v-if="wizard.form.server!.authMethod.type === 'bearer'">
      <label class="block text-sm font-medium text-content-secondary mb-1">
        {{ t('setup.serverToken') }}
      </label>
      <input
        v-model="wizard.secrets.serverToken"
        type="password"
        :placeholder="t('setup.serverTokenPlaceholder')"
        class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
      />
    </div>

    <!-- Basic Auth -->
    <template v-if="wizard.form.server!.authMethod.type === 'basic'">
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.username') }}
        </label>
        <input
          v-model="(wizard.form.server!.authMethod as any).username"
          type="text"
          :placeholder="t('setup.usernamePlaceholder')"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
      </div>
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.password') }}
        </label>
        <input
          v-model="wizard.secrets.serverPassword"
          type="password"
          :placeholder="t('setup.passwordPlaceholder')"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
      </div>
    </template>

    <!-- JWT -->
    <template v-if="wizard.form.server!.authMethod.type === 'jwt'">
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.username') }}
        </label>
        <input
          v-model="(wizard.form.server!.authMethod as any).username"
          type="text"
          :placeholder="t('setup.usernamePlaceholder')"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
      </div>
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.password') }}
        </label>
        <input
          v-model="wizard.secrets.serverPassword"
          type="password"
          :placeholder="t('setup.passwordPlaceholder')"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
      </div>
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.serverRefreshUrl') }}
        </label>
        <input
          v-model="(wizard.form.server!.authMethod as any).refreshUrl"
          type="text"
          :placeholder="t('setup.serverRefreshUrlPlaceholder')"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
      </div>
    </template>

    <!-- Custom Header -->
    <template v-if="wizard.form.server!.authMethod.type === 'custom-header'">
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.serverHeaderName') }}
        </label>
        <input
          v-model="(wizard.form.server!.authMethod as any).headerName"
          type="text"
          :placeholder="t('setup.serverHeaderNamePlaceholder')"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
      </div>
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.serverHeaderValue') }}
        </label>
        <input
          v-model="wizard.secrets.serverHeaderValue"
          type="password"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
      </div>
    </template>

    <!-- OAuth 2.0 -->
    <template v-if="wizard.form.server!.authMethod.type === 'oauth2'">
      <div class="grid grid-cols-2 gap-3">
        <div>
          <label class="block text-sm font-medium text-content-secondary mb-1">
            {{ t('setup.serverOAuthTokenUrl') }}
          </label>
          <input
            v-model="(wizard.form.server!.authMethod as any).tokenUrl"
            type="text"
            class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
          />
        </div>
        <div>
          <label class="block text-sm font-medium text-content-secondary mb-1">
            {{ t('setup.serverOAuthClientId') }}
          </label>
          <input
            v-model="(wizard.form.server!.authMethod as any).clientId"
            type="text"
            class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
          />
        </div>
      </div>
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.serverOAuthClientSecret') }}
        </label>
        <input
          v-model="wizard.secrets.serverClientSecret"
          type="password"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
      </div>
      <div>
        <label class="block text-sm font-medium text-content-secondary mb-1">
          {{ t('setup.serverOAuthScopes') }}
        </label>
        <input
          v-model="(wizard.form.server!.authMethod as any).scopes"
          type="text"
          placeholder="notes.read notes.write"
          class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
        />
      </div>
    </template>

    <div>
      <label class="block text-sm font-medium text-content-secondary mb-1">
        {{ t('setup.serverTimeout') }}
      </label>
      <input
        v-model.number="wizard.form.server!.timeout"
        type="number"
        min="5"
        max="300"
        class="w-24 px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500"
      />
    </div>
  </div>
</template>
