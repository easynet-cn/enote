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
        {{ t('setup.repoPath') }}
      </label>
      <div class="flex gap-2">
        <input
          v-model="wizard.form.git!.repoPath"
          type="text"
          :placeholder="t('setup.repoPathPlaceholder')"
          class="flex-1 px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          @input="wizard.userEdited.repoPath = true"
        />
        <button
          @click="wizard.selectRepoDir"
          class="px-3 py-2 bg-indigo-600 text-white rounded-lg hover:bg-indigo-700 transition-colors text-sm"
          :title="t('setup.selectRepoDir')"
        >
          {{ t('setup.selectRepoDir') }}
        </button>
      </div>
      <p class="text-xs text-content-tertiary mt-1">{{ t('setup.repoPathHint') }}</p>
    </div>

    <!-- 远程仓库（可选） -->
    <div>
      <label class="block text-sm font-medium text-content-secondary mb-1">
        {{ t('setup.gitRemoteUrl') }}
      </label>
      <input
        v-model="wizard.form.git!.remoteUrl"
        type="text"
        :placeholder="
          t('setup.gitRemoteUrlPlaceholder', {
            httpsExample: wizard.GIT_REMOTE_HTTPS_EXAMPLE,
            sshExample: wizard.GIT_REMOTE_SSH_EXAMPLE,
          })
        "
        class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
        @blur="wizard.onGitRemoteUrlBlur"
      />
      <p class="text-xs text-content-tertiary mt-1">{{ t('setup.gitRemoteUrlHint') }}</p>
    </div>

    <!-- 远程认证方式（配置了远程地址时显示） -->
    <div v-if="wizard.form.git!.remoteUrl?.trim()">
      <label class="block text-sm font-medium text-content-secondary mb-1">
        {{ t('setup.gitRemoteAuth') }}
      </label>
      <div class="flex gap-1 bg-surface-dim rounded-lg p-1">
        <button
          v-for="auth in wizard.gitAuthOptions"
          :key="auth.value"
          @click="wizard.form.git!.remoteAuth = auth.value"
          class="flex-1 px-3 py-1.5 text-sm rounded-md transition-colors"
          :class="
            (wizard.form.git!.remoteAuth || 'none') === auth.value
              ? 'bg-surface text-indigo-600 shadow-sm'
              : 'text-content-secondary hover:text-content'
          "
        >
          {{ auth.label }}
        </button>
      </div>
    </div>

    <!-- HTTPS 用户名 + 密码/PAT -->
    <template v-if="wizard.form.git!.remoteUrl?.trim() && wizard.form.git!.remoteAuth === 'https'">
      <div class="grid grid-cols-2 gap-3">
        <div>
          <label class="block text-sm font-medium text-content-secondary mb-1">
            {{ t('setup.gitRemoteUsername') }}
          </label>
          <input
            v-model="wizard.form.git!.remoteUsername"
            :placeholder="t('setup.gitRemoteUsernamePlaceholder')"
            class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          />
        </div>
        <div>
          <label class="block text-sm font-medium text-content-secondary mb-1">
            {{ t('setup.gitRemotePassword') }}
          </label>
          <input
            v-model="wizard.secrets.gitPassword"
            type="password"
            :placeholder="t('setup.gitRemotePasswordPlaceholder')"
            class="w-full px-3 py-2 border border-edge rounded-lg bg-surface text-content focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          />
        </div>
      </div>
      <p class="text-xs text-content-tertiary mt-1">
        {{ t('setup.gitRemotePasswordHint') }}
      </p>
    </template>

    <!-- SSH 说明 -->
    <div
      v-if="wizard.form.git!.remoteUrl?.trim() && wizard.form.git!.remoteAuth === 'ssh'"
      class="p-3 bg-surface-dim rounded-lg text-xs text-content-secondary"
    >
      {{ t('setup.gitRemoteSshHint') }}
    </div>
  </div>
</template>
