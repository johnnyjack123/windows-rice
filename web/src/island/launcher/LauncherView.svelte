<script lang="ts">
  import { untrack } from 'svelte';
  import { i18n } from '$i18n/i18n.svelte';
  import AppIcon from '$ui/AppIcon.svelte';
  import Icon from '$ui/Icon.svelte';
  import { useIsland } from '../context.svelte';
  import { launcherCommands } from './commands';
  import { LauncherStore } from './launcher.svelte';
  import { search, type LauncherItem } from './search';

  const ctx = useIsland();
  const { backend, controller } = ctx;
  const m = $derived(i18n.m.launcher);
  const store = new LauncherStore(backend.transport);
  let input: HTMLInputElement;

  const commands = $derived(launcherCommands(ctx, store.query));
  const results = $derived(search(store.query, store.apps, commands));
  const selected = $derived(Math.min(store.selected, Math.max(results.length - 1, 0)));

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
      }
      wasOpen = open;
    });
  });

  $effect(() => {
    const ids = results.flatMap((item) => (item.kind === 'app' ? [item.app.id] : []));
    untrack(() => ids.forEach((id) => store.loadIcon(id)));
  });

  async function run(item: LauncherItem): Promise<void> {
    if (item.kind === 'command') {
      item.command.run();
      // Commands that open something else (control centre, settings) already left the launcher.
      if (controller.launcher) {
        controller.collapse();
      }
      return;
    }
    // The started app takes the keyboard, not the window rice came from.
    controller.collapse(false);
    if (!(await store.launch(item.app))) {
      controller.openLauncher();
    }
  }

  function move(step: number): void {
    const count = results.length;
    if (count > 0) {
      store.selected = (selected + step + count) % count;
    }
  }

  function key(e: KeyboardEvent): void {
    if (e.key === 'ArrowDown' || (e.key === 'Tab' && !e.shiftKey)) {
      e.preventDefault();
      move(1);
    } else if (e.key === 'ArrowUp' || (e.key === 'Tab' && e.shiftKey)) {
      e.preventDefault();
      move(-1);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const item = results[selected];
      if (item) {
        void run(item);
      }
    }
  }

  function rowKey(e: KeyboardEvent, item: LauncherItem): void {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      void run(item);
    }
  }
</script>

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
      aria-activedescendant={results.length > 0 ? `launcher-${selected}` : undefined}
      aria-label={m.label}
      placeholder={m.placeholder}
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
    <p class="launcher__note is-error" role="alert">{m.failed(store.failed)}</p>
  {/if}
  {#if results.length > 0}
    <ul class="launcher__list" id="launcher-results" role="listbox" aria-label={m.results}>
      {#each results as item, i (item.key)}
        <li
          id="launcher-{i}"
          class="launcher__row"
          class:is-selected={i === selected}
          role="option"
          aria-selected={i === selected}
          tabindex="-1"
          onmousedown={(e) => e.preventDefault()}
          onpointermove={() => (store.selected = i)}
          onclick={() => void run(item)}
          onkeydown={(e) => rowKey(e, item)}
        >
          {#if item.kind === 'app'}
            <AppIcon name={item.label} src={store.icons.get(item.app.id) ?? null} />
          {:else}
            <span class="launcher__glyph"><Icon name={item.command.icon} /></span>
          {/if}
          <span class="launcher__name truncate">{item.label}</span>
          <span class="launcher__hint" aria-hidden="true">{item.kind === 'app' ? m.open : m.run}<Icon name="keyboard_return" class="ic--sm" /></span>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="launcher__note">{m.noResults}</p>
  {/if}
</div>
