import { inject, type InjectionKey } from 'vue'
import type { SetupWizardState } from './useSetupWizard'

/** 向导状态注入键：避免逐层传递可变表单对象造成 prop 变更告警 */
export const SETUP_WIZARD_KEY: InjectionKey<SetupWizardState> = Symbol('SetupWizardState')

/** 在任意步骤组件中获取共享的向导状态 */
export function useSetupWizardState(): SetupWizardState {
  const wizard = inject(SETUP_WIZARD_KEY)
  if (!wizard) {
    throw new Error('useSetupWizardState must be used inside SetupWizard')
  }
  return wizard
}
