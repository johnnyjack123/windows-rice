<script lang="ts">
  import { fmt, i18n } from '$i18n/i18n.svelte';
  import AppIcon from '$ui/AppIcon.svelte';
  import { useIsland } from '../context.svelte';

  const { ui } = useIsland();
  const batch = $derived(ui.inbox.batch);
  const newest = $derived(batch.at(-1) ?? null);
  /** Senders, newest first, each once. */
  const apps = $derived([...new Set(batch.map((n) => n.appName).reverse())]);
</script>

{#if newest}
  <div class="nv">
    <AppIcon name={newest.appName} src={newest.iconUrl} />
    <div class="truncate">
      <div class="nv-meta"><span class="truncate">{i18n.m.island.heldMeta}</span></div>
      <div class="nv-title truncate">{i18n.m.island.held(batch.length)}</div>
      <div class="nv-body truncate">{fmt.list(apps)}</div>
    </div>
  </div>
{/if}
