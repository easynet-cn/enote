<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { AppToggle } from '../ui'

const { t } = useI18n()

const mcpEnabled = defineModel<boolean>('enabled', { required: true })
const mcpToolEnabled = defineModel<Record<string, boolean>>('toolEnabled', { required: true })

const emit = defineEmits<{
  (e: 'save'): void
}>()

const showTools = ref(false)

const noteTools = computed(() => [
  { key: 'search_notes', label: t('settings.mcpToolSearch') },
  { key: 'get_note', label: t('settings.mcpToolGetNote') },
  { key: 'create_note', label: t('settings.mcpToolCreateNote') },
  { key: 'update_note', label: t('settings.mcpToolUpdateNote') },
  { key: 'delete_note', label: t('settings.mcpToolDeleteNote') },
  { key: 'list_notebooks', label: t('settings.mcpToolListNotebooks') },
  { key: 'create_notebook', label: t('settings.mcpToolCreateNotebook') },
  { key: 'list_tags', label: t('settings.mcpToolListTags') },
  { key: 'create_tag', label: t('settings.mcpToolCreateTag') },
  { key: 'note_stats', label: t('settings.mcpToolNoteStats') },
])

const todoTools = computed(() => [
  { key: 'search_todos', label: t('settings.mcpToolSearchTodos') },
  { key: 'get_todo', label: t('settings.mcpToolGetTodo') },
  { key: 'create_todo', label: t('settings.mcpToolCreateTodo') },
  { key: 'update_todo', label: t('settings.mcpToolUpdateTodo') },
  { key: 'complete_todo', label: t('settings.mcpToolCompleteTodo') },
  { key: 'delete_todo', label: t('settings.mcpToolDeleteTodo') },
  { key: 'list_todo_lists', label: t('settings.mcpToolListTodoLists') },
  { key: 'create_todo_list', label: t('settings.mcpToolCreateTodoList') },
  { key: 'todo_stats', label: t('settings.mcpToolTodoStats') },
])

const toolCount = computed(() => noteTools.value.length + todoTools.value.length)

const handleToggleEnabled = (value: boolean) => {
  mcpEnabled.value = value
  emit('save')
}

const handleToggleTool = (key: string, value: boolean) => {
  mcpToolEnabled.value[key] = value
  emit('save')
}
</script>

<template>
  <div class="space-y-3">
    <!-- MCP 总开关 -->
    <div class="flex items-center justify-between gap-4">
      <div>
        <label class="text-sm text-content-secondary">{{ t('settings.mcpEnabled') }}</label>
        <p class="mt-0.5 text-xs text-content-tertiary">{{ t('settings.mcpEnabledDesc') }}</p>
      </div>
      <AppToggle :model-value="mcpEnabled" @update:model-value="handleToggleEnabled" />
    </div>

    <!-- 各工具开关（默认折叠） -->
    <template v-if="mcpEnabled">
      <button
        type="button"
        class="flex w-full items-center justify-between rounded-lg bg-surface-dim px-3 py-2 text-xs text-content-secondary transition-colors hover:text-content"
        :aria-expanded="showTools"
        @click="showTools = !showTools"
      >
        <span>
          {{
            showTools
              ? t('settings.mcpHideTools')
              : t('settings.mcpShowTools', { count: toolCount })
          }}
        </span>
        <svg
          class="h-4 w-4 transition-transform"
          :class="showTools ? 'rotate-180' : ''"
          fill="none"
          stroke="currentColor"
          viewBox="0 0 24 24"
          aria-hidden="true"
        >
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 9l6 6 6-6" />
        </svg>
      </button>

      <div v-if="showTools" class="space-y-3 border-l-2 border-edge pl-3">
        <div class="space-y-1">
          <div class="text-xs font-medium text-content-tertiary">
            {{ t('settings.mcpNoteTools') }}
          </div>
          <div
            v-for="tool in noteTools"
            :key="tool.key"
            class="flex items-center justify-between py-1"
          >
            <span class="text-sm text-content-secondary">{{ tool.label }}</span>
            <AppToggle
              size="sm"
              :model-value="!!mcpToolEnabled[tool.key]"
              @update:model-value="(value: boolean) => handleToggleTool(tool.key, value)"
            />
          </div>
        </div>
        <div class="space-y-1">
          <div class="text-xs font-medium text-content-tertiary">
            {{ t('settings.mcpTodoTools') }}
          </div>
          <div
            v-for="tool in todoTools"
            :key="tool.key"
            class="flex items-center justify-between py-1"
          >
            <span class="text-sm text-content-secondary">{{ tool.label }}</span>
            <AppToggle
              size="sm"
              :model-value="!!mcpToolEnabled[tool.key]"
              @update:model-value="(value: boolean) => handleToggleTool(tool.key, value)"
            />
          </div>
        </div>
      </div>
    </template>
  </div>
</template>
