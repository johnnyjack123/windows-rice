<script lang="ts">
  import { untrack } from 'svelte';
  import { fmt, i18n } from '$i18n/i18n.svelte';
  import AppIcon from '$ui/AppIcon.svelte';
  import Icon from '$ui/Icon.svelte';
  import { useIsland } from '../context.svelte';
  import { launcherCommands } from './commands';
  import { LauncherStore } from './launcher.svelte';
  import { MAX_RESULTS, search, type LauncherItem } from './search';
  import { APP_LIMIT_WITH_SOURCES, fileDetail, fileRows, groupStarts, noteDetail, queryEligible, smartRows, tabTarget, type SourceRow } from './sources';

  type Row = LauncherItem | SourceRow;

  const ctx = useIsland();
  const { backend, controller } = ctx;
  const m = $derived(i18n.m.launcher);
  const store = new LauncherStore(backend.transport);
  let input: HTMLInputElement;

  /** Files by name (on by default) and Emberwick (opt-in); with both off the quick search works as it always did. */
  const filesOn = $derived(backend.settings.value.launcher.files);
  const smartOn = $derived(backend.settings.value.launcher.smartSearch);
  const queryOk = $derived(queryEligible(store.query, m.keywords.timer));
  const ask = $derived({ files: filesOn && queryOk, smart: smartOn && queryOk });
  const eligible = $derived(ask.files || ask.smart);
  const commands = $derived(launcherCommands(ctx, store.query));
  // While other rows may join, apps and commands keep fewer rows from the first keystroke on.
  const results = $derived(search(store.query, store.apps, commands, eligible ? APP_LIMIT_WITH_SOURCES : MAX_RESULTS));
  const smart = $derived(ask.smart ? smartRows(store.smart) : { notes: [], photos: [] });
  const files = $derived(ask.files ? fileRows(store.files, [...smart.notes, ...smart.photos]) : []);
  const info = $derived<SourceRow[]>(ask.smart && store.smartFailed ? [{ kind: 'info', key: 'info:smart', label: m.unavailable }] : []);
  const rows = $derived<Row[]>([...results, ...files, ...smart.notes, ...smart.photos, ...info]);
  const starts = $derived(groupStarts([results.length, files.length, smart.notes.length, smart.photos.length, info.length]));
  const selected = $derived(Math.min(store.selected, Math.max(rows.length - 1, 0)));
  const found = $derived(files.length + smart.notes.length + smart.photos.length);
  /** A slow source is still on its way: files while nothing of the sources is visible, Emberwick until its rows are. */
  const searching = $derived(
    eligible && store.slow && ((store.filesPending && found === 0) || (store.smartPending && smart.notes.length + smart.photos.length === 0)),
  );
  const placeholder = $derived(m.placeholder(filesOn, smartOn));

  // Each visit starts with an empty field that has the keyboard, and reads the Start menu again.
  let wasOpen = false;
  $effect(() => {
    const open = controller.view === 'launcher';
    untrack(() => {
      if (open && !wasOpen) {
        store.reset();
        void store.refresh();
        input.focus({ preventScroll: true });
      } else if (!open && wasOpen) {
        store.failed = null;
        store.cancelSources();
      }
      wasOpen = open;
    });
  });

  // The sources are asked only while the query qualifies; otherwise their rows go.
  $effect(() => {
    const query = store.query;
    const sources = ask;
    untrack(() => (sources.files || sources.smart ? store.searchSources(query, sources) : store.cancelSources()));
  });

  $effect(() => {
    const ids = results.flatMap((item) => (item.kind === 'app' ? [item.app.id] : []));
    const photos = smart.photos.flatMap((row) => (row.kind === 'photo' ? [row.result.path] : []));
    untrack(() => {
      ids.forEach((id) => store.loadIcon(id));
      photos.forEach((path) => store.loadThumbnail(path));
    });
  });

  async function run(row: Row): Promise<void> {
    if (row.kind === 'command') {
      row.command.run();
      // Commands that open something else (control centre, settings) already left the launcher.
      if (controller.launcher) {
        controller.collapse();
      }
      return;
    }
    // What opens takes the keyboard, not the window rice came from.
    controller.collapse(false);
    if (row.kind === 'info') {
      backend.transport.invoke('window_open_settings', { page: 'launcher' }).catch((error: unknown) => console.warn('[launcher] could not open the settings', error));
      return;
    }
    const opened = row.kind === 'app' ? await store.launch(row.app) : row.kind === 'file' ? await store.openFile(row.result) : await store.openSmart(row.result);
    if (!opened) {
      controller.openLauncher();
    }
  }

  function move(step: number): void {
    const count = rows.length;
    if (count > 0) {
      store.selected = (selected + step + count) % count;
    }
  }

  function key(e: KeyboardEvent): void {
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      move(1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      move(-1);
    } else if (e.key === 'Tab') {
      // Tab jumps between groups (apps, files, notes, photos); with one group it moves a row.
      e.preventDefault();
      store.selected = tabTarget(starts, selected, rows.length, e.shiftKey);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const row = rows[selected];
      if (row) {
        void run(row);
      }
    }
  }

  function rowKey(e: KeyboardEvent, row: Row): void {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      void run(row);
    }
  }

  /** Which glyph a row without app icon gets. */
  const glyph = (row: Row): string =>
    row.kind === 'command' ? row.command.icon : row.kind === 'file' ? (row.result.kind === 'folder' ? 'folder' : 'draft') : row.kind === 'note' ? 'description' : 'cloud_off';
  /** The grey second line of files and notes; empty for the other rows. */
  const detail = (row: Row): string => (row.kind === 'file' ? fileDetail(row.result, fmt.shortDate) : row.kind === 'note' ? noteDetail(row.result) : '');

  const taken = (row: SourceRow): string | null => (row.kind === 'photo' && row.result.taken ? fmt.shortDate(new Date(row.result.taken)) : null);
</script>

{#snippet option(row: Row, i: number)}
  <li
    id="launcher-{i}"
    class="launcher__row"
    class:launcher__row--info={row.kind === 'info'}
    class:is-selected={i === selected}
    role="option"
    aria-selected={i === selected}
    tabindex="-1"
    onmousedown={(e) => e.preventDefault()}
    onpointermove={() => (store.selected = i)}
    onclick={() => void run(row)}
    onkeydown={(e) => rowKey(e, row)}
  >
    {#if row.kind === 'app'}
      <AppIcon name={row.label} src={store.icons.get(row.app.id) ?? null} />
    {:else}
      <span class="launcher__glyph"><Icon name={glyph(row)} /></span>
    {/if}
    {#if detail(row)}
      <span class="launcher__text">
        <span class="launcher__name truncate">{row.label}</span>
        <span class="launcher__sub truncate">{detail(row)}</span>
      </span>
    {:else}
      <span class="launcher__name truncate">{row.label}</span>
    {/if}
    <span class="launcher__hint" aria-hidden="true">
      {row.kind === 'command' ? m.run : row.kind === 'info' ? m.unavailableAction : m.open}<Icon name="keyboard_return" class="ic--sm" />
    </span>
  </li>
{/snippet}

<div class="launcher">
  <label class="launcher__field">
    <Icon name="search" />
    <input
      bind:this={input}
      bind:value={store.query}
      type="text"
      role="combobox"
      aria-expanded="true"
      aria-controls="launcher-results"
      aria-autocomplete="list"
      aria-activedescendant={rows.length > 0 ? `launcher-${selected}` : undefined}
      aria-label={m.label}
      {placeholder}
      autocomplete="off"
      spellcheck="false"
      oninput={() => {
        store.selected = 0;
        store.failed = null;
      }}
      onkeydown={key}
    />
  </label>
  {#if store.failed}
    <p class="launcher__note is-error" role="alert">{store.failed.file ? m.failedOpen(store.failed.name) : m.failed(store.failed.name)}</p>
  {/if}
  {#if rows.length > 0 || searching}
    <ul class="launcher__list" id="launcher-results" role="listbox" aria-label={m.results} aria-busy={searching}>
      {#each results as row, i (row.key)}
        {@render option(row, i)}
      {/each}
      {#if files.length > 0}
        <li class="launcher__group" role="presentation">{m.files}</li>
        {#each files as row, f (row.key)}
          {@render option(row, results.length + f)}
        {/each}
      {/if}
      {#if searching}
        <li class="launcher__group" role="presentation">
          <Icon name="progress_activity" class="spin ic--sm" />{store.smartWarming ? m.warming : m.searching}
        </li>
      {/if}
      {#if smart.notes.length > 0}
        <li class="launcher__group" role="presentation">{m.notes}</li>
        {#each smart.notes as row, n (row.key)}
          {@render option(row, results.length + files.length + n)}
        {/each}
      {/if}
      {#if smart.photos.length > 0}
        <li class="launcher__group" role="presentation">{m.photos}</li>
        <li class="launcher__photos" role="presentation">
          {#each smart.photos as row, p (row.key)}
            {@const i = results.length + files.length + smart.notes.length + p}
            {@const src = row.kind === 'photo' ? store.thumbnails.get(row.result.path) : null}
            <div
              id="launcher-{i}"
              class="launcher__photo"
              class:is-selected={i === selected}
              role="option"
              aria-selected={i === selected}
              aria-label={m.photo(row.label, taken(row))}
              tabindex="-1"
              onmousedown={(e) => e.preventDefault()}
              onpointermove={() => (store.selected = i)}
              onclick={() => void run(row)}
              onkeydown={(e) => rowKey(e, row)}
            >
              {#if src}
                <img class="launcher__thumb" {src} alt="" draggable="false" />
              {:else}
                <span class="launcher__thumb launcher__thumb--empty"><Icon name="image" /></span>
              {/if}
              <span class="launcher__caption truncate">{taken(row) ?? row.label}</span>
            </div>
          {/each}
        </li>
      {/if}
      {#each info as row, n (row.key)}
        {@render option(row, results.length + files.length + smart.notes.length + smart.photos.length + n)}
      {/each}
    </ul>
  {:else if !(eligible && (store.filesPending || store.smartPending))}
    <p class="launcher__note">{m.noResults}</p>
  {/if}
</div>
