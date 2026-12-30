<script lang="ts">
  import type { RulesFile } from '../api'
  import { rulesSizeWarning } from '../format'
  import Icon from './Icon.svelte'

  export let file: RulesFile | undefined
  export let label: string
  export let text: string
  export let dirty: boolean
  export let outdated: boolean
  export let error: string
  export let disabled: boolean
  export let onInput: (text: string) => void
  export let onSave: () => void
  export let onCopyTo: () => void
  export let onReload: () => void
  export let onChooseFile: () => void

  let confirmReload = false
  $: if (!dirty) confirmReload = false
  $: linked = file?.path && file.resolvedPath && file.path.toLowerCase().replaceAll('\\', '/') !== file.resolvedPath.toLowerCase().replaceAll('\\', '/')
  $: state = !file ? '' : dirty ? 'Unsaved' : !file.exists ? 'Not created yet' : file.content ? 'Saved' : 'Empty'
  $: warnings = file ? [...file.warnings, ...rulesSizeWarning(file, text)] : []
</script>

<div class="rules-pane" role="region" aria-label="Global rules of {label}">
  <div class="rules-toolbar">
    <div class="rules-file">
      <h2>Global rules</h2>
      {#if file?.path}<code title={file.path}>{file.path}</code>{/if}
      {#if file?.resolvedPath}<span class="status" class:status-different={dirty} role="status">{state}</span>{/if}
    </div>
    <div class="rules-actions">
      {#if confirmReload}
        <span>Discard the unsaved text?</span>
        <button class="button button-secondary" type="button" onclick={() => confirmReload = false} {disabled}>Keep it</button>
        <button class="button button-danger" type="button" onclick={() => { confirmReload = false; onReload() }} {disabled}>Discard and reload</button>
      {:else}
        <button class="button button-quiet" type="button" onclick={onChooseFile} disabled={disabled || !file}>Rules file…</button>
        <button class="button button-quiet" type="button" onclick={() => { if (dirty) confirmReload = true; else onReload() }} {disabled}>Reload</button>
        <button class="button button-secondary" type="button" onclick={onCopyTo} disabled={disabled || !file?.resolvedPath}>Copy to…</button>
        <button class="button button-secondary" type="button" onclick={onSave} disabled={disabled || !dirty}>Save</button>
      {/if}
    </div>
  </div>
  {#if error || file?.error || outdated || linked || warnings.length}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (Scrollable notices need keyboard focus.) -->
    <div class="notice-region" role="region" aria-label="Rules notices" tabindex="0">
      {#if error}<p class="notice notice-error" role="alert"><span class="notice-icon"><Icon name="alert" size={12} /></span>{error}</p>{/if}
      {#if file?.error}<p class="notice notice-error" role="alert"><span class="notice-icon"><Icon name="alert" size={12} /></span>{file.error}</p>{/if}
      {#if outdated}<p class="notice notice-info" role="status"><span class="notice-icon"><Icon name="info" size={12} /></span>The file changed after you started editing. Copy any text you want to keep, then reload.</p>{/if}
      {#if linked}<p class="notice notice-info"><span class="notice-icon"><Icon name="info" size={12} /></span>This path is a link. Saving replaces {file?.resolvedPath}.</p>{/if}
      {#each warnings as warning}<p class="notice notice-info"><span class="notice-icon"><Icon name="info" size={12} /></span>{warning}</p>{/each}
    </div>
  {/if}
  {#if file?.resolvedPath}
    <textarea class="rules-text" aria-label="Rules text for {label}" value={text} oninput={(event) => onInput(event.currentTarget.value)} spellcheck="false" {disabled} placeholder="Write or paste the rules {label} should follow in every project."></textarea>
  {:else if file && !file.path}
    <div class="empty-state"><h3>No rules file configured</h3><p>Choose the folder and file name where {label} reads its global rules.</p><button class="button button-primary rules-choose" type="button" onclick={onChooseFile} {disabled}>Rules file…</button></div>
  {:else}
    <div class="empty-state"><p>{file ? 'Fix the problem above, or choose another rules file.' : 'Reload to read the rules.'}</p></div>
  {/if}
</div>
