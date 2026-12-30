<script lang="ts">
  import type { RulesFile, RulesResult } from '../api'
  import { rulesSizeWarning } from '../format'

  export let dialog: HTMLDialogElement
  export let files: RulesFile[]
  export let label: string
  export let labelFor: (harness: string) => string
  export let text: string
  export let dirty: boolean
  export let selected: string[]
  export let results: RulesResult[] | null
  export let error: string
  export let running: boolean
  export let disabled: boolean
  export let onRun: () => void

  const outcomes = { created: 'Created', replaced: 'Replaced', identical: 'Already identical', failed: 'Failed' }

  $: rows = group(files)
  $: leftOut = files.filter((file) => !file.resolvedPath)
  $: allSelected = rows.length > 0 && rows.every((row) => selected.includes(row.path))
  $: chosen = rows.filter((row) => selected.includes(row.path))
  // Copying can create the file that Grok Build CLI also loads.
  $: createsDouble = chosen.some((row) => !row.files[0].exists && row.files.some((file) => file.harness === 'claude'))
    && files.some((file) => file.harness === 'grok')

  function group(files: RulesFile[]) {
    const rows = new Map<string, RulesFile[]>()
    for (const file of files) if (file.resolvedPath) rows.set(file.resolvedPath, [...(rows.get(file.resolvedPath) ?? []), file])
    return [...rows].map(([path, files]) => ({ path, files }))
  }

  const names = (harnesses: string[]) => harnesses.map(labelFor).join(' and ')
</script>

<dialog bind:this={dialog} class="operation-dialog" aria-labelledby="rules-copy-title" oncancel={(event) => { if (running) event.preventDefault() }}>
  <div class="dialog-heading"><h2 id="rules-copy-title">Copy rules of {label}</h2><p>Each selected file is replaced entirely. The previous version goes to the system trash.</p></div>
  {#if results}
    <ul class="install-list rules-list" aria-label="Results">
      {#each results as result}
        <li><strong>{names(result.harnesses)}: {outcomes[result.outcome]}</strong><small>{result.path}</small>{#if result.message}<span class="dialog-error" role="alert">{result.message}</span>{/if}</li>
      {/each}
    </ul>
  {:else}
    {#if dirty}<p class="dialog-warning">The unsaved text in the editor will be copied. {label} itself changes only if you select it.</p>{/if}
    {#if !text}<p class="dialog-warning">The text is empty. The selected files will become empty.</p>{/if}
    <label class="rules-choice rules-all"><input type="checkbox" checked={allSelected} onchange={() => selected = allSelected ? [] : rows.map((row) => row.path)} {disabled} /><span>Select all</span></label>
    <ul class="install-list rules-list">
      {#each rows as row (row.path)}
        <li>
          <label class="rules-choice"><input type="checkbox" value={row.path} bind:group={selected} {disabled} /><span><strong>{names(row.files.map((file) => file.harness))}</strong> — {!row.files[0].exists ? 'Create' : row.files[0].content === text ? 'Already identical' : 'Replace'}</span></label>
          <small>{row.path}</small>
          {#each row.files.flatMap((file) => [...file.warnings, ...rulesSizeWarning(file, text)]) as warning}<small class="rules-warning">{warning}</small>{/each}
        </li>
      {/each}
    </ul>
    {#if createsDouble}<p class="dialog-warning">By default, Grok Build CLI also loads the Claude Code file this creates, so equal rules are read twice.</p>{/if}
    {#if leftOut.length}<div class="dialog-skipped"><strong>Left out</strong>{#each leftOut as file}<p>{labelFor(file.harness)}: {file.error ?? 'no rules file configured'}</p>{/each}</div>{/if}
  {/if}
  {#if error}<p class="dialog-error" role="alert">{error}</p>{/if}
  <div class="dialog-actions">
    <button class="button button-secondary" type="button" onclick={() => dialog.close()} disabled={running}>{results ? 'Close' : 'Cancel'}</button>
    {#if !results}<button class="button button-primary" type="button" onclick={onRun} disabled={disabled || !chosen.length}>{running ? 'Copying…' : `Copy to ${chosen.length} ${chosen.length === 1 ? 'file' : 'files'}`}</button>{/if}
  </div>
</dialog>
