<script lang="ts">
  import type { HarnessDescriptor } from '../api'
  import { formatPath } from '../format'
  import MoreMenu from './MoreMenu.svelte'

  export let path: string | null | undefined
  export let descriptor: HarnessDescriptor | undefined
  export let warnings: string[]
  export let disabled: boolean
  export let onCopy: () => void
  export let onChoose: () => void
  export let onEnterPath: () => void
  export let onManage: () => void
  export let onOpen: () => void
  export let overviewShown: boolean
  export let onOverview: () => void
  export let rulesShown: boolean
  export let onRules: () => void
  import Icon from './Icon.svelte'
</script>

<div class="destination-bar">
  <slot />
  <div class="destination-label">
    <span class="eyebrow">Managed destination</span>
    <details class="path-disclosure">
      <summary>
        <span class="path-preview" title={path}>{formatPath(path)}</span>
        <span class="path-hide-label">Hide destination path</span>
      </summary>
      <div class="path-full">
        <code>{formatPath(path)}</code>
        {#if path}<button class="icon-button icon-button-small" type="button" aria-label="Copy destination path" title="Copy path" onclick={onCopy}><Icon name="copy" size={14} /></button>{/if}
      </div>
    </details>
  </div>
  <div class="destination-actions">
    <button class="button button-secondary" type="button" aria-pressed={overviewShown} onclick={onOverview} {disabled}>Overview</button>
    <button class="button button-secondary" type="button" aria-pressed={rulesShown} title="Global rules of this harness" onclick={onRules} {disabled}>Rules</button>
    <MoreMenu label="More destination actions" items={[
      { label: 'Choose destination…', disabled, onSelect: onChoose },
      { label: 'Open folder', disabled, onSelect: onOpen },
      { label: 'Enter path…', disabled, onSelect: onEnterPath },
      { label: 'Copy path', disabled: !path, onSelect: onCopy },
      ...(descriptor?.builtIn ? [] : [{ label: 'Manage harness…', disabled, onSelect: onManage }]),
    ]} />
  </div>
</div>

{#if (descriptor && !descriptor.destinationAvailable) || warnings.length}
<!-- svelte-ignore a11y_no_noninteractive_tabindex (Scrollable notices need keyboard focus.) -->
<div class="notice-region" role="region" aria-label="Comparison notices" tabindex="0">
{#if descriptor?.builtIn && descriptor.destinationMissing}
  <p class="notice notice-info" role="status"><span class="notice-icon"><Icon name="info" size={12} /></span>This skills folder does not exist yet. Installing the first skill creates it.</p>
{:else if descriptor && !descriptor.destinationAvailable}
  <p class="notice notice-error" role="alert"><span class="notice-icon"><Icon name="alert" size={12} /></span>{descriptor.builtIn ? 'This configured destination is unavailable. Check that it is a readable folder, or choose another one.' : 'This custom harness destination is unavailable. Choose an existing skills folder or remove this registration.'}</p>
{/if}
{#if warnings.length}
  <div class="scan-notices">
    {#each warnings.filter((warning) => descriptor?.destinationAvailable !== false || warning !== 'The configured destination folder does not exist yet.') as warning}
      <p class="notice notice-info"><span class="notice-icon"><Icon name="info" size={12} /></span>{warning}</p>
    {/each}
  </div>
{/if}

</div>
{/if}
