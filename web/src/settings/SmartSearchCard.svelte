<script lang="ts" module>
  /** A message under the share buttons: an error, or neutral news (declined). */
  export interface SmartMessage {
    text: string;
    tone: 'info' | 'error';
  }
</script>

<script lang="ts">
  import type { SmartContent, SmartFolder, SmartStatus } from '$backend/contract';
  import { fmt, i18n } from '$i18n/i18n.svelte';
  import Banner from '$ui/Banner.svelte';
  import Icon from '$ui/Icon.svelte';
  import Switch from '$ui/Switch.svelte';
  import Setting from './Setting.svelte';

  interface Props {
    /** The user connected Emberwick (`launcher.smartSearch`). */
    enabled: boolean;
    /** Emberwick's state; null while it is being asked. */
    status: SmartStatus | null;
    /** Kind of folder being shared right now (picker or Emberwick's consent dialog). */
    sharing: SmartContent | null;
    message: SmartMessage | null;
    /** Row waiting for "stop sharing" to be confirmed (`index:kind`). */
    confirming: string | null;
    ontoggle: (enabled: boolean) => void;
    onretry: () => void;
    onshare: (kind: SmartContent) => void;
    onconfirm: (row: string | null) => void;
    onremove: (folder: SmartFolder, kind: SmartContent) => void;
    onrepo: () => void;
  }

  let { enabled, status, sharing, message, confirming, ontoggle, onretry, onshare, onconfirm, onremove, onrepo }: Props = $props();

  const s = $derived(i18n.m.settings.launcher);
  const KINDS: SmartContent[] = ['notes', 'photos'];

  /** One row per folder and kind: a folder shared for notes and photos can stop either. */
  const rows = $derived(
    (status?.folders ?? []).flatMap((folder) =>
      folder.content.map((kind) => {
        const name = folder.path.split(/[\\/]/).filter(Boolean).pop() ?? folder.path;
        const count = kind === 'notes' ? folder.notes : folder.photos;
        const counted = count === null ? null : kind === 'notes' ? s.noteCount(count, fmt.num(count, 0)) : s.photoCount(count, fmt.num(count, 0));
        const detail = [s.kinds[kind], s.states[folder.state], counted, folder.path].filter(Boolean).join(' · ');
        return { key: `${folder.index}:${kind}`, folder, kind, name, detail };
      }),
    ),
  );
</script>

<section class="settings-card">
  <div class="settings-card__title">{s.smart}</div>
  <div class="settings-card__hint">{s.smartIntro}</div>
  <div class="settings-card__links">
    <button class="btn btn--text has-state" onclick={onrepo}><Icon name="open_in_new" />{s.repo}</button>
  </div>
  <Setting label={s.connect} hint={s.connectHint}>
    <Switch checked={enabled} label={s.connect} onchange={ontoggle} />
  </Setting>

  {#if enabled}
    {#if status === null || status.state === 'off'}
      <div class="smart-status" role="status"><Icon name="progress_activity" class="spin" />{s.checking}</div>
    {:else if status.state === 'not_installed'}
      <Banner icon="info" title={s.notInstalled} body={s.notInstalledBody}>
        <button class="btn btn--tonal has-state" onclick={onrepo}><Icon name="open_in_new" />{s.repo}</button>
        <button class="btn btn--text has-state" onclick={onretry}>{s.retry}</button>
      </Banner>
    {:else if status.state === 'unreachable'}
      <Banner tone="warning" icon="cloud_off" title={s.unreachable} body={s.unreachableBody}>
        <button class="btn btn--tonal has-state" onclick={onretry}><Icon name="sync" />{s.retry}</button>
      </Banner>
    {:else}
      {#if status.problem}
        <Banner tone="warning" icon="warning" title={s.problem} body={`${status.problem} ${s.problemFix}`}>
          <button class="btn btn--tonal has-state" onclick={onretry}><Icon name="sync" />{s.retry}</button>
        </Banner>
      {/if}
      <div class="settings-card__subtitle">{s.folders}</div>
      {#each rows as row (row.key)}
        <div class="order-row">
          <span class="smart-folder__icon"><Icon name={row.kind === 'notes' ? 'description' : 'image'} /></span>
          <span class="stack">
            <span class="setting__label truncate">{row.name}</span>
            <span class="setting__hint truncate">{row.detail}</span>
          </span>
          <span class="order-row__actions">
            {#if confirming === row.key}
              <button class="btn btn--text has-state" onclick={() => onconfirm(null)}>{i18n.m.common.cancel}</button>
              <button class="btn btn--danger has-state" onclick={() => onremove(row.folder, row.kind)}>{s.confirmRemove}</button>
            {:else}
              <button class="icon-btn has-state" aria-label={s.remove(row.name)} title={s.remove(row.name)} onclick={() => onconfirm(row.key)}>
                <Icon name="delete" />
              </button>
            {/if}
          </span>
        </div>
      {:else}
        <div class="settings-card__hint">{s.empty}</div>
      {/each}
      <div class="form-actions">
        {#if sharing}
          <span class="form-actions__note" role="status"><Icon name="progress_activity" class="spin" />{s.waiting}</span>
        {/if}
        {#each KINDS as kind (kind)}
          <button class="btn btn--tonal has-state" disabled={sharing !== null} onclick={() => onshare(kind)}>
            <Icon name={sharing === kind ? 'progress_activity' : 'add'} class={sharing === kind ? 'spin' : ''} />{s.add[kind]}
          </button>
        {/each}
      </div>
      {#if message}
        <Banner tone={message.tone} icon={message.tone === 'error' ? 'error' : 'info'} title={message.text} />
      {/if}
    {/if}
  {/if}
</section>
