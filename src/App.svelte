<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { open } from '@tauri-apps/plugin-dialog'
  import TopBar from './components/TopBar.svelte'
  import SourceToolbar from './components/SourceToolbar.svelte'
  import NoticeRegion from './components/NoticeRegion.svelte'
  import HarnessNavigation from './components/HarnessNavigation.svelte'
  import DestinationBar from './components/DestinationBar.svelte'
  import SkillList from './components/SkillList.svelte'
  import DetailsPane from './components/DetailsPane.svelte'
  import PathDialog from './components/PathDialog.svelte'
  import AddHarnessDialog from './components/AddHarnessDialog.svelte'
  import ManageHarnessDialog from './components/ManageHarnessDialog.svelte'
  import OperationDialog from './components/OperationDialog.svelte'
  import OverviewMatrix from './components/OverviewMatrix.svelte'
  import RulesView from './components/RulesView.svelte'
  import RulesFileDialog from './components/RulesFileDialog.svelte'
  import RulesCopyDialog from './components/RulesCopyDialog.svelte'
  import UpdateDialog from './components/UpdateDialog.svelte'
  import {
    loadSettings,
    saveSettings,
    openHarnessFolder,
    openSourceFolder,
    pullSource,
    scanSkills,
    scanOverview,
    prepareOperation,
    prepareUpdates,
    executeOperation,
    loadRules,
    saveRules,
    checkForUpdate,
    installUpdate,
    type OperationAction,
    type Harness,
    type HarnessDescriptor,
    type OverviewResponse,
    type OperationEvent,
    type PrepareResponse,
    type RulesFile,
    type RulesResult,
    type RulesTarget,
    type ScanResponse,
    type ScanProgress,
    type Settings,
    type SkillRow,
    type UpdateInfo,
    type UpdateProgress,
  } from './api'

  let harnesses: HarnessDescriptor[] = []
  let update: UpdateInfo | null = null
  let updateDialog: HTMLDialogElement
  let updateChecking = false
  let updateInstalling = false
  let updateProgress: UpdateProgress | null = null
  let updateError = ''
  let settings: Settings = { source: null, destinations: {}, custom_harnesses: {}, rules_files: {}, theme: 'dark', check_updates: true }
  let settingsFile = ''
  let sourceVersioned = false
  let busyLabel = ''
  let settingsError = ''
  let loadError = ''
  let dialogError = ''
  let stale = false
  let scan: ScanResponse | null = null
  let activeHarness: Harness | null = null
  let search = ''
  let statusFilter = 'all'
  let focusedFolder = ''
  let loading = false
  let saving = false
  let operationPreparing = false
  let operationRunning = false
  let operationError = ''
  let operationEvents: OperationEvent[] = []
  let latestOperationProgress: OperationEvent | null = null
  let operationStarted = false
  let operationSequence = 0
  let scanProgress: ScanProgress | null = null
  let overview: OverviewResponse | null = null
  let overviewOutdated = false
  let overviewRunning = false
  let showOverview = false
  let showRules = false
  let rules: RulesFile[] = []
  // A draft remembers the revision it started from, so an outside change is never overwritten.
  let drafts: Record<Harness, { text: string; revision: string }> = {}
  let rulesError = ''
  let rulesSelected: string[] = []
  let rulesResults: RulesResult[] | null = null
  let rulesFolder = ''
  let rulesName = ''
  let rulesFileDialog: HTMLDialogElement
  let rulesCopyDialog: HTMLDialogElement
  let copyStatus = ''
  let copySequence = 0
  const stageLabels = { discover_source: 'Discovering source skills', source: 'Reading source skills', discover_destination: 'Discovering destination skills', destination: 'Reading destination skills', compare: 'Comparing skills' }

  async function copyPath(path: string | null | undefined, label: string) {
    if (!path) return
    const sequence = ++copySequence
    copyStatus = ''
    try {
      await navigator.clipboard.writeText(path)
      if (sequence === copySequence) copyStatus = `${label} copied.`
    } catch {
      if (sequence === copySequence) copyStatus = `Could not copy ${label.toLowerCase()}. Clipboard access is unavailable.`
    }
  }

  function acceptScanProgress(sequence: number, event: ScanProgress) {
    if (sequence === scanSequence && loading) scanProgress = event
  }
  let preparedPlans: PrepareResponse[] = []
  let preparedProblems: string[] = []
  // null clears the whole selection after the operation.
  let preparedFolders: string[] | null = null
  let acknowledgeLinks = false
  let installDialog: HTMLDialogElement
  let addDialog: HTMLDialogElement
  let manageDialog: HTMLDialogElement
  let pathDialog: HTMLDialogElement
  let pathKind: 'source' | 'destination' = 'source'
  let pathValue = ''
  let addName = ''
  let addDestination = ''
  let renameValue = ''
  let confirmRemoving = false
  let scanSequence = 0
  let wideNavigation = window.matchMedia('(min-width: 1101px)').matches
  let harnessNavigation: HTMLElement
  let searchInput: HTMLInputElement
  let overviewSearchInput: HTMLInputElement
  const statuses = ['all', 'missing', 'different', 'identical', 'installed_only', 'invalid_source', 'ambiguous', 'error']
  $: statusCounts = countStatuses(scan?.skills ?? [])
  $: visibleNames = new Set(filteredSkills.map((skill) => skill.folderName))
  $: hiddenSelectedCount = activeSelections.filter((name) => !visibleNames.has(name)).length
  $: allFilteredSelected = filteredSkills.every((skill) => selectedNames.has(skill.folderName))

  function countStatuses(rows: SkillRow[]) {
    const counts: Record<string, number> = { all: rows.length }
    for (const row of rows) counts[row.status] = (counts[row.status] ?? 0) + 1
    return counts
  }

  function changeSelection(mode: 'filtered' | 'all' | 'hidden' | 'visible') {
    if (!activeHarness || controlsDisabled || stale) return
    selections[activeHarness] = mode === 'all' ? [] : mode === 'hidden'
      ? activeSelections.filter((name) => visibleNames.has(name))
      : mode === 'visible'
        ? activeSelections.filter((name) => !visibleNames.has(name))
        : [...new Set([...activeSelections, ...visibleNames])]
  }

  onMount(() => {
    const media = window.matchMedia('(min-width: 1101px)')
    const change = async () => {
      const transferFocus = harnessNavigation?.contains(document.activeElement)
      wideNavigation = media.matches
      await tick()
      if (transferFocus) harnessNavigation?.querySelector<HTMLElement>('[aria-current="true"], select')?.focus()
    }
    const shortcut = (event: KeyboardEvent) => {
      const input = showOverview ? overviewSearchInput : searchInput
      if (!event.ctrlKey || event.key.toLowerCase() !== 'f' || !input?.isConnected || document.querySelector('dialog[open]')) return
      const target = event.target
      if (target instanceof HTMLElement && target !== input && target.closest('input, textarea, select, [contenteditable="true"]')) return
      event.preventDefault()
      input.focus()
      input.select()
    }
    media.addEventListener('change', change)
    window.addEventListener('keydown', shortcut)
    return () => {
      media.removeEventListener('change', change)
      window.removeEventListener('keydown', shortcut)
    }
  })

  let choosing = false
  let selections: Record<Harness, string[]> = {}

  $: rowsByFolder = new Map((scan?.skills ?? []).map((skill) => [skill.folderName, skill]))
  $: query = search.trim().toLocaleLowerCase()
  $: filteredSkills = (scan?.skills ?? []).filter((skill) => {
    const matchesSearch = !query || skill.folderName.toLocaleLowerCase().includes(query)
      || skill.name?.toLocaleLowerCase().includes(query)
      || skill.description?.toLocaleLowerCase().includes(query)
    return matchesSearch && (statusFilter === 'all' || skill.status === statusFilter)
  })
  $: focusedSkill = rowsByFolder.get(focusedFolder) ?? null
  $: activeSelections = activeHarness ? selections[activeHarness] ?? [] : []
  $: activeDescriptor = harnesses.find((item) => item.id === activeHarness)
  $: destinationPath = activeHarness ? scan?.destinationPath ?? settings.destinations[activeHarness] : undefined
  $: selectedCount = activeSelections.length
  $: selectedNames = new Set(activeSelections)
  $: actionCounts = countActions(activeSelections, rowsByFolder)
  $: installSelectedCount = actionCounts.install
  $: updateSelectedCount = actionCounts.update
  $: uninstallSelectedCount = actionCounts.uninstall

  $: rulesFile = rules.find((file) => file.harness === activeHarness)
  $: rulesDraft = activeHarness ? drafts[activeHarness] : undefined
  $: rulesText = rulesDraft?.text ?? rulesFile?.content ?? ''
  $: rulesDirty = !!rulesFile?.resolvedPath && !!rulesDraft && rulesText !== rulesFile.content
  $: rulesOutdated = rulesDirty && rulesDraft?.revision !== rulesFile?.revision

  function countActions(names: string[], rows: Map<string, SkillRow>) {
    const counts = { install: 0, update: 0, uninstall: 0 }
    for (const name of names) {
      for (const action of rows.get(name)?.eligibleActions ?? []) counts[action]++
    }
    return counts
  }
  $: controlsDisabled = loading || choosing || saving || operationPreparing || operationRunning || overviewRunning || updateInstalling || !!busyLabel

  function markOverviewOutdated() { if (overview) overviewOutdated = true }

  // A scan whose counts no longer match its overview column makes the overview outdated.
  function compareWithOverview(response: ScanResponse) {
    if (!overview) return
    const column = overview.harnesses.find((item) => item.harness === response.harness)
    const counts = countStatuses(response.skills)
    delete counts.all
    const same = column && !column.error && Object.keys({ ...counts, ...column.counts }).every((status) => (counts[status] ?? 0) === (column.counts[status] ?? 0))
    if (!same) overviewOutdated = true
  }

  async function runOverview() {
    if (controlsDisabled) return
    overviewRunning = true
    scanProgress = null
    loadError = ''
    try {
      overview = await scanOverview((event) => { if (overviewRunning) scanProgress = event })
      overviewOutdated = false
    } catch (error) {
      markOverviewOutdated()
      loadError = String(error)
    } finally {
      overviewRunning = false
      scanProgress = null
    }
  }

  async function toggleOverview() {
    if (controlsDisabled) return
    showOverview = !showOverview
    showRules = false
    if (showOverview && !overview) await runOverview()
  }

  async function readRules() {
    busyLabel = 'Reading rules'
    rulesError = ''
    try {
      rules = await loadRules()
    } catch (error) {
      rules = []
      rulesError = String(error)
    } finally {
      busyLabel = ''
    }
  }

  async function toggleRules() {
    if (controlsDisabled) return
    showRules = !showRules
    showOverview = false
    if (showRules) await readRules()
  }

  function editRules(text: string) {
    if (!activeHarness || !rulesFile) return
    if (text === rulesFile.content) delete drafts[activeHarness]
    else drafts[activeHarness] = { text, revision: drafts[activeHarness]?.revision ?? rulesFile.revision }
    drafts = drafts
  }

  async function reloadRules() {
    if (!activeHarness || controlsDisabled) return
    delete drafts[activeHarness]
    drafts = drafts
    await readRules()
  }

  async function writeRules(files: RulesFile[]) {
    const targets: RulesTarget[] = files.map((file) => ({
      harness: file.harness,
      resolvedPath: file.resolvedPath!,
      revision: file.harness === activeHarness && rulesDraft ? rulesDraft.revision : file.revision,
    }))
    busyLabel = 'Saving rules'
    try {
      const results = await saveRules(rulesText, targets)
      for (const result of results) {
        if (result.outcome !== 'failed' && result.harnesses.includes(activeHarness!)) delete drafts[activeHarness!]
      }
      drafts = drafts
      await readRules()
      return results
    } finally {
      busyLabel = ''
    }
  }

  async function saveActiveRules() {
    if (!rulesFile || !rulesDirty || controlsDisabled) return
    rulesError = ''
    try {
      const [result] = await writeRules([rulesFile])
      // Reading the rules again clears the error, so report this one last.
      if (result.message) rulesError = result.message
      else copyStatus = `Rules of ${labelFor(activeHarness!)} saved.`
    } catch (error) {
      rulesError = String(error)
    }
  }

  async function openRulesCopy() {
    if (controlsDisabled) return
    await readRules()
    if (rulesError || !rulesFile?.resolvedPath) return
    dialogError = ''
    rulesSelected = []
    rulesResults = null
    rulesCopyDialog.showModal()
  }

  async function runRulesCopy() {
    if (controlsDisabled) return
    dialogError = ''
    try {
      rulesResults = await writeRules(rules.filter((file) => file.resolvedPath && rulesSelected.includes(file.resolvedPath)))
    } catch (error) {
      dialogError = String(error)
    }
  }

  function openRulesFile() {
    if (controlsDisabled || !rulesFile) return
    const path = rulesFile.path ?? ''
    const end = isWindowsPath(path) ? Math.max(path.lastIndexOf('\\'), path.lastIndexOf('/')) : path.lastIndexOf('/')
    rulesFolder = path.slice(0, end + 1)
    rulesName = path.slice(end + 1) || 'AGENTS.md'
    dialogError = ''
    rulesFileDialog.showModal()
  }

  const isWindowsPath = (path: string) => /^([A-Za-z]:|\\\\)/.test(path)

  async function chooseRulesFolder() {
    if (controlsDisabled) return
    choosing = true
    try {
      const selected = await open({ directory: true, multiple: false, title: 'Choose rules folder' })
      if (typeof selected === 'string') rulesFolder = selected
    } catch (error) { dialogError = String(error) }
    finally { choosing = false }
  }

  async function saveRulesFile(useDefault: boolean) {
    if (!activeHarness || controlsDisabled) return
    const folder = rulesFolder.trim()
    const separator = isWindowsPath(folder) ? '\\' : '/'
    const path = `${folder}${/[\\/]$/.test(folder) ? '' : separator}${rulesName.trim()}`
    const rules_files = { ...settings.rules_files }
    if (useDefault || path === rulesFile?.defaultPath) delete rules_files[activeHarness]
    else rules_files[activeHarness] = path
    saving = true
    dialogError = ''
    try {
      const next = { ...settings, rules_files }
      await saveSettings(next)
      settings = next
      rulesFileDialog.close()
      await readRules()
    } catch (error) {
      dialogError = String(error)
    } finally {
      saving = false
    }
  }

  async function openFromOverview(harness: Harness, folder: string) {
    if (controlsDisabled) return
    showOverview = false
    if (harness === activeHarness) {
      search = ''
      statusFilter = 'all'
      await refresh()
    } else await switchHarness(harness, false)
    if (activeHarness !== harness || !scan) return
    if (scan.skills.some((skill) => skill.folderName === folder)) {
      focusedFolder = folder
      await tick()
      ;[...document.querySelectorAll<HTMLElement>('.skill-summary')].find((element) => element.dataset.folder === folder)?.focus()
    } else copyStatus = `${folder} is no longer listed under that name in ${labelFor(harness)}.`
  }
  $: document.documentElement.dataset.theme = settings.theme

  onMount(async () => {
    try {
      await refresh(false, true)
    } catch (error) {
      loadError = String(error)
    }
    if (settings.check_updates && !settingsError) {
      try {
        update = await checkForUpdate()
      } catch {
        // Automatic checks stay quiet; "Check for updates" reports the reason.
      }
    }
  })

  async function openUpdates(check: boolean) {
    updateError = ''
    updateProgress = null
    updateDialog.showModal()
    if (!check || updateChecking) return
    updateChecking = true
    try {
      update = await checkForUpdate()
    } catch (error) {
      updateError = String(error)
    } finally {
      updateChecking = false
    }
  }

  async function runUpdate() {
    if (!update || updateInstalling) return
    updateInstalling = true
    updateError = ''
    updateProgress = null
    try {
      await installUpdate(update.version, (event) => { updateProgress = event })
    } catch (error) {
      updateError = String(error)
    } finally {
      updateInstalling = false
    }
  }

  async function setAutomaticUpdates(enabled: boolean) {
    if (controlsDisabled) return
    saving = true
    updateError = ''
    const next: Settings = { ...settings, check_updates: enabled }
    try {
      await saveSettings(next)
      settings = next
    } catch (error) {
      updateError = String(error)
    } finally {
      saving = false
    }
  }

  async function refresh(reuseSource = false, reloadRegistry = false) {
    if (loading || operationRunning || operationPreparing || overviewRunning) return
    const sequence = ++scanSequence
    loading = true
    scanProgress = null
    loadError = ''
    try {
      const previousHarness = activeHarness
      if (reloadRegistry) applySettingsResponse(await loadSettings())
      const harness = activeHarness
      if (!harness) {
        scan = null
        stale = false
        focusedFolder = ''
        selections = {}
        return
      }
      const response = await scanSkills(harness, previousHarness === harness && reuseSource, (event) => acceptScanProgress(sequence, event))
      if (sequence !== scanSequence) return
      scan = response
      stale = false
      compareWithOverview(response)
      selections[harness] = selectionsFor(harness).filter((name) => response.skills.some((skill) => skill.folderName === name))
      if (!response.skills.some((skill) => skill.folderName === focusedFolder)) {
        focusedFolder = response.skills[0]?.folderName ?? ''
      }
    } catch (error) {
      if (sequence === scanSequence) {
        scan = null
        stale = false
        loadError = String(error)
      }
    } finally {
      if (sequence === scanSequence) { loading = false; scanProgress = null }
    }
  }

  function applySettingsResponse(response: Awaited<ReturnType<typeof loadSettings>>, preferred: Harness | null = activeHarness) {
    settings = response.settings
    settingsFile = response.settingsFile
    sourceVersioned = response.sourceVersioned
    settingsError = response.error ?? ''
    harnesses = response.harnesses.filter((harness) => harness.visible)
    for (const descriptor of response.harnesses) {
      if (!descriptor.visible) selections[descriptor.id] = []
    }
    const previous = activeHarness
    activeHarness = preferred && harnesses.some((harness) => harness.id === preferred)
      ? preferred
      : harnesses.some((harness) => harness.id === previous) ? previous : harnesses[0]?.id ?? null
    if (!activeHarness) {
      scan = null
      stale = false
      focusedFolder = ''
      selections = {}
    } else if (previous !== activeHarness) {
      scan = null
      stale = false
      focusedFolder = ''
      if (previous && !harnesses.some((harness) => harness.id === previous)) selections[previous] = []
    }
  }

  function selectionsFor(harness: Harness) { return selections[harness] ?? [] }

  function enterPath(kind: 'source' | 'destination') {
    if (controlsDisabled || (kind === 'destination' && !activeHarness)) return
    pathKind = kind
    pathValue = (kind === 'source' ? settings.source : settings.destinations[activeHarness!]) ?? ''
    dialogError = ''
    pathDialog.showModal()
  }

  async function savePath(event: SubmitEvent) {
    event.preventDefault()
    if (controlsDisabled || !pathValue.trim()) return
    const path = pathValue.trim()
    const next = pathKind === 'source'
      ? { ...settings, source: path }
      : { ...settings, destinations: { ...settings.destinations, [activeHarness!]: path } }
    if (await persist(next, pathKind, true)) pathDialog.close()
  }

  async function chooseSource() {
    if (controlsDisabled) return
    choosing = true
    loadError = ''
    try {
      const selected = await open({ directory: true, multiple: false, title: 'Choose skill source folder' })
      if (typeof selected === 'string') await persist({ ...settings, source: selected }, 'source')
    } catch (error) {
      loadError = String(error)
    } finally {
      choosing = false
    }
  }

  async function chooseDestination() {
    if (!activeHarness || controlsDisabled) return
    choosing = true
    loadError = ''
    try {
      const selected = await open({ directory: true, multiple: false, title: `Choose ${labelFor(activeHarness)} destination` })
      if (typeof selected === 'string') await persist({ ...settings, destinations: { ...settings.destinations, [activeHarness]: selected } }, 'destination')
    } catch (error) {
      loadError = String(error)
    } finally {
      choosing = false
    }
  }

  async function openSource() {
    if (!settings.source || controlsDisabled) return
    loadError = ''
    try {
      await openSourceFolder()
    } catch (error) {
      loadError = String(error)
    }
  }

  async function pullLibrary() {
    if (!settings.source || controlsDisabled) return
    busyLabel = 'Pulling skill library changes'
    loadError = ''
    copyStatus = ''
    try {
      const message = await pullSource()
      markOverviewOutdated()
      await refresh()
      copyStatus = message
    } catch (error) {
      loadError = String(error)
    } finally {
      busyLabel = ''
    }
  }

  async function updateInstalled() {
    if (!settings.source || controlsDisabled) return
    busyLabel = 'Checking installed skills'
    scanProgress = null
    loadError = ''
    copyStatus = ''
    try {
      const { plans, problems } = await prepareUpdates((event) => { if (busyLabel) scanProgress = event })
      if (plans.length) showOperation(plans, problems, [])
      else if (problems.length) loadError = `No skills can be updated. ${problems.join(' ')}`
      else copyStatus = 'All installed skills match the skill library.'
    } catch (error) {
      loadError = String(error)
    } finally {
      busyLabel = ''
      scanProgress = null
    }
  }

  async function openDestination() {
    if (!activeHarness || controlsDisabled) return
    loadError = ''
    try {
      await openHarnessFolder(activeHarness)
    } catch (error) {
      loadError = String(error)
    }
  }

  async function persist(next: Settings, changed: 'source' | 'destination', fromDialog = false) {
    if (saving || operationPreparing || operationRunning) return
    saving = true
    loadError = ''
    dialogError = ''
    try {
      const previousHarness = activeHarness
      try {
        await saveSettings(next)
        applySettingsResponse(await loadSettings())
      } catch (error) {
        if (!fromDialog) throw error
        dialogError = String(error)
        return false
      }
      settingsError = ''
      markOverviewOutdated()
      if (changed === 'source') selections = {}
      else if (changed === 'destination' && previousHarness) selections[previousHarness] = []
      focusedFolder = ''
      await refresh()
      return true
    } catch (error) {
      loadError = String(error)
      return false
    } finally {
      saving = false
    }
  }

  function openAddDialog() {
    if (controlsDisabled) return
    dialogError = ''
    addName = ''
    addDestination = ''
    addDialog.showModal()
  }

  async function chooseCustomFolder() {
    if (controlsDisabled) return
    choosing = true
    try {
      const selected = await open({ directory: true, multiple: false, title: 'Choose custom harness skills folder' })
      if (typeof selected === 'string') addDestination = selected
    } catch (error) { dialogError = String(error) }
    finally { choosing = false }
  }

  async function addHarness() {
    const name = addName.trim()
    if (!name || !addDestination || controlsDisabled) return
    const id = `custom-${crypto.randomUUID()}`
    await saveRegistry({
      ...settings,
      destinations: { ...settings.destinations, [id]: addDestination },
      custom_harnesses: { ...settings.custom_harnesses, [id]: name },
    }, id, addDialog)
  }

  function openManageDialog() {
    if (!activeDescriptor || activeDescriptor.builtIn || controlsDisabled) return
    dialogError = ''
    renameValue = activeDescriptor.label
    confirmRemoving = false
    manageDialog.showModal()
  }

  async function renameHarness() {
    if (!activeHarness || !renameValue.trim() || controlsDisabled) return
    await saveRegistry({ ...settings, custom_harnesses: { ...settings.custom_harnesses, [activeHarness]: renameValue.trim() } }, activeHarness, manageDialog)
  }

  async function removeHarness() {
    if (!activeHarness || !confirmRemoving || controlsDisabled) return
    const removed = activeHarness
    const destinations = { ...settings.destinations }
    const custom_harnesses = { ...settings.custom_harnesses }
    delete destinations[removed]
    delete custom_harnesses[removed]
    const rules_files = { ...settings.rules_files }
    delete rules_files[removed]
    delete drafts[removed]
    await saveRegistry({ ...settings, destinations, custom_harnesses, rules_files }, null, manageDialog, removed)
  }

  async function saveRegistry(next: Settings, preferred: Harness | null, dialog: HTMLDialogElement, removed: Harness | null = null) {
    if (saving || operationPreparing || operationRunning) return
    saving = true
    loadError = ''
    dialogError = ''
    try {
      try {
        await saveSettings(next)
        const response = await loadSettings()
        if (response.error) throw new Error(response.error)
        applySettingsResponse(response, preferred)
      } catch (error) {
        dialogError = String(error)
        return
      }
      if (removed) selections[removed] = []
      markOverviewOutdated()
      dialog.close()
      confirmRemoving = false
      focusedFolder = ''
      search = ''
      statusFilter = 'all'
      await refresh()
      if (showRules) await readRules()
    } finally { saving = false }
  }

  async function switchHarness(harness: Harness, reuseSource = true) {
    if (harness === activeHarness || controlsDisabled || !harnesses.some((item) => item.id === harness)) return
    activeHarness = harness
    search = ''
    statusFilter = 'all'
    focusedFolder = ''
    scan = null
    stale = false
    await refresh(reuseSource)
  }

  function toggleSelection(skill: SkillRow) {
    if (!activeHarness || controlsDisabled || stale) return
    const selected = new Set(selectionsFor(activeHarness))
    if (selected.has(skill.folderName)) selected.delete(skill.folderName)
    else selected.add(skill.folderName)
    selections[activeHarness] = [...selected]
  }

  async function toggleTheme() {
    if (controlsDisabled) return
    saving = true
    loadError = ''
    const next: Settings = { ...settings, theme: settings.theme === 'dark' ? 'light' : 'dark' }
    try {
      await saveSettings(next)
      settings = next
    } catch (error) {
      loadError = String(error)
    } finally {
      saving = false
    }
  }

  function labelFor(harness: Harness) {
    return harnesses.find((item) => item.id === harness)?.label ?? harness
  }

  function prepareAction(action: OperationAction) {
    const eligibleCount = action === 'install' ? installSelectedCount : action === 'update' ? updateSelectedCount : uninstallSelectedCount
    if (activeHarness && eligibleCount) return prepare(action, selectionsFor(activeHarness), null)
  }

  function prepareFocused(action: OperationAction) {
    if (focusedSkill?.eligibleActions.includes(action)) return prepare(action, [focusedSkill.folderName], [focusedSkill.folderName])
  }

  async function prepare(action: OperationAction, selected: string[], folders: string[] | null) {
    if (!activeHarness || !scan || stale || loading || controlsDisabled) return
    operationPreparing = true
    operationError = ''
    try {
      showOperation([await prepareOperation(action, activeHarness, scan.revision, selected)], [], folders)
    } catch (error) {
      loadError = String(error)
    } finally {
      operationPreparing = false
    }
  }

  function showOperation(plans: PrepareResponse[], problems: string[], folders: string[] | null) {
    preparedPlans = plans
    preparedProblems = problems
    preparedFolders = folders
    acknowledgeLinks = false
    operationSequence++
    operationError = ''
    operationEvents = []
    latestOperationProgress = null
    operationStarted = false
    installDialog.showModal()
  }

  async function runOperation() {
    if (!activeHarness || !preparedPlans.length || operationRunning) return
    if (preparedPlans.some((plan) => plan.eligible.some((skill) => skill.linkWarnings.length)) && !acknowledgeLinks) return
    operationRunning = true
    operationError = ''
    operationEvents = []
    latestOperationProgress = null
    operationStarted = true
    const sequence = ++operationSequence
    const several = preparedPlans.length > 1
    try {
      for (const plan of preparedPlans) {
        try {
          await executeOperation(plan.token, acknowledgeLinks, (event) => {
            if (sequence !== operationSequence) return
            if (several) event.harness = plan.harness
            operationEvents = [...operationEvents, event]
            if (event.kind === 'progress') latestOperationProgress = event
          })
        } catch (error) {
          // One harness failing must not hide or stop the others.
          operationError = [operationError, several ? `${labelFor(plan.harness)}: ${error}` : String(error)].filter(Boolean).join(' ')
        }
      }
      if (preparedFolders === null) {
        if (!operationError) selections[activeHarness] = []
      } else {
        const done = preparedFolders.filter((name) => operationEvents.some((event) => event.kind === 'result' && event.success === true && event.folderName === name))
        selections[activeHarness] = selectionsFor(activeHarness).filter((name) => !done.includes(name))
      }
    } finally {
      markOverviewOutdated()
      await refreshAfterOperation()
      operationRunning = false
    }
  }

  async function refreshAfterOperation() {
    if (!activeHarness) {
      scan = null
      stale = false
      return
    }
    const sequence = ++scanSequence
    loading = true
    scanProgress = null
    try {
      // The first install creates the destination, so its availability must be read again.
      harnesses = (await loadSettings()).harnesses.filter((harness) => harness.visible)
      const response = await scanSkills(activeHarness, false, (event) => acceptScanProgress(sequence, event))
      if (sequence === scanSequence) {
        scan = response
        stale = false
        compareWithOverview(response)
        focusedFolder = response.skills.some((skill) => skill.folderName === focusedFolder)
          ? focusedFolder
          : response.skills[0]?.folderName ?? ''
      }
    } catch (error) {
      if (sequence === scanSequence) {
        stale = scan !== null
        loadError = String(error)
      }
    } finally {
      if (sequence === scanSequence) { loading = false; scanProgress = null }
    }
  }

  function closeInstallDialog() {
    if (!operationRunning && installDialog?.open) installDialog.close()
    if (!operationRunning) preparedPlans = []
  }
  import Icon from './components/Icon.svelte'
</script>

<svelte:head>
  <title>AI Skill Manager</title>
  <meta name="description" content="Compare local skills across AI coding harnesses" />
</svelte:head>

<div class="app-shell">
  <TopBar theme={settings.theme} disabled={controlsDisabled} onToggleTheme={toggleTheme}>
    <SourceToolbar source={settings.source} disabled={controlsDisabled} onCopy={() => copyPath(settings.source, 'Source path')} onChoose={chooseSource} onEnterPath={() => enterPath('source')} onOpen={openSource} versioned={sourceVersioned} onPull={pullLibrary} onUpdateInstalled={updateInstalled} />
  </TopBar>

  <main id="main">
    <NoticeRegion {settingsError} {settingsFile} {stale} {loadError} />
    {#if update}
      <div class="notice notice-update" role="status"><span>Version {update.version} is available.</span><button class="button button-secondary" type="button" onclick={() => openUpdates(false)} disabled={controlsDisabled}>Review update</button></div>
    {/if}
    <p class="copy-status" role="status">{copyStatus}</p>
    {#if loading || overviewRunning || busyLabel}
      <div class="scan-progress" role="status" aria-live="polite">
        {#if !scanProgress || scanProgress.total === null}<span class="spinner" aria-hidden="true"></span>{/if}
        <span>{scanProgress?.harness ? `${scanProgress.harness}: ` : ''}{scanProgress ? stageLabels[scanProgress.stage] : busyLabel ? busyLabel : overviewRunning ? 'Starting overview' : 'Starting scan'}{scanProgress?.total !== null && scanProgress ? ` (${scanProgress.completed}/${scanProgress.total})` : '…'}{scanProgress?.reusedSource ? ' — cached source reused' : ''}</span>
      </div>
    {/if}
    <section class="workspace" aria-label="Harness comparison">
      {#if !activeHarness}
        <div class="no-harness-state">
          <span class="empty-icon"><Icon name="empty" size={20} /></span>
          <h2>No configured harnesses found</h2>
          <p>No built-in harness configuration was detected. Add a custom skills folder or refresh.</p>
          <div class="destination-actions"><button class="button button-primary" type="button" onclick={openAddDialog} disabled={controlsDisabled}><Icon name="plus" /> Add harness</button><button class="button button-secondary" type="button" onclick={() => refresh(false, true)} disabled={controlsDisabled}>Refresh</button></div>
        </div>
      {:else}
      {#if wideNavigation}<HarnessNavigation {harnesses} {activeHarness} {overview} outdated={overviewOutdated} wide={true} disabled={controlsDisabled} bind:element={harnessNavigation} onSwitch={switchHarness} onAdd={openAddDialog} />{/if}
      <div class="workspace-content">
      <DestinationBar path={destinationPath} descriptor={activeDescriptor} warnings={scan?.warnings ?? []} disabled={controlsDisabled} onCopy={() => copyPath(destinationPath, 'Destination path')} onChoose={chooseDestination} onEnterPath={() => enterPath('destination')} onManage={openManageDialog} onOpen={openDestination} overviewShown={showOverview} onOverview={toggleOverview} rulesShown={showRules} onRules={toggleRules}>
        {#if !wideNavigation}<HarnessNavigation {harnesses} {activeHarness} {overview} outdated={overviewOutdated} wide={false} disabled={controlsDisabled} bind:element={harnessNavigation} onSwitch={switchHarness} onAdd={openAddDialog} />{/if}
      </DestinationBar>
      {#if showOverview}
        <OverviewMatrix {overview} {harnesses} {statuses} bind:searchInput={overviewSearchInput} outdated={overviewOutdated} running={overviewRunning} disabled={controlsDisabled} onRefresh={runOverview} onOpen={openFromOverview} />
      {:else if showRules}
        {#key activeHarness}<RulesView file={rulesFile} label={labelFor(activeHarness)} text={rulesText} dirty={rulesDirty} outdated={rulesOutdated} error={rulesError} disabled={controlsDisabled} onInput={editRules} onSave={saveActiveRules} onCopyTo={openRulesCopy} onReload={reloadRules} onChooseFile={openRulesFile} />{/key}
      {:else}
      <div id="comparison-panel" class="comparison-panel" aria-label="Skills comparison">
        <SkillList {filteredSkills} {statuses} {statusCounts} bind:search bind:statusFilter bind:focusedFolder bind:searchInput {selectedNames} {selectedCount} {hiddenSelectedCount} {allFilteredSelected} {installSelectedCount} {updateSelectedCount} {uninstallSelectedCount} {stale} {loading} {controlsDisabled} hasScan={!!scan} needsSource={!settings.source && !(scan?.skills.length)} harnessLabel={labelFor(activeHarness)} onPrepare={prepareAction} onRefresh={() => refresh(false, true)} onChangeSelection={changeSelection} onToggle={toggleSelection} />
        <DetailsPane skill={focusedSkill} disabled={controlsDisabled || stale} onAction={prepareFocused} onCopy={(path) => copyPath(path, 'Difference path')} />
      </div>
      {/if}
      </div>
      {/if}
    </section>
    <footer><span>Files and scripts stay on this device</span><button class="footer-button" type="button" onclick={() => openUpdates(true)} disabled={controlsDisabled}>Check for updates</button></footer>
  </main>

  <PathDialog bind:dialog={pathDialog} kind={pathKind} bind:value={pathValue} bind:error={dialogError} {saving} disabled={controlsDisabled} onSave={savePath} />
  <AddHarnessDialog bind:dialog={addDialog} bind:name={addName} bind:destination={addDestination} bind:error={dialogError} busy={saving || choosing} disabled={controlsDisabled} onChooseFolder={chooseCustomFolder} onAdd={addHarness} />
  <ManageHarnessDialog bind:dialog={manageDialog} label={activeDescriptor?.label} bind:name={renameValue} bind:confirmRemoving bind:error={dialogError} {saving} disabled={controlsDisabled} onRename={renameHarness} onRemove={removeHarness} />
  <OperationDialog bind:dialog={installDialog} bind:plans={preparedPlans} problems={preparedProblems} {labelFor} {activeHarness} bind:acknowledgeLinks events={operationEvents} latestProgress={latestOperationProgress} started={operationStarted} running={operationRunning} error={operationError} onRun={runOperation} onClose={closeInstallDialog} />
  <RulesFileDialog bind:dialog={rulesFileDialog} label={activeHarness ? labelFor(activeHarness) : ''} bind:folder={rulesFolder} bind:name={rulesName} defaultPath={rulesFile?.defaultPath ?? null} bind:error={dialogError} busy={saving || choosing} disabled={controlsDisabled} onChooseFolder={chooseRulesFolder} onUseDefault={() => saveRulesFile(true)} onSave={() => saveRulesFile(false)} />
  <RulesCopyDialog bind:dialog={rulesCopyDialog} files={rules} label={activeHarness ? labelFor(activeHarness) : ''} {labelFor} text={rulesText} dirty={rulesDirty} bind:selected={rulesSelected} results={rulesResults} error={dialogError} running={!!busyLabel} disabled={controlsDisabled} onRun={runRulesCopy} />
  <UpdateDialog bind:dialog={updateDialog} {update} checking={updateChecking} installing={updateInstalling} progress={updateProgress} error={updateError} automatic={settings.check_updates} disabled={controlsDisabled} onInstall={runUpdate} onAutomatic={setAutomaticUpdates} />
</div>
