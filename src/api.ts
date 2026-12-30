import { Channel, invoke } from '@tauri-apps/api/core'

export type Harness = string
export type Theme = 'dark' | 'light'
export type OperationAction = 'install' | 'update' | 'uninstall'

export interface HarnessDescriptor {
  id: Harness
  label: string
  builtIn: boolean
  visible: boolean
  destinationAvailable: boolean
  destinationMissing: boolean
}

export interface Settings {
  source: string | null
  destinations: Record<Harness, string>
  custom_harnesses: Record<Harness, string>
  rules_files: Record<Harness, string>
  theme: Theme
  check_updates: boolean
}

export interface SettingsResponse {
  settings: Settings
  settingsFile: string
  error: string | null
  harnesses: HarnessDescriptor[]
  sourceVersioned: boolean
}

export interface Difference {
  path: string
  kind: 'added' | 'removed' | 'changed' | 'type_changed'
}

export interface LinkWarning {
  path: string
  target: string
}

export interface SkillRow {
  folderName: string
  name: string | null
  description: string | null
  status: 'missing' | 'identical' | 'different' | 'installed_only' | 'invalid_source' | 'error' | 'ambiguous'
  sourcePath: string | null
  destinationPath: string | null
  warnings: string[]
  error: string | null
  differences: Difference[]
  linkWarnings: LinkWarning[]
  eligibleActions: OperationAction[]
}

export interface ScanProgress {
  stage: 'discover_source' | 'source' | 'discover_destination' | 'destination' | 'compare'
  completed: number
  total: number | null
  reusedSource: boolean
  harness?: string
}

export interface OverviewRow {
  identity: string
  folderName: string
  name: string | null
  description: string | null
  status: SkillRow['status']
}

export interface OverviewHarness {
  harness: Harness
  destinationPath: string | null
  available: boolean
  error: string | null
  counts: Record<string, number>
  rows: OverviewRow[]
}

export interface OverviewResponse {
  sourcePath: string | null
  generatedAt: number
  harnesses: OverviewHarness[]
}

export interface ScanResponse {
  revision: string
  harness: Harness
  sourcePath: string | null
  destinationPath: string
  skills: SkillRow[]
  warnings: string[]
}

export interface PreparedSkill {
  folderName: string
  linkWarnings: LinkWarning[]
  warnings: string[]
}

export interface PrepareResponse {
  harness: Harness
  action: OperationAction
  token: string
  eligible: PreparedSkill[]
  skipped: string[]
  destinationPath: string
  warnings: string[]
}

export interface UpdatesResponse {
  plans: PrepareResponse[]
  problems: string[]
}

export interface OperationEvent {
  kind: 'progress' | 'result' | 'finished'
  folderName: string | null
  completed: number
  total: number
  success: boolean | null
  message: string | null
  // Set by the interface when one confirmation covers several harnesses.
  harness?: Harness
}

export interface UpdateInfo {
  version: string
  currentVersion: string
  notes: string | null
}

export interface RulesFile {
  harness: Harness
  path: string | null
  defaultPath: string | null
  resolvedPath: string | null
  exists: boolean
  content: string
  crlf: boolean
  revision: string
  warnings: string[]
  error: string | null
}

export interface RulesTarget {
  harness: Harness
  resolvedPath: string
  revision: string
}

export interface RulesResult {
  harnesses: Harness[]
  path: string
  outcome: 'created' | 'replaced' | 'identical' | 'failed'
  message: string | null
}

export type UpdateProgress = { stage: 'downloading'; percent: number | null } | { stage: 'installing' }

export const checkForUpdate = () => invoke<UpdateInfo | null>('check_for_update')
export const installUpdate = (version: string, onProgress: (event: UpdateProgress) => void) => {
  const channel = new Channel<UpdateProgress>()
  channel.onmessage = onProgress
  return invoke<void>('install_update', { version, onProgress: channel })
}
export const loadSettings = () => invoke<SettingsResponse>('load_settings')
export const saveSettings = (settings: Settings) => invoke<void>('save_settings', { settings })
export const loadRules = () => invoke<RulesFile[]>('load_rules')
export const saveRules = (content: string, targets: RulesTarget[]) => invoke<RulesResult[]>('save_rules', { content, targets })
export const openHarnessFolder = (harness: Harness) => invoke<void>('open_harness_folder', { harness })
export const openSourceFolder = () => invoke<void>('open_source_folder')
export const pullSource = () => invoke<string>('pull_source')
export const scanSkills = (harness: Harness, reuseSource = false, onProgress?: (event: ScanProgress) => void) => {
  const channel = onProgress ? new Channel<ScanProgress>() : undefined
  if (channel && onProgress) channel.onmessage = onProgress
  return invoke<ScanResponse>('scan_skills', { harness, reuseSource, onProgress: channel ?? null })
}
export const scanOverview = (onProgress: (event: ScanProgress) => void) => {
  const channel = new Channel<ScanProgress>()
  channel.onmessage = onProgress
  return invoke<OverviewResponse>('scan_overview', { onProgress: channel })
}
export const prepareOperation = (action: OperationAction, harness: Harness, revision: string, selected: string[]) =>
  invoke<PrepareResponse>('prepare_operation', { action, harness, revision, selected })
export const prepareUpdates = (onProgress: (event: ScanProgress) => void) => {
  const channel = new Channel<ScanProgress>()
  channel.onmessage = onProgress
  return invoke<UpdatesResponse>('prepare_updates', { onProgress: channel })
}
export const executeOperation = (
  token: string,
  acknowledgeLinks: boolean,
  onEvent: (event: OperationEvent) => void,
) => {
  const channel = new Channel<OperationEvent>()
  channel.onmessage = onEvent
  return invoke<void>('execute_operation', { token, acknowledgeLinks, onEvent: channel })
}
