<script lang="ts">
  import { clock } from '$backend/clock.svelte';
  import type { ClipEntry, Screenshot } from '$backend/contract';
  import { ClipboardStore } from '$backend/stores/clipboard.svelte';
  import { fmt, i18n } from '$i18n/i18n.svelte';
  import { dragOut } from '$ui/drag-out';
  import Empty from '$ui/Empty.svelte';
  import Icon from '$ui/Icon.svelte';
  import Segmented from '$ui/Segmented.svelte';
  import { useIsland } from '../../context.svelte';

  const { backend, ui } = useIsland();
  const store = backend.clipboard;
  const c = $derived(i18n.m.clipboard);
  const enabled = $derived(backend.settings.value.clipboard.history);
  /** How long "Copied" replaces the time of an entry (ms). */
  const FEEDBACK_MS = 1600;

  /** Outcome of the last copy, shown briefly on that entry or screenshot. */
  let feedback = $state<{ id: string; ok: boolean } | null>(null);
  let feedbackTimer: ReturnType<typeof setTimeout> | undefined;
  const firstIds = new Set(store.entries.map((e) => e.id));

  async function copy(id: string, run: () => Promise<void>): Promise<void> {
    clearTimeout(feedbackTimer);
    try {
      await run();
      feedback = { id, ok: true };
    } catch {
      feedback = { id, ok: false };
    }
    feedbackTimer = setTimeout(() => (feedback = null), FEEDBACK_MS);
  }

  function summary(entry: ClipEntry): string {
    if (entry.kind === 'text') {
      return (entry.text ?? '').trim().slice(0, 60);
    }
    return entry.kind === 'image' ? c.image : fmt.list(entry.files);
  }

  function meta(id: string, fallback: string): string {
    return feedback?.id === id ? (feedback.ok ? c.copied : c.failed) : fallback;
  }

  function ago(time: string): string {
    return fmt.ago(new Date(time), new Date(clock.now));
  }
</script>

{#snippet preview(load: Promise<string | null>, icon: string)}
  {#await load}
    <span class="clip-thumb__img is-loading"></span>
  {:then url}
    {#if url}
      <img class="clip-thumb__img" src={url} alt="" draggable="false" />
    {:else}
      <span class="clip-thumb__img is-missing"><Icon name={icon} /></span>
    {/if}
  {/await}
{/snippet}

{#snippet entryRow(entry: ClipEntry)}
  {@const draggable = ClipboardStore.draggable(entry)}
  <li class="clip" class:is-new={!firstIds.has(entry.id)}>
    <button
      class="clip__main has-state"
      class:is-draggable={draggable}
      title={draggable ? c.drag : undefined}
      aria-label={c.copy(summary(entry))}
      use:dragOut={draggable ? () => store.drag(entry.id) : null}
      onclick={() => void copy(entry.id, () => store.copy(entry.id))}
    >
      {#if entry.kind === 'image'}
        <span class="clip-thumb">{@render preview(store.preview(entry.id), 'image')}</span>
      {:else}
        <span class="clip__icon"><Icon name={entry.kind === 'files' ? 'description' : 'content_paste'} /></span>
      {/if}
      <span class="clip__body">
        {#if entry.kind === 'text'}
          <span class="clip__text">{(entry.text ?? '').trim()}</span>
        {:else if entry.kind === 'image'}
          <span class="clip__text">{c.imageSize(fmt.pixels(entry.width ?? 0, entry.height ?? 0))}</span>
        {:else}
          <span class="clip__text">{fmt.list(entry.files)}</span>
        {/if}
        <span class="clip__meta" class:is-copied={feedback?.id === entry.id && feedback.ok} class:is-error={feedback?.id === entry.id && !feedback.ok}>
          {meta(entry.id, entry.kind === 'files' ? `${c.files(entry.files.length)} · ${ago(entry.time)}` : ago(entry.time))}
        </span>
      </span>
    </button>
    <button class="icon-btn has-state clip__remove" aria-label={c.remove} onclick={() => void store.remove(entry.id)}>
      <Icon name="close" />
    </button>
  </li>
{/snippet}

{#snippet shotTile(shot: Screenshot)}
  {@const label = c.shots.label(ago(shot.time))}
  <li class="shot">
    <button
      class="shot__main has-state is-draggable"
      title={c.drag}
      aria-label={c.copy(label)}
      use:dragOut={() => store.dragShot(shot.id)}
      onclick={() => void copy(shot.id, () => store.copyShot(shot.id))}
    >
      <span class="clip-thumb clip-thumb--shot">{@render preview(store.shotPreview(shot), 'screenshot_monitor')}</span>
      <span class="shot__meta" class:is-copied={feedback?.id === shot.id && feedback.ok} class:is-error={feedback?.id === shot.id && !feedback.ok}>
        {meta(shot.id, ago(shot.time))}
      </span>
    </button>
    <button class="icon-btn has-state shot__open" aria-label={c.shots.open} title={c.shots.open} onclick={() => void store.openShot(shot.id)}>
      <Icon name="open_in_new" />
    </button>
  </li>
{/snippet}

<div class="clip-mode">
  <Segmented
    block
    label={i18n.m.sections.clipboard}
    value={ui.clipboardTab}
    options={[
      { value: 'history', label: c.modes.history },
      { value: 'screenshots', label: c.modes.screenshots },
    ]}
    onchange={(v) => (ui.clipboardTab = v)}
  />
</div>

{#if ui.clipboardTab === 'history'}
  {#if !enabled}
    <Empty icon="content_paste_off" title={c.offTitle} body={c.offBody}>
      <button class="btn btn--tonal has-state" onclick={() => void backend.settings.patch({ clipboard: { history: true } })}>{c.turnOn}</button>
    </Empty>
  {:else if store.entries.length}
    <div class="pane-toolbar">
      <span class="pane-title">{c.count(store.entries.length)}</span>
      <button class="btn btn--text has-state" onclick={() => void store.clear()}>{c.clearAll}</button>
    </div>
    <div class="pane__scroll scroll">
      <ul class="clip-list">
        {#each store.entries as entry (entry.id)}
          {@render entryRow(entry)}
        {/each}
      </ul>
    </div>
  {:else}
    <Empty icon="content_paste" title={c.emptyTitle} body={c.emptyBody} />
  {/if}
{:else}
  <div class="pane-toolbar">
    <span class="pane-title">{c.shots.title}</span>
    <button class="btn btn--text has-state" onclick={() => void store.openFolder().catch(() => undefined)}>{c.shots.openFolder}</button>
  </div>
  {#if store.screenshots.length}
    <div class="pane__scroll scroll">
      <ul class="shot-grid">
        {#each store.screenshots as shot (shot.id)}
          {@render shotTile(shot)}
        {/each}
      </ul>
    </div>
  {:else}
    <Empty icon="screenshot_monitor" title={c.shots.emptyTitle} body={c.shots.emptyBody} />
  {/if}
{/if}
