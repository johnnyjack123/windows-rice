<script lang="ts">
  import { i18n } from '$i18n/i18n.svelte';
  import Switch from '$ui/Switch.svelte';
  import Setting from './Setting.svelte';

  interface Props {
    /** Files and folders are found by name (`launcher.files`). */
    enabled: boolean;
    ontoggle: (enabled: boolean) => void;
  }

  let { enabled, ontoggle }: Props = $props();

  const s = $derived(i18n.m.settings.launcher);
</script>

<section class="settings-card">
  <div class="settings-card__title">{s.files}</div>
  <div class="settings-card__hint">{s.filesIntro}</div>
  <Setting label={s.filesOn} hint={s.filesHint}>
    <Switch checked={enabled} label={s.filesOn} onchange={ontoggle} />
  </Setting>
</section>
