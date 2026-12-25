import { ref, computed, reactive, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { Database, Server, HardDrive, GitBranch, Globe } from '@lucide/vue'
import { open, save } from '@tauri-apps/plugin-dialog'
import { appDataDir, join } from '@tauri-apps/api/path'
import { profileApi } from '../../api/note'
import { showNotification } from '../ui/notification'
import type { AppSelectOption } from '../ui'
import { parseError, parseErrorToAppError } from '../../utils/errorHandler'
import { GIT_REMOTE_HTTPS_EXAMPLE, GIT_REMOTE_SSH_EXAMPLE } from '../../i18n'
import type { GitRemoteAuth, ProfileConfig } from '../../types'

/** 后端大类（与后端 backend 字段对应：database / git / server） */
export type BackendKind = 'database' | 'git' | 'server'

/** 认证密码等仅驻留内存、随保存写入 Keychain 的敏感字段 */
export interface WizardSecrets {
  dbPassword: string
  gitPassword: string
  serverToken: string
  serverPassword: string
  serverClientSecret: string
  serverHeaderValue: string
}

/** 从编辑配置推断初始后端大类（兼容缺少 backend 字段的旧配置，按 datasource.type 兜底） */
const inferBackendKind = (editProfile?: ProfileConfig & { id?: string }): BackendKind => {
  const dbType = editProfile?.datasource?.type || 'sqlite'
  if (editProfile?.backend === 'server' || dbType === 'enote-server') return 'server'
  if (editProfile?.backend === 'git' || dbType === 'git') return 'git'
  return 'database'
}

/**
 * 根据远程地址推断认证方式：
 * - https:// 或 http:// → 'https'
 * - ssh:// 或 git@ → 'ssh'
 * - 其他（空/本地路径等）→ 'none'
 */
const inferGitAuthFromUrl = (url: string): GitRemoteAuth => {
  const u = url.trim().toLowerCase()
  if (u.startsWith('https://') || u.startsWith('http://')) return 'https'
  if (u.startsWith('ssh://') || u.startsWith('git@')) return 'ssh'
  return 'none'
}

/** 将 Profile 名称规范化为 ID */
const nameToId = (name: string) =>
  name
    .toLowerCase()
    .replace(/[^a-z0-9-_]/g, '-')
    .replace(/-+/g, '-')
    .replace(/^-|-$/g, '')

/** 向导全部表单状态与业务行为，供外壳与步骤组件共享 */
export function useSetupWizard(
  editProfile: (ProfileConfig & { id?: string }) | undefined,
  onComplete: () => void,
) {
  const { t } = useI18n()

  const currentStep = ref(0)
  const testing = ref(false)
  // 测试连接结果（常驻内联展示，避免被右上角 toast 忽略）
  const testResult = ref<{ ok: boolean; message: string } | null>(null)
  const saving = ref(false)
  const saveError = ref('')
  const encryptionKeyGenerated = ref(false)
  const encryptionKey = ref('')

  const secrets = reactive<WizardSecrets>({
    dbPassword: '',
    gitPassword: '',
    serverToken: '',
    serverPassword: '',
    serverClientSecret: '',
    serverHeaderValue: '',
  })

  const steps = computed(() => [
    t('setup.step.dbType'),
    t('setup.step.connection'),
    t('setup.step.security'),
    t('setup.step.finish'),
  ])

  /** 当前选中的后端大类（Step 0 卡片） */
  const backendKind = ref<BackendKind>(inferBackendKind(editProfile))
  const isServerBackend = computed(() => form.datasource.type === 'enote-server')
  const isGitBackend = computed(() => form.datasource.type === 'git')

  const form = reactive<ProfileConfig>({
    name: editProfile?.name || '',
    icon: editProfile?.icon || '',
    // 兼容缺少 backend 字段的旧配置：按 datasource.type 推断兜底
    backend: editProfile?.backend || inferBackendKind(editProfile),
    datasource: {
      type: editProfile?.datasource?.type || 'sqlite',
      path: editProfile?.datasource?.path || '',
      host: editProfile?.datasource?.host || 'localhost',
      port: editProfile?.datasource?.port || 3306,
      database: editProfile?.datasource?.database || '',
      username: editProfile?.datasource?.username || '',
      authMethod: editProfile?.datasource?.authMethod || 'password',
      ssl: {
        mode: editProfile?.datasource?.ssl?.mode || 'disabled',
        caCert: editProfile?.datasource?.ssl?.caCert || '',
        clientCert: editProfile?.datasource?.ssl?.clientCert || '',
        clientKey: editProfile?.datasource?.ssl?.clientKey || '',
      },
    },
    server: editProfile?.server || {
      url: '',
      authMethod: { type: 'none' },
      timeout: 30,
    },
    git: {
      repoPath: editProfile?.git?.repoPath || '',
      remoteUrl: editProfile?.git?.remoteUrl || '',
      remoteAuth: editProfile?.git?.remoteAuth || 'none',
      remoteUsername: editProfile?.git?.remoteUsername || '',
    },
    security: {
      contentEncryption: editProfile?.security?.contentEncryption || false,
    },
  })

  /** Step 0：后端大类选项（与后端 backend 字段一一对应） */
  const backendOptions = computed(() => [
    {
      value: 'database' as BackendKind,
      label: t('setup.dbType.database'),
      desc: t('setup.dbType.databaseDesc'),
      icon: Database,
    },
    {
      value: 'git' as BackendKind,
      label: t('setup.dbType.git'),
      desc: t('setup.dbType.gitDesc'),
      icon: GitBranch,
    },
    {
      value: 'server' as BackendKind,
      label: t('setup.dbType.enoteServer'),
      desc: t('setup.dbType.enoteServerDesc'),
      icon: Globe,
    },
  ])

  /** Step 1：数据库引擎分段选项（仅数据库后端显示） */
  const databaseTypeOptions = computed(() => [
    { value: 'sqlite', label: t('setup.dbType.sqlite'), icon: HardDrive },
    { value: 'mysql', label: t('setup.dbType.mysql'), icon: Database },
    { value: 'postgres', label: t('setup.dbType.postgres'), icon: Server },
  ])

  /** Git 远程认证分段选项 */
  const gitAuthOptions = computed<{ value: GitRemoteAuth; label: string }[]>(() => [
    { value: 'none', label: t('setup.gitAuthNone') },
    { value: 'https', label: t('setup.gitAuthHttps') },
    { value: 'ssh', label: t('setup.gitAuthSsh') },
  ])

  const sslModeOptions = computed(() => {
    const base = [
      { value: 'disabled', label: t('setup.sslModeDisabled') },
      { value: 'preferred', label: t('setup.sslModePreferred') },
      { value: 'required', label: t('setup.sslModeRequired') },
      { value: 'verify-ca', label: t('setup.sslModeVerifyCa') },
    ]
    if (form.datasource.type === 'mysql') {
      base.push({ value: 'verify-identity', label: t('setup.sslModeVerifyIdentity') })
    } else {
      base.push({ value: 'verify-full', label: t('setup.sslModeVerifyFull') })
    }
    return base
  })

  const sslModeSelectOptions = computed<AppSelectOption[]>(() => sslModeOptions.value)

  const canNext = computed(() => {
    if (currentStep.value === 0) return true
    if (currentStep.value === 1) {
      if (!form.name.trim()) return false
      if (isServerBackend.value) return !!form.server?.url?.trim()
      if (isGitBackend.value) return !!form.git?.repoPath?.trim()
      if (form.datasource.type === 'sqlite') return true
      return !!(form.datasource.host && form.datasource.port && form.datasource.database)
    }
    return true
  })

  /** 各数据库类型的推荐默认值 */
  const dbTypeDefaults: Record<
    string,
    { name: string; host: string; port: number; database: string; username: string }
  > = {
    sqlite: {
      name: t('setup.defaultName.sqlite'),
      host: '',
      port: 0,
      database: '',
      username: '',
    },
    git: {
      name: t('setup.defaultName.git'),
      host: '',
      port: 0,
      database: '',
      username: '',
    },
    mysql: {
      name: t('setup.defaultName.mysql'),
      host: 'localhost',
      port: 3306,
      database: 'enote',
      username: 'root',
    },
    postgres: {
      name: t('setup.defaultName.postgres'),
      host: 'localhost',
      port: 5432,
      database: 'enote',
      username: 'postgres',
    },
    'enote-server': {
      name: 'ENote Server',
      host: '',
      port: 0,
      database: '',
      username: '',
    },
  }

  /** 标记用户是否手动修改过某个字段（修改过则不覆盖） */
  const userEdited = reactive<Record<string, boolean>>({
    name: !!editProfile?.name,
    path: !!editProfile?.datasource?.path,
    repoPath: !!editProfile?.git?.repoPath,
    host: !!editProfile?.datasource?.host,
    database: !!editProfile?.datasource?.database,
    username: !!editProfile?.datasource?.username,
  })

  /** 按当前 datasource.type 填充推荐默认值（用户手动修改过的字段不覆盖） */
  const applyTypeDefaults = async () => {
    const defaults = dbTypeDefaults[form.datasource.type]
    if (!defaults) return

    // 仅在用户未手动修改时填充默认名称
    if (!userEdited.name || !form.name.trim()) {
      form.name = defaults.name
      userEdited.name = false
    }
    if (form.datasource.type === 'sqlite') {
      // SQLite 默认路径：应用数据目录/enote.db
      if (!userEdited.path || !form.datasource.path) {
        try {
          const dataDir = await appDataDir()
          form.datasource.path = await join(dataDir, 'enote.db')
        } catch {
          // 获取失败时不填充，用户手动选择
        }
      }
    } else if (isGitBackend.value) {
      // Git 默认仓库路径：应用数据目录/notes-repo
      if ((!userEdited.repoPath || !form.git?.repoPath) && form.git) {
        try {
          const dataDir = await appDataDir()
          form.git.repoPath = await join(dataDir, 'notes-repo')
        } catch {
          // 获取失败时不填充，用户手动选择
        }
      }
    } else {
      if (!userEdited.host || !form.datasource.host) {
        form.datasource.host = defaults.host
      }
      form.datasource.port = defaults.port
      if (!userEdited.database || !form.datasource.database) {
        form.datasource.database = defaults.database
      }
      if (!userEdited.username || !form.datasource.username) {
        form.datasource.username = defaults.username
      }
    }
  }

  /** Step 0 选择后端大类，同步 backend 字段与 datasource.type */
  const selectBackend = (kind: BackendKind) => {
    backendKind.value = kind
    form.backend = kind
    if (kind === 'database') {
      if (!['sqlite', 'mysql', 'postgres'].includes(form.datasource.type)) {
        form.datasource.type = 'sqlite'
      }
    } else if (kind === 'git') {
      form.datasource.type = 'git'
    } else {
      form.datasource.type = 'enote-server'
    }
  }

  /** Step 1 切换数据库引擎，并立即套用该引擎的推荐默认值 */
  const selectDatabaseType = async (type: string) => {
    if (form.datasource.type === type) return
    form.datasource.type = type
    await applyTypeDefaults()
  }

  const nextStep = async () => {
    if (currentStep.value === 0) {
      await applyTypeDefaults()
    }
    currentStep.value++
  }

  /** 远程地址失焦时，自动把认证方式切到与协议匹配的选项 */
  const onGitRemoteUrlBlur = () => {
    const inferred = inferGitAuthFromUrl(form.git?.remoteUrl || '')
    if (inferred !== 'none') {
      form.git!.remoteAuth = inferred
    }
    // 地址变化后，旧的连接测试结果不再可信
    testResult.value = null
  }

  /** 重置为默认值（强制覆盖所有字段） */
  const resetToDefaults = async () => {
    const defaults = dbTypeDefaults[form.datasource.type]
    if (!defaults) return

    form.name = defaults.name
    if (form.datasource.type === 'sqlite') {
      try {
        const dataDir = await appDataDir()
        form.datasource.path = await join(dataDir, 'enote.db')
      } catch {
        form.datasource.path = ''
      }
    } else if (isGitBackend.value) {
      try {
        const dataDir = await appDataDir()
        if (form.git) form.git.repoPath = await join(dataDir, 'notes-repo')
      } catch {
        if (form.git) form.git.repoPath = ''
      }
    } else {
      form.datasource.host = defaults.host
      form.datasource.port = defaults.port
      form.datasource.database = defaults.database
      form.datasource.username = defaults.username
      form.datasource.authMethod = 'password'
      form.datasource.ssl.mode = 'disabled'
      form.datasource.ssl.caCert = ''
      form.datasource.ssl.clientCert = ''
      form.datasource.ssl.clientKey = ''
    }
    secrets.dbPassword = ''

    // 重置编辑标记
    userEdited.name = false
    userEdited.path = false
    userEdited.repoPath = false
    userEdited.host = false
    userEdited.database = false
    userEdited.username = false
  }

  /** 新建数据库文件（save 对话框，选择保存位置） */
  const selectDbPathNew = async () => {
    const path = await save({
      title: t('setup.createNewDb'),
      defaultPath: 'enote.db',
      filters: [{ name: 'SQLite', extensions: ['db'] }],
    })
    if (path) {
      form.datasource.path = path as string
      userEdited.path = true
    }
  }

  /** 打开已有数据库文件（open 对话框） */
  const selectDbPathExisting = async () => {
    const path = await open({
      title: t('setup.openExistingDb'),
      filters: [{ name: 'SQLite', extensions: ['db', 'sqlite', 'sqlite3'] }],
    })
    if (path) {
      form.datasource.path = path as string
      userEdited.path = true
    }
  }

  /** 选择 Git 仓库目录（open 对话框，目录模式） */
  const selectRepoDir = async () => {
    const path = await open({
      title: t('setup.selectRepoDir'),
      directory: true,
    })
    if (path && form.git) {
      form.git.repoPath = path as string
      userEdited.repoPath = true
    }
  }

  const toggleEncryption = async () => {
    form.security.contentEncryption = !form.security.contentEncryption
    if (form.security.contentEncryption && !encryptionKeyGenerated.value) {
      try {
        encryptionKey.value = await profileApi.generateEncryptionKey()
        encryptionKeyGenerated.value = true
      } catch {
        form.security.contentEncryption = false
      }
    }
  }

  const testConn = async () => {
    testing.value = true
    testResult.value = null
    try {
      if (isServerBackend.value && form.server) {
        await profileApi.testServerConnection(
          form.server,
          secrets.serverToken || undefined,
          secrets.serverPassword || undefined,
          secrets.serverHeaderValue || undefined,
        )
      } else if (isGitBackend.value) {
        if (!form.git?.remoteUrl?.trim()) {
          throw new Error(t('setup.gitRemoteUrlRequired'))
        }
        await profileApi.testGitConnection(
          form.git.remoteUrl.trim(),
          form.git.remoteAuth || 'none',
          form.git.remoteUsername || undefined,
          secrets.gitPassword || undefined,
        )
      } else {
        await profileApi.testConnection(form, secrets.dbPassword || undefined)
      }
      const okMsg = t('setup.testSuccess')
      showNotification({ type: 'success', message: okMsg })
      testResult.value = { ok: true, message: okMsg }
    } catch (e: unknown) {
      const appError = parseErrorToAppError(e)
      const errMsg = `${t('setup.testFailed')}: ${appError.message}`
      showNotification({
        type: 'error',
        message: errMsg,
        detail: appError.details,
      })
      testResult.value = { ok: false, message: errMsg }
    } finally {
      testing.value = false
    }
  }

  // 连接相关配置被修改后，清除上一轮测试结果的常驻提示，避免误导
  watch(
    () => [
      form.git?.remoteUrl,
      form.git?.remoteAuth,
      form.git?.remoteUsername,
      secrets.gitPassword,
      form.datasource.host,
      form.datasource.port,
      form.datasource.database,
      form.datasource.username,
      secrets.dbPassword,
      form.server?.url,
      secrets.serverToken,
      secrets.serverPassword,
    ],
    () => {
      testResult.value = null
    },
  )

  const saveAndConnect = async () => {
    saving.value = true
    saveError.value = ''
    currentStep.value = 3

    try {
      const profileId = editProfile?.id || nameToId(form.name) || `profile-${Date.now()}`

      // 先保存 profile 配置到磁盘
      await profileApi.saveProfile(
        profileId,
        form,
        secrets.dbPassword || undefined,
        form.security.contentEncryption ? encryptionKey.value : undefined,
        // Server 认证信息
        secrets.serverToken || undefined,
        secrets.serverPassword || undefined,
        secrets.serverClientSecret || undefined,
        // Git HTTPS 密码/访问令牌（写入 Keychain）
        secrets.gitPassword || undefined,
      )

      // 必须等待 reconnectProfile 完成（后端已把 note_store 就绪）再进入主界面，
      // 否则 initialize 的并行数据加载会因 note_store 尚为 None 而全部报 DB_NOT_CONNECTED，
      // 表现为「加载笔记 / 笔记本 / 标签失败」的一堆前端错误提示。
      // 注意：reconnect 内部的远程同步是后端 fire-and-forget（spawn 后不阻塞），
      // 此处 await 不会卡在 Git 同步上，仅等状态切换（note_store 就绪）即返回。
      try {
        await profileApi.reconnectProfile(profileId)
      } catch (e: unknown) {
        saveError.value = parseError(e)
        saving.value = false
        return
      }

      onComplete()
    } catch (e: unknown) {
      saveError.value = parseError(e)
      saving.value = false
    }
  }

  // reactive 包装使步骤组件模板中可直接读写 wizard.currentStep 等状态，无需 .value
  return reactive({
    GIT_REMOTE_HTTPS_EXAMPLE,
    GIT_REMOTE_SSH_EXAMPLE,
    currentStep,
    testing,
    testResult,
    saving,
    saveError,
    encryptionKeyGenerated,
    encryptionKey,
    form,
    secrets,
    userEdited,
    backendKind,
    isServerBackend,
    isGitBackend,
    steps,
    backendOptions,
    databaseTypeOptions,
    gitAuthOptions,
    sslModeSelectOptions,
    canNext,
    applyTypeDefaults,
    selectBackend,
    selectDatabaseType,
    nextStep,
    resetToDefaults,
    selectDbPathNew,
    selectDbPathExisting,
    selectRepoDir,
    onGitRemoteUrlBlur,
    toggleEncryption,
    testConn,
    saveAndConnect,
  })
}

export type SetupWizardState = ReturnType<typeof useSetupWizard>
