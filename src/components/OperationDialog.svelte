<script lang="ts">
  import type { Harness, OperationEvent, PrepareResponse } from '../api'

  export let dialog: HTMLDialogElement
  export let plans: PrepareResponse[]
  export let problems: string[]
  export let labelFor: (harness: Harness) => string
  export let acknowledgeLinks: boolean
  export let events: OperationEvent[]
  export let latestProgress: OperationEvent | null
  export let started: boolean
  export let running: boolean
  export let error: string
  export let activeHarness: Harness | null
  export let onRun: () => void
  export let onClose: () => void
  $: prepared = plans[0]
  $: eligible = plans.flatMap((plan) => plan.eligible)
  $: skippedCount = plans.reduce((count, plan) => count + plan.skipped.length, 0)
  $: hasLinks = eligible.some((skill) => skill.linkWarnings.length)
  $: succeeded = events.filter((event) => event.kind === 'result' && event.success === true).length
  $: failed = events.filter((event) => event.kind === 'result' && event.success === false).length
</script>

<dialog bind:this={dialog} class="operation-dialog" aria-labelledby="install-title" oncancel={(event) => { if (running) event.preventDefault() }} onclose={() => { if (!running) plans = [] }}>
  {#if prepared}
    <div class="dialog-heading"><span class="eyebrow">Confirm {prepared.action}</span><h2 id="install-title">{prepared.action === 'install' ? 'Install complete skill folders?' : prepared.action === 'update' ? 'Replace complete skill folders?' : 'Move skill folders to the system trash?'}</h2>
      <p>{prepared.action === 'install' ? 'Selected folders will be copied to this destination:' : prepared.action === 'update' ? 'The existing complete folders will move to the system trash before replacements are placed:' : 'Selected complete folders will move to the system trash from:'}</p>{#if plans.length === 1}<code>{prepared.destinationPath}</code>{/if}
    </div>
    {#if prepared.action !== 'install'}
      <div class="dialog-warning"><strong>Recovery and refresh</strong><p>Items stay in the system trash for as long as your operating system keeps them; restore them from there if needed. Other harness apps may need a refresh or restart to notice the change.</p></div>
    {/if}
    {#if problems.length}
      <div class="dialog-warning"><strong>Not included in this update</strong>{#each problems as problem}<p>{problem}</p>{/each}</div>
    {/if}
    {#each plans as plan (plan.token)}
    {#if plans.length > 1 || plan.harness !== activeHarness}
      <h3 class="plan-heading">{labelFor(plan.harness)}</h3>{#if plans.length > 1}<code>{plan.destinationPath}</code>{/if}
    {/if}
    {#if plan.warnings.length}
      <div class="dialog-warning"><strong>Review these warnings</strong>
        {#each plan.warnings as warning}<p>{warning}</p>{/each}
      </div>
    {/if}
    <ul class="install-list">
      {#each plan.eligible as skill (skill.folderName)}
        <li><strong>{skill.folderName}</strong>
          {#each skill.warnings as warning}<small>{warning}</small>{/each}
          {#each skill.linkWarnings as link}<small><code>{link.path}</code> points to <code>{link.target}</code></small>{/each}
        </li>
      {/each}
    </ul>
    {#if plan.skipped.length}
      <div class="dialog-skipped"><strong>Skipped selections</strong>{#each plan.skipped as item}<p>{item}</p>{/each}</div>
    {/if}
    {/each}
    {#if hasLinks}
      <label class="link-acknowledgement"><input type="checkbox" bind:checked={acknowledgeLinks} disabled={running} /> I reviewed the listed links and junctions. Their contents will be copied as normal files. Moving to the trash removes only the link itself, not the folder or file it points to.</label>
    {/if}
    {#if events.length}
      <div class="operation-log" role="log" aria-live="polite">
        {#each events as event, index (`${index}-${event.kind}`)}
          <p class:failed={event.success === false}>{event.harness ? `${labelFor(event.harness)} · ` : ''}{event.folderName ? `${event.folderName}: ` : ''}{event.message}</p>
        {/each}
      </div>
    {/if}
    {#if started}
      <p class="operation-summary" role="status">{succeeded} successful · {failed} failed · {skippedCount} skipped during preparation{running ? ' · Running' : ''}</p>
    {/if}
    {#if error}<p class="dialog-error" role="alert">{error}</p>{/if}
    <div class="dialog-actions">
      {#if running}
        {@const current = latestProgress}
        <span class="operation-progress" aria-live="polite">{current?.folderName ? `${prepared.action} ${current.folderName}` : prepared.action} ({current?.completed ?? 0}/{current?.total ?? prepared.eligible.length})</span>
      {:else if events.some((event) => event.kind === 'finished')}
        <button class="button button-primary" type="button" onclick={onClose}>Done</button>
      {:else if error}
        <button class="button button-secondary" type="button" onclick={onClose}>Close and refresh</button>
      {:else}
        <button class="button button-secondary" type="button" onclick={onClose}>Cancel</button>
        <button class="button button-primary" type="button" onclick={onRun} disabled={hasLinks && !acknowledgeLinks}>Confirm {prepared.action}</button>
      {/if}
    </div>
  {/if}
</dialog>
