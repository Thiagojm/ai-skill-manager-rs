<script lang="ts">
  import { formatPath } from '../format'
  import MoreMenu from './MoreMenu.svelte'

  export let source: string | null
  export let disabled: boolean
  export let onCopy: () => void
  export let onChoose: () => void
  export let onEnterPath: () => void
  export let onOpen: () => void
  export let versioned: boolean
  export let onPull: () => void
  export let onUpdateInstalled: () => void
  import Icon from './Icon.svelte'
</script>

<section class="source-toolbar" aria-labelledby="source-title">
  <div class="source-copy">
    <h1 id="source-title">Skill library</h1>
    <details class="path-disclosure">
      <summary>
        <span class="path-preview" title={source ?? ''}>{source || 'Choose a folder containing skills'}</span>
        <span class="path-hide-label">Hide library path</span>
      </summary>
      <div class="path-full">
        <code>{formatPath(source)}</code>
        {#if source}<button class="icon-button icon-button-small" type="button" aria-label="Copy skill library path" title="Copy path" onclick={onCopy}><Icon name="copy" size={14} /></button>{/if}
      </div>
    </details>
  </div>
  <div class="destination-actions">
    {#if versioned}<button class="button button-secondary" type="button" title="Run git pull in the skill library" onclick={onPull} {disabled}>Git pull</button>{/if}
    {#if source}
      <button class="button button-secondary" type="button" title="Update outdated skills already installed in every harness" onclick={onUpdateInstalled} {disabled}>Update installed…</button>
    {:else}
      <button class="button button-primary" type="button" onclick={onChoose} {disabled}><Icon name="plus" /> Choose folder…</button>
    {/if}
    <MoreMenu label="More skill library actions" items={[
    ...(source ? [{ label: 'Choose folder…', disabled, onSelect: onChoose }] : []),
    { label: 'Enter path…', disabled, onSelect: onEnterPath },
    { label: 'Copy path', disabled: !source, onSelect: onCopy },
    { label: 'Open folder', disabled: disabled || !source, onSelect: onOpen },
  ]} /></div>
</section>
