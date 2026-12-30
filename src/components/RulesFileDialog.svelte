<script lang="ts">
  export let dialog: HTMLDialogElement
  export let label: string
  export let folder: string
  export let name: string
  export let defaultPath: string | null
  export let error: string
  export let busy: boolean
  export let disabled: boolean
  export let onChooseFolder: () => void
  export let onUseDefault: () => void
  export let onSave: () => void
</script>

<dialog bind:this={dialog} class="operation-dialog management-dialog" aria-labelledby="rules-file-title" oncancel={(event) => { if (busy) event.preventDefault() }} onclose={() => { error = '' }}>
  <form onsubmit={(event) => { event.preventDefault(); onSave() }}>
    <div class="dialog-heading"><h2 id="rules-file-title">Rules file of {label}</h2><p>The folder must exist. The file is created when you first save its rules.</p></div>
    <label class="management-field">Folder<input bind:value={folder} placeholder="Absolute path to an existing folder" autocomplete="off" {disabled} /></label>
    <button class="button button-secondary" type="button" onclick={onChooseFolder} {disabled}>Choose folder…</button>
    <label class="management-field">File name<input bind:value={name} autocomplete="off" {disabled} /></label>
    {#if error}<p class="dialog-error" role="alert">{error}</p>{/if}
    <div class="dialog-actions">{#if defaultPath}<button class="button button-quiet" type="button" title={defaultPath} onclick={onUseDefault} {disabled}>Use default</button>{/if}<button class="button button-secondary" type="button" onclick={() => dialog.close()} {disabled}>Cancel</button><button class="button button-primary" type="submit" disabled={disabled || !folder.trim() || !name.trim()}>Use file</button></div>
  </form>
</dialog>
