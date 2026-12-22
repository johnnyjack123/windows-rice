<script lang="ts">
  import { i18n } from '$i18n/i18n.svelte';
  import { dragOut } from '$ui/drag-out';
  import { useIsland } from '../context.svelte';

  const { backend, ui } = useIsland();
  const shot = $derived(ui.screenshot);
</script>

{#if shot}
  <!-- Dragging anywhere on the banner takes the file along; a tap opens the screenshots in the control centre. -->
  <div class="shot-view" title={i18n.m.island.screenshotHint} use:dragOut={() => backend.clipboard.dragShot(shot.id)}>
    {#await backend.clipboard.shotPreview(shot)}
      <span class="shot-view__img"></span>
    {:then url}
      {#if url}
        <img class="shot-view__img" src={url} alt="" draggable="false" />
      {:else}
        <span class="shot-view__img"></span>
      {/if}
    {/await}
    <div class="truncate">
      <div class="nv-title truncate">{i18n.m.island.screenshot}</div>
      <div class="nv-body truncate">{i18n.m.island.screenshotHint}</div>
    </div>
  </div>
{/if}
