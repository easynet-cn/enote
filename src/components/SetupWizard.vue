<script setup lang="ts">
import { ref, computed, provide } from 'vue'
import { useI18n } from 'vue-i18n'
import { availableLocales, setLocale, getCurrentLocale } from '../i18n'
import type { LocaleType } from '../i18n'
import type { ProfileConfig } from '../types'
import { ArrowLeft, Check, X, RotateCcw, Languages } from '@lucide/vue'
import { useSetupWizard } from './wizard/useSetupWizard'
import { SETUP_WIZARD_KEY } from './wizard/wizardContext'
import WizardBackendStep from './wizard/WizardBackendStep.vue'
import WizardConnectionStep from './wizard/WizardConnectionStep.vue'
import WizardSecurityStep from './wizard/WizardSecurityStep.vue'
import WizardFinishStep from './wizard/WizardFinishStep.vue'

const emit = defineEmits<{
  (e: 'complete'): void
  (e: 'back'): void
}>()

const props = defineProps<{
  editProfile?: ProfileConfig & { id?: string }
  /** 是否显示返回按钮（当已有 profile 时显示） */
  showBack?: boolean
}>()

const { t } = useI18n()

const currentLocale = ref<LocaleType>(getCurrentLocale())
const currentLocaleLabel = computed(
  () => availableLocales.find((l) => l.value === currentLocale.value)?.label ?? '',
)
const nextLocaleLabel = computed(() => {
  const next = availableLocales.find((l) => l.value !== currentLocale.value)
  return next?.label ?? ''
})
const toggleLang = () => {
  const next = currentLocale.value === 'zh-CN' ? 'en-US' : 'zh-CN'
  currentLocale.value = next as LocaleType
  setLocale(next as LocaleType)
}

const wizard = useSetupWizard(props.editProfile, () => emit('complete'))
provide(SETUP_WIZARD_KEY, wizard)

// 保留对响应式 form 的显式暴露，兼容现有向导测试
defineExpose({ form: wizard.form })
</script>

<template>
  <div class="fixed inset-0 flex items-center justify-center bg-surface-alt">
    <div class="w-[680px] bg-surface rounded-2xl shadow-2xl border border-edge overflow-hidden">
      <!-- 标题 + 操作按钮 -->
      <div class="px-8 pt-8 pb-4 flex items-start justify-between">
        <div>
          <h1 class="text-2xl font-bold text-content">
            {{ props.editProfile ? t('setup.editTitle') : t('setup.title') }}
          </h1>
          <p class="text-sm text-content-secondary mt-1">
            {{ props.editProfile ? t('setup.editSubtitle') : t('setup.subtitle') }}
          </p>
        </div>
        <div class="flex items-center gap-2 flex-shrink-0">
          <!-- 返回配置列表 -->
          <button
            v-if="props.showBack"
            @click="emit('back')"
            class="flex items-center gap-1.5 px-3 py-1.5 text-sm text-content-secondary hover:text-content bg-surface-dim rounded-lg hover:bg-slate-200 transition-colors"
          >
            <ArrowLeft class="w-4 h-4" />
            <span>{{ t('profile.selectTitle') }}</span>
          </button>
          <!-- 语言切换 -->
          <button
            @click="toggleLang"
            class="flex items-center gap-1.5 px-3 py-1.5 text-sm text-content-secondary hover:text-content bg-surface-dim rounded-lg hover:bg-slate-200 transition-colors"
            :title="nextLocaleLabel"
          >
            <Languages class="w-4 h-4" />
            <span>{{ currentLocaleLabel }}</span>
          </button>
        </div>
      </div>

      <!-- 步骤指示器 -->
      <div class="px-8 pb-4">
        <div class="flex items-center gap-2">
          <template v-for="(step, idx) in wizard.steps" :key="idx">
            <div
              class="flex items-center gap-1.5 text-sm"
              :class="
                idx <= wizard.currentStep ? 'text-indigo-600 font-medium' : 'text-content-tertiary'
              "
            >
              <div
                class="w-6 h-6 rounded-full flex items-center justify-center text-xs font-bold"
                :class="
                  idx < wizard.currentStep
                    ? 'bg-indigo-600 text-white'
                    : idx === wizard.currentStep
                      ? 'bg-indigo-100 text-indigo-600 border-2 border-indigo-600'
                      : 'bg-surface-dim text-content-tertiary'
                "
              >
                <Check v-if="idx < wizard.currentStep" class="w-3.5 h-3.5" />
                <span v-else>{{ idx + 1 }}</span>
              </div>
              <span class="hidden sm:inline">{{ step }}</span>
            </div>
            <div
              v-if="idx < wizard.steps.length - 1"
              class="flex-1 h-px"
              :class="idx < wizard.currentStep ? 'bg-indigo-600' : 'bg-edge'"
            />
          </template>
        </div>
      </div>

      <!-- 步骤内容 -->
      <div class="px-8 py-4 min-h-[340px]">
        <WizardBackendStep v-if="wizard.currentStep === 0" />
        <WizardConnectionStep v-else-if="wizard.currentStep === 1" />
        <WizardSecurityStep v-else-if="wizard.currentStep === 2" />
        <WizardFinishStep v-else />
      </div>

      <!-- 底部按钮 -->
      <div class="px-8 py-4 border-t border-edge flex justify-between">
        <div class="flex items-center gap-2">
          <button
            v-if="wizard.currentStep > 0 && wizard.currentStep < 3"
            @click="wizard.currentStep--"
            class="px-4 py-2 text-content-secondary hover:text-content transition-colors"
          >
            {{ t('setup.prev') }}
          </button>
          <button
            v-if="wizard.currentStep === 1 && !props.editProfile"
            @click="wizard.resetToDefaults"
            class="flex items-center gap-1.5 px-3 py-2 text-xs text-content-tertiary hover:text-indigo-600 hover:bg-indigo-50 rounded-lg transition-colors"
            :title="t('setup.resetDefaults')"
          >
            <RotateCcw class="w-3.5 h-3.5" />
            {{ t('setup.resetDefaults') }}
          </button>
        </div>

        <div class="flex gap-2">
          <button
            v-if="
              wizard.currentStep === 1 &&
              ((wizard.form.datasource.type !== 'sqlite' && !wizard.isGitBackend) ||
                (wizard.isGitBackend && !!wizard.form.git?.remoteUrl?.trim()))
            "
            @click="wizard.testConn"
            :disabled="wizard.testing"
            class="px-4 py-2 border border-edge text-content-secondary rounded-lg hover:bg-surface-dim transition-colors disabled:opacity-50"
          >
            {{ wizard.testing ? t('profile.connecting') : t('setup.testConnection') }}
          </button>
          <button
            v-if="wizard.currentStep < 2"
            @click="wizard.nextStep"
            :disabled="!wizard.canNext"
            class="px-4 py-2 bg-indigo-600 text-white rounded-lg hover:bg-indigo-700 transition-colors disabled:opacity-50"
          >
            {{ t('setup.next') }}
          </button>
          <button
            v-if="wizard.currentStep === 2"
            @click="wizard.saveAndConnect"
            :disabled="wizard.saving"
            class="px-4 py-2 bg-indigo-600 text-white rounded-lg hover:bg-indigo-700 transition-colors disabled:opacity-50"
          >
            {{ t('setup.saveAndConnect') }}
          </button>
        </div>
      </div>

      <!-- 连接测试结果（常驻内联，避免被右上角 toast 忽略） -->
      <div v-if="wizard.currentStep === 1 && wizard.testResult" class="px-8 pb-3 -mt-2">
        <div
          class="flex items-center gap-2 text-sm font-medium"
          :class="wizard.testResult.ok ? 'text-green-600' : 'text-red-600'"
        >
          <Check v-if="wizard.testResult.ok" class="w-4 h-4 flex-shrink-0" />
          <X v-else class="w-4 h-4 flex-shrink-0" />
          <span>{{ wizard.testResult.message }}</span>
        </div>
      </div>
    </div>
  </div>
</template>
