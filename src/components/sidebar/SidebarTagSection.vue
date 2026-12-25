<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Plus, Pencil, Trash2, Menu, Shield } from '@lucide/vue'
import {
  Button,
  IconPicker,
  StylePicker,
  Dialog,
  Dropdown,
  DropdownItem,
  ConfirmDialog,
  AppSelect,
} from '../ui'
import { iconComponents } from '../ui/icons'
import { McpAccess } from '../../types'
import type { ShowTag } from '../../types'
import { useSortableTree } from './useSortableTree'
import { useMcpAccessOptions } from './useMcpAccessOptions'

const props = defineProps<{
  tags: ShowTag[]
  activeTag: string
  enabled: boolean
}>()

const emit = defineEmits<{
  setActiveTag: [id: string]
  saveTag: [tag: ShowTag]
  deleteTag: [id: string]
  reorderTags: [orders: [string, number][]]
}>()

const { t } = useI18n()
const tagListRef = ref<HTMLElement>()
const tagDropdownRef = ref()

interface TagForm {
  id: string
  name: string
  icon: string
  cls: string
  sortOrder: number
  mcpAccess: McpAccess
}

const tagForm = reactive<TagForm>({
  id: '',
  name: '',
  icon: '',
  cls: '',
  sortOrder: 0,
  mcpAccess: McpAccess.Inherit,
})

const tagDialog = ref(false)
const tagDialogTitle = ref(t('sidebar.tagForm.createTitle'))
const deleteTagConfirm = ref(false)
const mcpAccessOptions = useMcpAccessOptions()

const showTagEditAndDelete = computed(() => {
  return props.tags.length > 0 && props.activeTag !== '' && props.activeTag !== '0'
})

const submitTagForm = () => {
  if (!tagForm.name.trim()) {
    return
  }

  emit('saveTag', {
    id: tagForm.id,
    name: tagForm.name,
    icon: tagForm.icon,
    cls: tagForm.cls,
    sortOrder: tagForm.sortOrder,
    mcpAccess: tagForm.mcpAccess,
  })

  tagDialog.value = false
}

const resetTagForm = () => {
  tagForm.id = ''
  tagForm.name = ''
  tagForm.icon = ''
  tagForm.cls = ''
  tagForm.sortOrder = 0
  tagForm.mcpAccess = McpAccess.Inherit
}

const closeTagDialog = () => {
  resetTagForm()
  tagDialog.value = false
}

const handleTagCommand = (command: string) => {
  tagDropdownRef.value?.close()

  if (command === 'create') {
    resetTagForm()
    tagDialogTitle.value = t('sidebar.tagForm.createTitle')
    tagDialog.value = true
  } else if (command === 'edit') {
    const tag = props.tags.find((item) => item.id === props.activeTag)

    if (tag) {
      tagForm.id = tag.id ?? ''
      tagForm.name = tag.name ?? ''
      tagForm.icon = tag.icon ?? ''
      tagForm.cls = tag.cls ?? ''
      tagForm.sortOrder = tag.sortOrder ?? 0
      tagForm.mcpAccess = tag.mcpAccess ?? McpAccess.Inherit
    }

    tagDialogTitle.value = t('sidebar.tagForm.editTitle')
    tagDialog.value = true
  } else if (command === 'delete') {
    deleteTagConfirm.value = true
  }
}

const confirmDeleteTag = () => {
  emit('deleteTag', props.activeTag)
}

useSortableTree(
  tagListRef,
  computed(() => props.enabled),
  (orders) => emit('reorderTags', orders),
)
</script>

<template>
  <!-- 标签区块：flex-1 独立滚动 -->
  <div class="flex-1 min-h-0 flex flex-col">
    <div class="flex justify-between items-center px-4 pt-4 pb-2 shrink-0">
      <h2 class="text-sm font-semibold text-content-secondary uppercase tracking-wider">
        {{ t('sidebar.tags') }}
      </h2>
      <Dropdown ref="tagDropdownRef" @command="handleTagCommand">
        <template #trigger>
          <Menu class="w-4 h-4 text-content-secondary hover:text-content cursor-pointer" />
        </template>
        <DropdownItem command="create" @command="handleTagCommand">
          <Plus class="w-4 h-4" />
          <span>{{ t('common.add') }}</span>
        </DropdownItem>
        <DropdownItem v-if="showTagEditAndDelete" command="edit" @command="handleTagCommand">
          <Pencil class="w-4 h-4" />
          <span>{{ t('common.edit') }}</span>
        </DropdownItem>
        <DropdownItem v-if="showTagEditAndDelete" command="delete" @command="handleTagCommand">
          <Trash2 class="w-4 h-4" />
          <span>{{ t('common.delete') }}</span>
        </DropdownItem>
      </Dropdown>
    </div>

    <ul
      ref="tagListRef"
      class="space-y-1 flex-1 overflow-y-auto px-4 pb-2"
      role="listbox"
      :aria-label="t('sidebar.tags')"
    >
      <li
        v-for="tag in tags"
        :key="tag.id"
        :data-id="tag.id"
        v-memo="[tag.id, tag.name, tag.icon, tag.cls, tag.mcpAccess, activeTag === tag.id]"
        role="option"
        :aria-selected="activeTag === tag.id"
        :class="['sidebar-item', { active: activeTag === tag.id }]"
        @click="emit('setActiveTag', tag.id)"
        @keydown.enter="emit('setActiveTag', tag.id)"
        tabindex="0"
      >
        <div class="flex items-center">
          <component
            v-if="tag.icon && iconComponents[tag.icon]"
            :is="iconComponents[tag.icon]"
            class="w-4 h-4 mr-3 text-content-secondary"
            aria-hidden="true"
          />
          <span v-else-if="tag.cls" :class="['mr-3', tag.cls]" aria-hidden="true">●</span>
          <span class="flex-1">{{ tag.name }}</span>
          <Shield
            v-if="tag.mcpAccess && tag.mcpAccess > 0"
            class="w-3 h-3 text-content-tertiary"
            :title="t('settings.mcpAccess')"
          />
        </div>
      </li>
    </ul>
  </div>

  <!-- 标签编辑弹窗 -->
  <Dialog v-model="tagDialog" :title="tagDialogTitle" :width="500">
    <form @submit.prevent="submitTagForm" :aria-label="t('sidebar.tagForm.title')">
      <div class="space-y-4">
        <div>
          <label for="tag-name" class="block text-sm font-medium text-content-secondary mb-1"
            >{{ t('sidebar.tagForm.nameLabel') }}
            <span class="text-red-500" aria-hidden="true">*</span></label
          >
          <input
            id="tag-name"
            v-model="tagForm.name"
            type="text"
            required
            aria-required="true"
            :placeholder="t('sidebar.tagForm.namePlaceholder')"
            class="w-full px-3 py-2 border border-edge rounded-lg focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          />
        </div>
        <div>
          <label class="block text-sm font-medium text-content-secondary mb-2">{{
            t('common.icon')
          }}</label>
          <IconPicker
            v-model="tagForm.icon"
            :placeholder="t('sidebar.tagForm.iconPlaceholder')"
            clearable
          />
        </div>
        <div>
          <label class="block text-sm font-medium text-content-secondary mb-2">{{
            t('sidebar.tagForm.colorLabel')
          }}</label>
          <StylePicker
            v-model="tagForm.cls"
            :placeholder="t('sidebar.tagForm.colorPlaceholder')"
            clearable
          />
        </div>
        <div>
          <label for="tag-sort" class="block text-sm font-medium text-content-secondary mb-1">{{
            t('sidebar.tagForm.sortOrderLabel')
          }}</label>
          <input
            id="tag-sort"
            v-model.number="tagForm.sortOrder"
            type="number"
            min="0"
            :placeholder="t('sidebar.tagForm.sortOrderPlaceholder')"
            class="w-full px-3 py-2 border border-edge rounded-lg focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
          />
        </div>
        <div>
          <label
            for="tag-mcp-access"
            class="block text-sm font-medium text-content-secondary mb-1"
            >{{ t('settings.mcpAccess') }}</label
          >
          <AppSelect
            v-model="tagForm.mcpAccess"
            :options="mcpAccessOptions"
            size="md"
            class="w-full"
          />
        </div>
      </div>
    </form>
    <template #footer>
      <div class="flex justify-end gap-3">
        <Button type="secondary" @click="closeTagDialog">{{ t('common.cancel') }}</Button>
        <Button type="primary" @click="submitTagForm">{{ t('common.save') }}</Button>
      </div>
    </template>
  </Dialog>

  <!-- 删除标签确认弹窗 -->
  <ConfirmDialog
    v-model="deleteTagConfirm"
    :title="t('sidebar.deleteTagConfirm.title')"
    :message="t('sidebar.deleteTagConfirm.message')"
    type="danger"
    :confirm-text="t('sidebar.deleteTagConfirm.confirmText')"
    @confirm="confirmDeleteTag"
  />
</template>
