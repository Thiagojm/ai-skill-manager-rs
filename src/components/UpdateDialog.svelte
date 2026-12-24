<script lang="ts">
  import type { UpdateInfo, UpdateProgress } from '../api'

  export let dialog: HTMLDialogElement
  export let update: UpdateInfo | null
  export let checking: boolean
  export let installing: boolean
  export let progress: UpdateProgress | null
  export let error: string
  export let automatic: boolean
  export let disabled: boolean
  export let onInstall: () => void
  export let onAutomatic: (enabled: boolean) => Promise<void>

  async function changeAutomatic(input: HTMLInputElement) {
    await onAutomatic(input.checked)
    input.checked = automatic // Show the saved value again if saving failed.
  }
</script>

<dialog bind:this={dialog} class="operation-dialog" aria-labelledby="update-title" oncancel={(event) => { if (installing) event.preventDefault() }}>
  <div class="dialog-heading"><span class="eyebrow">Application update</span>
    <h2 id="update-title">{checking ? 'Checking for updates…' : update ? `Install version ${update.version}?` : error ? 'Updates are unavailable' : 'You have the latest version'}</h2>
    {#if update && !checking}<p>You have version {update.currentVersion}. The app downloads the new version from GitHub, checks its signature, installs it and restarts. Your skills and settings are kept. The Ubuntu package asks for your administrator password; a Linux copy in your home folder does not.</p>{/if}
  </div>
  {#if update?.notes && !checking}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex (Scrollable notes need keyboard focus.) -->
    <pre class="update-notes" role="region" aria-label="Release notes" tabindex="0">{update.notes}</pre>
  {/if}
  {#if error}<p class="dialog-error" role="alert">{error}</p>{/if}
  <label class="update-automatic"><input type="checkbox" checked={automatic} {disabled} onchange={(event) => changeAutomatic(event.currentTarget)} /> Check GitHub for updates when the app starts</label>
  <div class="dialog-actions">
    {#if installing}
      <span class="operation-progress" role="status">{progress?.stage === 'installing' ? 'Installing' : 'Downloading'}{progress?.stage === 'downloading' && progress.percent !== null ? ` ${progress.percent}%` : '…'}</span>
    {/if}
    <button class="button button-secondary" type="button" onclick={() => dialog.close()} disabled={installing}>{update ? 'Not now' : 'Close'}</button>
    {#if update && !checking}<button class="button button-primary" type="button" onclick={onInstall} {disabled}>Download and install</button>{/if}
  </div>
</dialog>
