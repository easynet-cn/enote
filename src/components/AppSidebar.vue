<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import {
  Plus,
  Trash2,
  ChevronLeft,
  ChevronRight,
  Import,
  Database,
  Settings,
  LayoutTemplate,
  X,
  ListTodo,
} from '@lucide/vue'
import { Button, Tooltip } from './ui'
import SidebarNotebookSection from './sidebar/SidebarNotebookSection.vue'
import SidebarTagSection from './sidebar/SidebarTagSection.vue'
import SidebarTodoSection from './sidebar/SidebarTodoSection.vue'
import type { ShowNotebook, ShowTag, TodoView } from '../types'

const { t } = useI18n()

defineProps<{
  notebooks: ShowNotebook[]
  tags: ShowTag[]
  activeNotebook: string
  activeTag: string
  activeNote: string | null
  collapsed: boolean
  mobile?: boolean
  overlay?: boolean
}>()

const emit = defineEmits<{
  setActiveNotebook: [id: string]
  createNewNote: []
  saveNotebook: [notebook: ShowNotebook]
  deleteNotebook: [id: string]
  setActiveTag: [id: string]
  saveTag: [tag: ShowTag]
  deleteTag: [id: string]
  'toggle-collapse': []
  openImport: []
  openBackup: []
  openSettings: []
  openTrash: []
  openTodos: []
  todoView: [view: TodoView]
  todoTrash: []
  todoList: [listId: number | null]
  todoTag: [tagId: number | null]
  reorderNotebooks: [orders: [string, number][]]
  reorderTags: [orders: [string, number][]]
  openTemplates: []
  'close-overlay': []
}>()
</script>

<template>
  <aside
    :class="[
      'flex flex-col bg-surface-alt transition-all duration-300 relative h-full',
      overlay ? 'w-72 shadow-2xl' : collapsed ? 'w-12' : 'w-64',
    ]"
    role="navigation"
    :aria-label="t('aria.sidebar')"
  >
    <!-- 覆盖层模式关闭按钮 -->
    <button
      v-if="overlay"
      @click="emit('close-overlay')"
      class="absolute top-3 right-3 z-10 w-7 h-7 bg-surface border border-edge rounded-full shadow-sm flex items-center justify-center text-content-tertiary hover:text-indigo-600 transition-all hover:scale-110 active:scale-95"
      :aria-label="t('common.close')"
    >
      <X class="w-4 h-4" aria-hidden="true" />
    </button>

    <!-- 折叠/展开按钮（仅桌面模式） -->
    <button
      v-if="!overlay"
      @click="emit('toggle-collapse')"
      class="absolute -right-3.5 top-1/2 -translate-y-1/2 z-10 w-7 h-7 bg-surface border border-edge rounded-full shadow-sm flex items-center justify-center text-content-tertiary hover:text-indigo-600 transition-all hover:scale-110 active:scale-95"
      :aria-label="collapsed ? t('sidebar.expand') : t('sidebar.collapse')"
      :title="collapsed ? t('sidebar.expand') : t('sidebar.collapse')"
    >
      <ChevronRight v-if="collapsed" class="w-4 h-4" aria-hidden="true" />
      <ChevronLeft v-else class="w-4 h-4" aria-hidden="true" />
    </button>

    <!-- 新建笔记按钮 -->
    <div :class="collapsed ? 'py-3 flex justify-center' : 'p-4 flex justify-center'">
      <button
        v-if="collapsed"
        @click="emit('createNewNote')"
        :aria-label="t('editor.newNote')"
        :title="t('editor.newNote')"
        class="w-8 h-8 flex items-center justify-center rounded-lg bg-indigo-600 text-white hover:bg-indigo-700 transition-colors shadow-sm"
      >
        <Plus class="w-4 h-4" aria-hidden="true" />
      </button>
      <Button
        v-else
        type="primary"
        block
        @click="emit('createNewNote')"
        :aria-label="t('editor.newNote')"
      >
        <template #icon>
          <Plus class="w-4 h-4" aria-hidden="true" />
        </template>
        {{ t('sidebar.createNotebook') }}
      </Button>
    </div>

    <template v-if="!collapsed">
      <SidebarNotebookSection
        :notebooks="notebooks"
        :active-notebook="activeNotebook"
        :enabled="!collapsed"
        @set-active-notebook="emit('setActiveNotebook', $event)"
        @save-notebook="emit('saveNotebook', $event)"
        @delete-notebook="emit('deleteNotebook', $event)"
        @reorder-notebooks="emit('reorderNotebooks', $event)"
      />
      <SidebarTagSection
        :tags="tags"
        :active-tag="activeTag"
        :enabled="!collapsed"
        @set-active-tag="emit('setActiveTag', $event)"
        @save-tag="emit('saveTag', $event)"
        @delete-tag="emit('deleteTag', $event)"
        @reorder-tags="emit('reorderTags', $event)"
      />
      <SidebarTodoSection
        :tags="tags"
        @todo-view="emit('todoView', $event)"
        @todo-trash="emit('todoTrash')"
        @todo-list="emit('todoList', $event)"
        @todo-tag="emit('todoTag', $event)"
      />

      <!-- 底部工具区域 -->
      <div class="h-12 px-4 border-t border-edge flex items-center gap-2">
        <Tooltip :content="t('sidebar.importNotes')" placement="top">
          <button
            class="flex items-center justify-center p-1.5 text-content-secondary hover:bg-surface-dim rounded-lg transition-colors cursor-pointer"
            @click="emit('openImport')"
          >
            <Import class="w-4 h-4" />
          </button>
        </Tooltip>
        <Tooltip :content="t('sidebar.dataBackup')" placement="top">
          <button
            class="flex items-center justify-center p-1.5 text-content-secondary hover:bg-surface-dim rounded-lg transition-colors cursor-pointer"
            @click="emit('openBackup')"
          >
            <Database class="w-4 h-4" />
          </button>
        </Tooltip>
        <Tooltip :content="t('template.title')" placement="top">
          <button
            class="flex items-center justify-center p-1.5 text-content-secondary hover:bg-surface-dim rounded-lg transition-colors cursor-pointer"
            @click="emit('openTemplates')"
          >
            <LayoutTemplate class="w-4 h-4" />
          </button>
        </Tooltip>
        <Tooltip :content="t('trash.title')" placement="top">
          <button
            class="flex items-center justify-center p-1.5 text-content-secondary hover:bg-surface-dim rounded-lg transition-colors cursor-pointer"
            @click="emit('openTrash')"
          >
            <Trash2 class="w-4 h-4" />
          </button>
        </Tooltip>
        <Tooltip :content="t('todo.title')" placement="top">
          <button
            class="flex items-center justify-center p-1.5 text-content-secondary hover:bg-surface-dim rounded-lg transition-colors cursor-pointer"
            @click="emit('openTodos')"
          >
            <ListTodo class="w-4 h-4" />
          </button>
        </Tooltip>
        <Tooltip :content="t('common.settings')" placement="top">
          <button
            class="flex items-center justify-center p-1.5 text-content-secondary hover:bg-surface-dim rounded-lg transition-colors cursor-pointer"
            @click="emit('openSettings')"
          >
            <Settings class="w-4 h-4" />
          </button>
        </Tooltip>
      </div>
    </template>
  </aside>
</template>

<style scoped>
/* 折叠/展开过渡 */
.collapse-enter-active,
.collapse-leave-active {
  transition:
    max-height 0.2s ease,
    opacity 0.2s ease;
  overflow: hidden;
  max-height: 500px;
}

.collapse-enter-from,
.collapse-leave-to {
  max-height: 0;
  opacity: 0;
}
</style>
