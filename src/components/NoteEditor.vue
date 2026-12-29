<template>
  <div class="flex-1 h-full flex flex-col overflow-hidden bg-surface shadow-sm relative">
    <main
      class="flex-1 flex flex-col min-h-0 overflow-hidden editor-main"
      role="main"
      :aria-label="t('aria.noteEditor')"
    >
      <!-- 未选中笔记时的空态（避免窗口最大化后右侧一片空白） -->
      <div
        v-if="!activeNote"
        class="flex-1 flex items-center justify-center px-6 text-sm text-content-secondary text-center"
      >
        {{ t('editor.noNoteSelected') }}
      </div>

      <!-- TipTap 编辑器工具栏（始终显示） -->
      <div v-if="activeNote">
        <TiptapToolbar
          :editor="editor ?? null"
          :source-mode="sourceMode"
          :content-type="activeNote?.contentType ?? ContentType.Html"
          :is-new-note="isNewNote"
          :edit-mode="editMode"
          :markdown-layout="markdownLayout"
          :toc-visible="tocVisible"
          @toggle-source-mode="toggleSourceMode"
          @update:content-type="handleContentTypeChange"
          @update:markdown-layout="handleMarkdownLayoutChange"
          @toggle-toc="toggleToc"
          @edit="handleEdit"
          @save="handleSave"
          @finish="emit('finishEdit')"
          @cancel="handleCancel"
          @delete="handleDelete"
          @settings="handleSettings"
          @export="handleExport"
          @print="handlePrint"
          @history="handleHistory"
          @save-as-template="emit('saveAsTemplate')"
        />
      </div>

      <!-- 标题输入区域 -->
      <EditorTitleBar
        ref="titleBarRef"
        :active-note="activeNote"
        :edit-mode="editMode"
        :layout="layout"
        @update-title="(val: string) => emit('updateNoteTitle', val)"
        @back="emit('back')"
        @focus-content="handleFocusContent"
      />

      <!-- TipTap 编辑器 / Markdown 源码编辑器 -->
      <div v-if="activeNote" class="relative flex-1">
        <!-- Markdown 双面板布局 -->
        <MarkdownSplitEditor
          v-if="isMarkdownMode && markdownLayout !== MarkdownLayout.None && editMode"
          :layout="markdownLayout"
          :source="markdownSource"
          @update:source="handleMarkdownSourceUpdate"
        >
          <template #preview>
            <editor-content :editor="editor" />
          </template>
        </MarkdownSplitEditor>

        <!-- Markdown 单面板模式（源码或预览） -->
        <template v-else-if="isMarkdownMode">
          <textarea
            v-if="sourceMode && editMode"
            v-model="markdownSource"
            class="markdown-source"
            :placeholder="t('editor.editorDialog.markdownSource')"
            @input="handleSourceChange"
          />
          <editor-content
            v-else
            :editor="editor"
            :class="editMode ? 'tiptap-editor-edit' : 'tiptap-editor'"
          />
        </template>

        <!-- 富文本模式 -->
        <editor-content
          v-else
          :editor="editor"
          :class="editMode ? 'tiptap-editor-edit' : 'tiptap-editor'"
        />

        <!-- 目录面板 -->
        <TableOfContents
          :items="tocItems"
          :visible="tocVisible"
          :editor="editor ?? null"
          @close="tocVisible = false"
        />
      </div>
    </main>

    <!-- 右侧悬浮抽屉 -->
    <EditorDrawer
      :active-note="activeNote"
      :is-new-note="isNewNote"
      :show-attachment="showAttachmentPanel"
      :show-link="showLinkPanel"
      @switch-tab="handleDrawerTabSwitch"
      @close="closeDrawer"
      @navigate-to-note="(id: number) => emit('navigateToNote', id)"
    />

    <!-- 设置弹窗 -->
    <EditorSettingsDialog
      v-model="settingDialog"
      :notebooks="notebooks"
      :tags="tags"
      :notebook-id="activeNote?.notebookId ?? ''"
      :selected-tag-ids="activeNote?.tags?.map((t) => t.id) ?? []"
      :mcp-access="activeNote?.mcpAccess"
      @save="handleSettingFormSubmit"
    />

    <!-- 导出对话框 -->
    <ExportDialog v-model="exportDialog" :note="activeNote" />

    <NoteHistoryDialog
      v-model:visible="historyVisible"
      v-model:data="historyData"
      v-model:current-page="currentPage"
      v-model:page-size="pageSize"
      v-model:total="total"
      :loading="historyLoading"
      @open="$emit('open')"
      @size-change="handleSizeChange"
      @current-change="handleCurrentChange"
    />

    <!-- 删除笔记确认弹窗 -->
    <ConfirmDialog
      v-model="deleteNoteConfirm"
      :title="t('editor.deleteNoteConfirm.title')"
      :message="t('editor.deleteNoteConfirm.message')"
      type="danger"
      :confirm-text="t('editor.deleteNoteConfirm.confirmText')"
      @confirm="confirmDeleteNote"
    />

    <!-- 底部状态栏 -->
    <EditorStatusBar
      v-if="activeNote && editor"
      :editor="editor"
      :show-panel-buttons="!!activeNote && !isNewNote"
      :attachment-active="showAttachmentPanel"
      :link-active="showLinkPanel"
      @toggle-attachment="toggleAttachment"
      @toggle-link="toggleLink"
    />
  </div>
</template>
<script setup lang="ts">
import { watch, ref, computed, toRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { EditorContent } from '@tiptap/vue-3'
import TiptapToolbar from './TiptapToolbar.vue'
import EditorSettingsDialog from './EditorSettingsDialog.vue'
import ExportDialog from './ExportDialog.vue'
import { ConfirmDialog } from './ui'
import { ContentType, McpAccess, MarkdownLayout } from '../types'
import type { NoteHistory, ShowNote, ShowNotebook, ShowTag } from '../types'
import type { LayoutMode } from '../composables/usePlatform'
import { isTemporaryId } from '../utils/validation'
import { exportAsPdf } from '../utils/export'
import { useEditorInstance } from '../composables/useEditorInstance'
import { useEditorPanels } from '../composables/useEditorPanels'
import { useMarkdownSource } from '../composables/useMarkdownSource'
import NoteHistoryDialog from './NoteHistoryDialog.vue'
import TableOfContents from './TableOfContents.vue'
import EditorStatusBar from './EditorStatusBar.vue'
import EditorDrawer from './EditorDrawer.vue'
import EditorTitleBar from './EditorTitleBar.vue'
import MarkdownSplitEditor from './MarkdownSplitEditor.vue'

interface Props {
  notebooks: ShowNotebook[]
  tags: ShowTag[]
  activeNote: ShowNote | null
  editMode: boolean
  historyLoading?: boolean
  mobile?: boolean
  layout?: LayoutMode
}

const { t } = useI18n()

const props = defineProps<Props>()

const emit = defineEmits<{
  saveNote: []
  cancelEdit: []
  deleteNote: []
  toggleEditMode: []
  finishEdit: []
  updateNoteTitle: [title: string]
  updateNoteContent: [content: string]
  updateNoteContentType: [contentType: ContentType]
  updateNoteSetting: [notebookId: string, tagIds: string[], mcpAccess: McpAccess]
  sizeChange: [pageSize: number]
  currentChange: [currentPage: number]
  open: []
  navigateToNote: [id: number]
  saveAsTemplate: []
  back: []
}>()

// 判断是否为新建笔记
const isNewNote = computed(() => isTemporaryId(props.activeNote?.id))
const isMarkdownMode = computed(() => props.activeNote?.contentType === ContentType.Markdown)
const activeNoteRef = toRef(props, 'activeNote')
const editModeRef = toRef(props, 'editMode')
const onContentChange = (content: string) => emit('updateNoteContent', content)

const settingDialog = ref(false)
const exportDialog = ref(false)
const deleteNoteConfirm = ref(false)
const historyData = defineModel<NoteHistory[]>('historyData')
const currentPage = defineModel<number>('currentPage')
const pageSize = defineModel<number>('pageSize')
const total = defineModel<number>('total')
const historyVisible = ref<boolean>(false)

// 标题栏引用
const titleBarRef = ref<InstanceType<typeof EditorTitleBar> | null>(null)
const { editor, tocVisible, tocItems, toggleToc, createEditor } = useEditorInstance({
  activeNote: activeNoteRef,
  editMode: editModeRef,
  isNewNote,
  titleBarRef,
  onContentChange,
})

const {
  showAttachmentPanel,
  showLinkPanel,
  handleDrawerTabSwitch,
  toggleAttachment,
  toggleLink,
  closeDrawer,
} = useEditorPanels()

const {
  sourceMode,
  markdownSource,
  markdownLayout,
  handleMarkdownLayoutChange,
  toggleSourceMode,
  handleMarkdownSourceUpdate,
  handleSourceChange,
  reset: resetMarkdownSource,
} = useMarkdownSource({ editor, activeNote: activeNoteRef, onContentChange })

// 从标题栏跳转到正文编辑区
const handleFocusContent = () => {
  editor.value?.commands.focus('start')
}

// 切换笔记时重置源码模式、布局并关闭抽屉
watch(activeNoteRef, () => {
  resetMarkdownSource()
  closeDrawer()
})

// 工具栏事件处理
const handleEdit = () => emit('toggleEditMode')
const handleSave = () => emit('saveNote')
const handleCancel = () => emit('cancelEdit')
const handleDelete = () => {
  deleteNoteConfirm.value = true
}
const handleSettings = () => {
  settingDialog.value = true
}
const handleExport = () => {
  exportDialog.value = true
}
const handlePrint = () => {
  if (!props.activeNote || !editor.value) return
  const title = props.activeNote.title || t('export.untitledNote')
  const content =
    props.activeNote.contentType === ContentType.Markdown
      ? editor.value.getHTML()
      : props.activeNote.content
  exportAsPdf(title, content)
}
const handleHistory = () => {
  historyVisible.value = true
}
const handleSizeChange = (val: number) => emit('sizeChange', val)
const handleCurrentChange = (val: number) => emit('currentChange', val)
const handleSettingFormSubmit = (notebookId: string, tagIds: string[], mcpAccess: McpAccess) => {
  if (props.activeNote) {
    emit('updateNoteSetting', notebookId, tagIds, mcpAccess)
  }
}
const confirmDeleteNote = () => emit('deleteNote')

// 处理内容类型变化（仅新建笔记时可用）
const handleContentTypeChange = (contentType: ContentType) => {
  if (props.activeNote && isNewNote.value) {
    const oldContentType = props.activeNote.contentType
    emit('updateNoteContentType', contentType)

    if (oldContentType !== contentType) {
      void createEditor(contentType, props.activeNote.content)
      if (props.editMode) {
        editor.value?.setEditable(true)
      }
    }
  }
}
</script>

<!-- 共享 ProseMirror 样式 -->
<style src="../styles/prosemirror.css"></style>

<style scoped src="../styles/note-editor.css"></style>
