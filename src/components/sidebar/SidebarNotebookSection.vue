<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Plus, Pencil, Trash2, Menu } from '@lucide/vue'
import { Button, IconPicker, Dialog, Dropdown, DropdownItem, ConfirmDialog, AppSelect } from '../ui'
import type { AppSelectOption } from '../ui'
import NotebookTreeItem from '../NotebookTreeItem.vue'
import { iconComponents } from '../ui/icons'
import { McpAccess } from '../../types'
import type { ShowNotebook } from '../../types'
import { useAppStore } from '../../stores/app'
import { useSortableTree } from './useSortableTree'
import { useMcpAccessOptions } from './useMcpAccessOptions'

const props = defineProps<{
  notebooks: ShowNotebook[]
  activeNotebook: string
  enabled: boolean
}>()

const emit = defineEmits<{
  setActiveNotebook: [id: string]
  saveNotebook: [notebook: ShowNotebook]
  deleteNotebook: [id: string]
  reorderNotebooks: [orders: [string, number][]]
}>()

const { t } = useI18n()
const store = useAppStore()
const notebookListRef = ref<HTMLElement>()
const notebookDropdownRef = ref()

interface NotebookForm {
  id: string
  parentId: number
  name: string
  description: string
  icon: string
  cls: string
  sortOrder: number
  mcpAccess: McpAccess
}

const notebookForm = reactive<NotebookForm>({
  id: '',
  parentId: 0,
  name: '',
  description: '',
  icon: '',
  cls: '',
  sortOrder: 0,
  mcpAccess: McpAccess.Inherit,
})

const notebookDialog = ref(false)
const notebookDialogTitle = ref(t('sidebar.notebookForm.createTitle'))
const deleteNotebookConfirm = ref(false)
const mcpAccessOptions = useMcpAccessOptions()

const handleNotebookToggle = (id: string) => {
  store.toggleNotebookExpand(id)
}

const showNotebookEditAndDelete = computed(() => {
  return props.notebooks.length > 0 && props.activeNotebook !== '' && props.activeNotebook !== '0'
})

// 父笔记本选项（排除自身和自身的子孙，避免循环）
const parentNotebookOptions = computed(() => {
  const editingId = notebookForm.id
  const allNotebooks = props.notebooks.filter((n) => n.id !== '0')

  // 收集当前笔记本的所有后代 ID
  const descendantIds = new Set<string>()
  if (editingId) {
    const collectDescendants = (parentId: string) => {
      for (const n of allNotebooks) {
        if (String(n.parentId ?? 0) === parentId) {
          descendantIds.add(n.id)
          collectDescendants(n.id)
        }
      }
    }
    collectDescendants(editingId)
  }

  return allNotebooks.filter((n) => n.id !== editingId && !descendantIds.has(n.id))
})

const parentNotebookSelectOptions = computed<AppSelectOption[]>(() => [
  { label: t('sidebar.notebookForm.noParent'), value: 0 },
  ...parentNotebookOptions.value.map((nb) => ({
    label: nb.name || '',
    value: Number(nb.id),
  })),
])

const submitNotebookForm = () => {
  if (!notebookForm.name.trim()) {
    return
  }

  emit('saveNotebook', {
    id: notebookForm.id,
    parentId: notebookForm.parentId,
    name: notebookForm.name,
    description: notebookForm.description,
    icon: notebookForm.icon,
    cls: notebookForm.cls,
    sortOrder: notebookForm.sortOrder,
    mcpAccess: notebookForm.mcpAccess,
  })

  notebookDialog.value = false
}

const resetNotebookForm = () => {
  notebookForm.id = ''
  notebookForm.parentId = 0
  notebookForm.name = ''
  notebookForm.description = ''
  notebookForm.icon = ''
  notebookForm.cls = ''
  notebookForm.sortOrder = 0
  notebookForm.mcpAccess = McpAccess.Inherit
}

const closeNotebookDialog = () => {
  resetNotebookForm()
  notebookDialog.value = false
}

const handleNotebookCommand = (command: string) => {
  notebookDropdownRef.value?.close()

  if (command === 'create') {
    resetNotebookForm()
    notebookDialogTitle.value = t('sidebar.notebookForm.createTitle')
    notebookDialog.value = true
  } else if (command === 'edit') {
    const notebook = props.notebooks.find((n) => n.id === props.activeNotebook)

    if (notebook) {
      notebookForm.id = notebook.id ?? ''
      notebookForm.parentId = notebook.parentId ?? 0
      notebookForm.name = notebook.name ?? ''
      notebookForm.description = notebook.description ?? ''
      notebookForm.icon = notebook.icon ?? ''
      notebookForm.cls = notebook.cls ?? ''
      notebookForm.sortOrder = notebook.sortOrder ?? 0
      notebookForm.mcpAccess = notebook.mcpAccess ?? McpAccess.Inherit
    }

    notebookDialogTitle.value = t('sidebar.notebookForm.editTitle')
    notebookDialog.value = true
  } else if (command === 'delete') {
    deleteNotebookConfirm.value = true
  }
}

const confirmDeleteNotebook = () => {
  emit('deleteNotebook', props.activeNotebook)
}

useSortableTree(
  notebookListRef,
  computed(() => props.enabled),
  (orders) => emit('reorderNotebooks', orders),
)
</script>

<template>
  <!-- 笔记本区块：flex-1 独立滚动 -->
  <div class="flex-1 min-h-0 flex flex-col border-b border-edge">
    <div class="flex justify-between items-center px-4 pt-4 pb-2 shrink-0">
      <h2 class="text-sm font-semibold text-content-secondary uppercase tracking-wider">
        {{ t('sidebar.notebooks') }}
      </h2>
      <Dropdown ref="notebookDropdownRef" @command="handleNotebookCommand">
        <template #trigger>
          <Menu class="w-4 h-4 text-content-secondary hover:text-content cursor-pointer" />
        </template>
        <DropdownItem command="create" @command="handleNotebookCommand">
          <Plus class="w-4 h-4" />
          <span>{{ t('common.add') }}</span>
        </DropdownItem>
        <DropdownItem
          v-if="showNotebookEditAndDelete"
          command="edit"
          @command="handleNotebookCommand"
        >
          <Pencil class="w-4 h-4" />
          <span>{{ t('common.edit') }}</span>
        </DropdownItem>
        <DropdownItem
          v-if="showNotebookEditAndDelete"
          command="delete"
          @command="handleNotebookCommand"
        >
          <Trash2 class="w-4 h-4" />
          <span>{{ t('common.delete') }}</span>
        </DropdownItem>
      </Dropdown>
    </div>

    <ul
      ref="notebookListRef"
      role="listbox"
      :aria-label="t('sidebar.notebooks')"
      class="flex-1 overflow-y-auto px-4 pb-2"
    >
      <!-- "全部" 虚拟项 -->
      <li
        v-if="notebooks.length > 0"
        :data-id="notebooks[0].id"
        role="option"
        :aria-selected="activeNotebook === notebooks[0].id"
        class="sidebar-item"
        :class="{ active: activeNotebook === notebooks[0].id }"
        @click="emit('setActiveNotebook', notebooks[0].id)"
        @keydown.enter="emit('setActiveNotebook', notebooks[0].id)"
        tabindex="0"
      >
        <div class="flex items-center">
          <component
            v-if="notebooks[0].icon && iconComponents[notebooks[0].icon]"
            :is="iconComponents[notebooks[0].icon]"
            class="w-4 h-4 mr-3 text-content-secondary"
            aria-hidden="true"
          />
          <span class="flex-1">{{ notebooks[0].name }}</span>
          <span class="text-xs text-content-tertiary">{{ notebooks[0].count }}</span>
        </div>
      </li>

      <!-- 笔记本树 -->
      <NotebookTreeItem
        v-for="node in store.notebookTree"
        :key="node.id"
        :node="node"
        :active-notebook="activeNotebook"
        :depth="0"
        @select="emit('setActiveNotebook', $event)"
        @toggle="handleNotebookToggle"
      />
    </ul>
  </div>

  <!-- 笔记本编辑弹窗 -->
  <Dialog v-model="notebookDialog" :title="notebookDialogTitle" :width="500">
    <form @submit.prevent="submitNotebookForm" :aria-label="t('sidebar.notebookForm.title')">
      <div class="space-y-4">
        <div>
          <label for="notebook-name" class="block text-sm font-medium text-content-secondary mb-1"
            >{{ t('sidebar.notebookForm.nameLabel') }}
            <span class="text-red-500" aria-hidden="true">*</span></label
          >
          <input
            id="notebook-name"
            v-model="notebookForm.name"
            type="text"
            required
            aria-required="true"
            :placeholder="t('sidebar.notebookForm.namePlaceholder')"
            class="w-full px-3 py-2 border border-edge rounded-lg focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          />
        </div>
        <div>
          <label
            for="notebook-parent"
            class="block text-sm font-medium text-content-secondary mb-1"
            >{{ t('sidebar.notebookForm.parentLabel') }}</label
          >
          <AppSelect
            v-model="notebookForm.parentId"
            :options="parentNotebookSelectOptions"
            size="md"
            class="w-full"
          />
        </div>
        <div>
          <label
            for="notebook-desc"
            class="block text-sm font-medium text-content-secondary mb-1"
            >{{ t('sidebar.notebookForm.descriptionLabel') }}</label
          >
          <input
            id="notebook-desc"
            v-model="notebookForm.description"
            type="text"
            :placeholder="t('sidebar.notebookForm.descriptionPlaceholder')"
            class="w-full px-3 py-2 border border-edge rounded-lg focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          />
        </div>
        <div>
          <label class="block text-sm font-medium text-content-secondary mb-2">{{
            t('common.icon')
          }}</label>
          <IconPicker
            v-model="notebookForm.icon"
            :placeholder="t('sidebar.selectIcon')"
            clearable
          />
        </div>
        <div>
          <label
            for="notebook-sort"
            class="block text-sm font-medium text-content-secondary mb-1"
            >{{ t('sidebar.notebookForm.sortOrderLabel') }}</label
          >
          <input
            id="notebook-sort"
            v-model.number="notebookForm.sortOrder"
            type="number"
            min="0"
            :placeholder="t('sidebar.notebookForm.sortOrderPlaceholder')"
            class="w-full px-3 py-2 border border-edge rounded-lg focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          />
        </div>
        <div>
          <label
            for="notebook-mcp-access"
            class="block text-sm font-medium text-content-secondary mb-1"
            >{{ t('settings.mcpAccess') }}</label
          >
          <AppSelect
            v-model="notebookForm.mcpAccess"
            :options="mcpAccessOptions"
            size="md"
            class="w-full"
          />
        </div>
      </div>
    </form>
    <template #footer>
      <div class="flex justify-end gap-3">
        <Button type="secondary" @click="closeNotebookDialog">{{ t('common.cancel') }}</Button>
        <Button type="primary" @click="submitNotebookForm">{{ t('common.save') }}</Button>
      </div>
    </template>
  </Dialog>

  <!-- 删除笔记本确认弹窗 -->
  <ConfirmDialog
    v-model="deleteNotebookConfirm"
    :title="t('sidebar.deleteNotebookConfirm.title')"
    :message="t('sidebar.deleteNotebookConfirm.message')"
    type="danger"
    :confirm-text="t('sidebar.deleteNotebookConfirm.confirmText')"
    @confirm="confirmDeleteNotebook"
  />
</template>
