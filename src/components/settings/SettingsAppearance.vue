<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { setLocale, type LocaleType } from '../../i18n'
import { useAppStore } from '../../stores/app'
import { usePlatform, type LayoutMode } from '../../composables/usePlatform'
const { t, locale } = useI18n()
const appStore = useAppStore()
const { setLayoutOverride } = usePlatform()

const currentTheme = defineModel<string>('theme', { required: true })
const currentLayoutMode = defineModel<LayoutMode | 'auto'>('layoutMode', { required: true })
const currentEditorFontSize = defineModel<string>('editorFontSize', { required: true })

const emit = defineEmits<{
  (e: 'save'): void
}>()

const currentLocale = computed(() => locale.value as LocaleType)

const themeOptions = computed(() => [
  { value: 'light', label: t('settings.themeLight') },
  { value: 'dark', label: t('settings.themeDark') },
  { value: 'system', label: t('settings.themeSystem') },
])

const EDITOR_FONT_SIZE_MIN = 12
const EDITOR_FONT_SIZE_MAX = 20

const editorFontSizeNumber = computed(() => {
  const parsed = Number(currentEditorFontSize.value)
  if (!Number.isFinite(parsed)) return 14
  return Math.min(EDITOR_FONT_SIZE_MAX, Math.max(EDITOR_FONT_SIZE_MIN, Math.round(parsed)))
})

const fontSizeScaleLabel = computed(() => {
  const size = editorFontSizeNumber.value
  if (size <= 13) return t('settings.editorFontSizeCompact')
  if (size <= 17) return t('settings.editorFontSizeStandard')
  return t('settings.editorFontSizeComfortable')
})

const applyEditorFontSize = (size: string) => {
  document.documentElement.style.setProperty('--editor-font-size', `${size}px`)
}

const onEditorFontSizeInput = (event: Event) => {
  const size = (event.target as HTMLInputElement).value
  currentEditorFontSize.value = size
  applyEditorFontSize(size)
}

const layoutModeOptions = computed(() => [
  { value: 'auto' as const, label: t('settings.layoutAuto') },
  { value: 'desktop' as LayoutMode | 'auto', label: t('settings.layoutDesktop') },
  { value: 'tablet' as LayoutMode | 'auto', label: t('settings.layoutTablet') },
  { value: 'mobile' as LayoutMode | 'auto', label: t('settings.layoutMobile') },
])

const applyTheme = (theme: string) => {
  const root = document.documentElement
  if (theme === 'system') {
    const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches
    root.setAttribute('data-theme', prefersDark ? 'dark' : 'light')
  } else {
    root.setAttribute('data-theme', theme)
  }
}

const setTheme = (theme: string) => {
  currentTheme.value = theme
  applyTheme(theme)
  emit('save')
}

const switchLocale = (newLocale: LocaleType) => {
  setLocale(newLocale)
  appStore.updateDefaultItems()
  emit('save')
}

const setLayoutMode = (mode: LayoutMode | 'auto') => {
  currentLayoutMode.value = mode
  setLayoutOverride(mode)
  emit('save')
}

// 监听系统主题变化
const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)')
mediaQuery.addEventListener('change', () => {
  if (currentTheme.value === 'system') {
    applyTheme('system')
  }
})

defineExpose({ applyTheme, applyEditorFontSize })
</script>

<template>
  <div class="space-y-3">
    <!-- 主题 -->
    <div class="flex items-center justify-between">
      <label class="text-sm text-content-secondary">{{ t('settings.theme') }}</label>
      <div class="flex gap-1 bg-surface-dim rounded-lg p-1">
        <button
          v-for="option in themeOptions"
          :key="option.value"
          @click="setTheme(option.value)"
          class="px-3 py-1.5 text-sm rounded-md transition-colors"
          :class="
            currentTheme === option.value
              ? 'bg-surface text-indigo-600 shadow-sm'
              : 'text-content-secondary hover:text-content'
          "
        >
          {{ option.label }}
        </button>
      </div>
    </div>

    <!-- 语言 -->
    <div class="flex items-center justify-between">
      <label class="text-sm text-content-secondary">{{ t('settings.language') }}</label>
      <div class="flex gap-1 bg-surface-dim rounded-lg p-1">
        <button
          @click="switchLocale('zh-CN')"
          class="px-3 py-1.5 text-sm rounded-md transition-colors"
          :class="
            currentLocale === 'zh-CN'
              ? 'bg-surface text-indigo-600 shadow-sm'
              : 'text-content-secondary hover:text-content'
          "
        >
          {{ t('settings.languageZh') }}
        </button>
        <button
          @click="switchLocale('en-US')"
          class="px-3 py-1.5 text-sm rounded-md transition-colors"
          :class="
            currentLocale === 'en-US'
              ? 'bg-surface text-indigo-600 shadow-sm'
              : 'text-content-secondary hover:text-content'
          "
        >
          {{ t('settings.languageEn') }}
        </button>
      </div>
    </div>

    <!-- 布局模式 -->
    <div class="flex items-center justify-between">
      <label class="text-sm text-content-secondary">{{ t('settings.layoutMode') }}</label>
      <div class="flex gap-1 bg-surface-dim rounded-lg p-1">
        <button
          v-for="option in layoutModeOptions"
          :key="option.value"
          @click="setLayoutMode(option.value)"
          class="px-3 py-1.5 text-sm rounded-md transition-colors"
          :class="
            currentLayoutMode === option.value
              ? 'bg-surface text-indigo-600 shadow-sm'
              : 'text-content-secondary hover:text-content'
          "
        >
          {{ option.label }}
        </button>
      </div>
    </div>

    <!-- 编辑器字体大小 -->
    <div class="space-y-2">
      <div class="flex items-start justify-between gap-3">
        <div>
          <label for="editor-font-size-slider" class="text-sm text-content-secondary">{{
            t('settings.editorFontSize')
          }}</label>
          <p class="mt-0.5 text-xs text-content-tertiary">
            {{ t('settings.editorFontSizeDesc') }}
          </p>
        </div>
        <span class="shrink-0 text-xs font-medium tabular-nums text-content-secondary">
          {{ editorFontSizeNumber }}px
        </span>
      </div>
      <div class="flex items-center gap-2">
        <span class="text-[11px] text-content-tertiary">{{ EDITOR_FONT_SIZE_MIN }}</span>
        <input
          id="editor-font-size-slider"
          type="range"
          :min="EDITOR_FONT_SIZE_MIN"
          :max="EDITOR_FONT_SIZE_MAX"
          step="1"
          :value="editorFontSizeNumber"
          class="h-1.5 flex-1 cursor-pointer accent-indigo-600"
          :aria-label="t('settings.editorFontSize')"
          @input="onEditorFontSizeInput"
          @change="emit('save')"
        />
        <span class="text-[11px] text-content-tertiary">{{ EDITOR_FONT_SIZE_MAX }}</span>
      </div>
      <div class="flex items-center justify-between gap-3 rounded-lg bg-surface-dim px-3 py-2">
        <span class="truncate text-content" :style="{ fontSize: `${editorFontSizeNumber}px` }">
          {{ t('settings.editorFontSizePreview') }}
        </span>
        <span class="shrink-0 text-[11px] text-content-tertiary">
          {{ fontSizeScaleLabel }}
        </span>
      </div>
    </div>
  </div>
</template>
