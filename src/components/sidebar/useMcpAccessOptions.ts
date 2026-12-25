import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { AppSelectOption } from '../ui'

/** 表单复用的 MCP 访问权限下拉选项 */
export function useMcpAccessOptions() {
  const { t } = useI18n()
  return computed<AppSelectOption[]>(() => [
    { label: t('settings.mcpAccessInherit'), value: 0 },
    { label: t('settings.mcpAccessReadWrite'), value: 1 },
    { label: t('settings.mcpAccessReadOnly'), value: 2 },
    { label: t('settings.mcpAccessDeny'), value: 3 },
  ])
}
