<template>
  <Dialog
    :model-value="modelValue"
    @update:model-value="$emit('update:modelValue', $event)"
    :width="440"
  >
    <div class="unsaved-content">
      <div class="unsaved-icon">
        <AlertTriangle class="w-6 h-6" />
      </div>
      <div class="unsaved-body">
        <h3 class="unsaved-title">{{ t('editor.unsavedChanges.title') }}</h3>
        <p class="unsaved-message">{{ t('editor.unsavedChanges.message') }}</p>
      </div>
    </div>

    <template #footer>
      <div class="flex flex-wrap justify-end gap-2">
        <Button type="secondary" @click="handleCancel">{{ t('common.cancel') }}</Button>
        <Button type="danger" @click="handleDiscard">
          {{ t('editor.unsavedChanges.discardText') }}
        </Button>
        <Button type="primary" @click="handleSave">
          {{ t('editor.unsavedChanges.saveAndContinue') }}
        </Button>
      </div>
    </template>
  </Dialog>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { AlertTriangle } from '@lucide/vue'
import { Button, Dialog } from './ui'

defineProps<{ modelValue: boolean }>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  save: []
  discard: []
  cancel: []
}>()

const { t } = useI18n()

const handleCancel = () => {
  emit('update:modelValue', false)
  emit('cancel')
}

const handleDiscard = () => {
  emit('update:modelValue', false)
  emit('discard')
}

const handleSave = () => {
  emit('update:modelValue', false)
  emit('save')
}
</script>

<style scoped>
.unsaved-content {
  display: flex;
  align-items: flex-start;
  gap: 1rem;
}

.unsaved-icon {
  flex-shrink: 0;
  width: 48px;
  height: 48px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, #fffbeb 0%, var(--color-warning-light) 100%);
  color: #d97706;
}

.unsaved-body {
  flex: 1;
  padding-top: 4px;
}

.unsaved-title {
  font-size: 1.125rem;
  font-weight: 600;
  color: var(--color-text-primary);
  margin: 0 0 0.5rem 0;
}

.unsaved-message {
  font-size: 0.9375rem;
  color: var(--color-text-secondary);
  line-height: 1.5;
  margin: 0;
}
</style>
