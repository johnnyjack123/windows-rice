<script lang="ts">
  import { onMount } from 'svelte';
  import type { HotkeyState, HotkeyStatus, SettingsPatch } from '$backend/contract';
  import { useBackend } from '$backend/index';
  import { i18n } from '$i18n/i18n.svelte';
  import Banner from '$ui/Banner.svelte';
  import Icon from '$ui/Icon.svelte';
  import Switch from '$ui/Switch.svelte';
  import Setting from '../Setting.svelte';

  const backend = useBackend();
  const s = $derived(i18n.m.settings.shortcuts);
  const island = $derived(backend.settings.value.island);
  /** What registering the shortcuts gave; null until the backend answered. */
  let status = $state<HotkeyStatus | null>(null);

  const set = (patch: SettingsPatch['island']): void => void backend.settings.patch({ island: patch });

  /** Comparable form of a shortcut: "ctrl + shift+K" and "Ctrl+Shift+K" are the same keys. */
  const keys = (text: string): string => text.replace(/\s+/g, '').toLowerCase();
  const conflict = $derived(
    status?.panel === 'duplicate' ||
      (island.hotkeyEnabled && island.launcherHotkeyEnabled && keys(island.hotkey) !== '' && keys(island.hotkey) === keys(island.launcherHotkey)),
  );

  /** Shortcuts Windows refused or that are no key combination, with the action they belong to. */
  const problems = $derived(
    status === null
      ? []
      : [
          { key: 'panel', state: status.panel, action: s.controlCenter, text: island.hotkey },
          { key: 'launcher', state: status.launcher, action: s.launcher, text: island.launcherHotkey },
        ].filter((entry): entry is { key: string; state: Extract<HotkeyState, 'taken' | 'invalid'>; action: string; text: string } =>
          entry.state === 'taken' || entry.state === 'invalid',
        ),
  );

  onMount(() => {
    backend.transport
      .invoke('hotkey_status')
      .then((answer) => (status = answer))
      .catch((error: unknown) => console.warn('[settings] shortcut status failed', error));
    return backend.transport.listen('hotkeys://status', (answer) => (status = answer));
  });

  async function retry(): Promise<void> {
    try {
      status = await backend.transport.invoke('hotkey_retry');
    } catch (error) {
      console.warn('[settings] could not register the shortcuts again', error);
    }
  }
</script>

<div class="settings-page">
  <h1 class="settings-title">{i18n.m.settings.nav.shortcuts}</h1>

  <section class="settings-card">
    <div class="settings-card__title">{s.title}</div>
    <div class="settings-card__hint">{s.intro}</div>
    <Setting label={s.controlCenter} hint={s.controlCenterHint}>
      <label class="field" class:is-disabled={!island.hotkeyEnabled}>
        <input
          value={island.hotkey}
          aria-label={s.keys(s.controlCenter)}
          disabled={!island.hotkeyEnabled}
          onchange={(e) => set({ hotkey: e.currentTarget.value.trim() })}
        />
      </label>
      <Switch checked={island.hotkeyEnabled} label={s.on(s.controlCenter)} onchange={(v) => set({ hotkeyEnabled: v })} />
    </Setting>
    <Setting label={s.launcher} hint={s.launcherHint}>
      <label class="field" class:is-disabled={!island.launcherHotkeyEnabled}>
        <input
          value={island.launcherHotkey}
          aria-label={s.keys(s.launcher)}
          disabled={!island.launcherHotkeyEnabled}
          onchange={(e) => set({ launcherHotkey: e.currentTarget.value.trim() })}
        />
      </label>
      <Switch checked={island.launcherHotkeyEnabled} label={s.on(s.launcher)} onchange={(v) => set({ launcherHotkeyEnabled: v })} />
    </Setting>
    {#if conflict}<Banner tone="warning" icon="warning" title={s.conflict} />{/if}
    {#each problems as problem (problem.key)}
      {#if problem.state === 'taken'}
        <Banner tone="warning" icon="keyboard" title={s.taken(problem.text, problem.action)} body={s.takenBody}>
          <button class="btn btn--tonal has-state" onclick={() => void retry()}><Icon name="sync" />{s.retry}</button>
        </Banner>
      {:else}
        <Banner tone="error" icon="keyboard" title={s.invalid(problem.text, problem.action)} body={s.invalidBody} />
      {/if}
    {/each}
  </section>
</div>
