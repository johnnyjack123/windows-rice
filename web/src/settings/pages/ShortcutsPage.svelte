<script lang="ts">
  import type { SettingsPatch } from '$backend/contract';
  import { useBackend } from '$backend/index';
  import { i18n } from '$i18n/i18n.svelte';
  import Banner from '$ui/Banner.svelte';
  import Switch from '$ui/Switch.svelte';
  import Setting from '../Setting.svelte';

  const backend = useBackend();
  const s = $derived(i18n.m.settings.shortcuts);
  const island = $derived(backend.settings.value.island);

  const set = (patch: SettingsPatch['island']): void => void backend.settings.patch({ island: patch });

  /** Comparable form of a shortcut: "ctrl + shift+K" and "Ctrl+Shift+K" are the same keys. */
  const keys = (text: string): string => text.replace(/\s+/g, '').toLowerCase();
  const conflict = $derived(
    island.hotkeyEnabled && island.launcherHotkeyEnabled && keys(island.hotkey) !== '' && keys(island.hotkey) === keys(island.launcherHotkey),
  );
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
  </section>
</div>
