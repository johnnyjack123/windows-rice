<script lang="ts">
  import { onMount } from 'svelte';
  import type { SmartContent, SmartFolder, SmartStatus } from '$backend/contract';
  import { useBackend } from '$backend/index';
  import { errorCode } from '$backend/transport';
  import { i18n } from '$i18n/i18n.svelte';
  import FileSearchCard from '../FileSearchCard.svelte';
  import SmartSearchCard, { type SmartMessage } from '../SmartSearchCard.svelte';

  /** Emberwick's home: the link in the card and in the "not installed" state. */
  const EMBERWICK_REPO = 'https://github.com/johnnyjack123/emberwick';
  /** While Emberwick reads folders, their states and counts are asked again this often. */
  const POLL_MS = 10_000;

  const backend = useBackend();
  const s = $derived(i18n.m.settings.launcher);
  const enabled = $derived(backend.settings.value.launcher.smartSearch);
  const filesEnabled = $derived(backend.settings.value.launcher.files);
  let status = $state<SmartStatus | null>(null);
  let sharing = $state<SmartContent | null>(null);
  let message = $state<SmartMessage | null>(null);
  let confirming = $state<string | null>(null);

  /** Asks Emberwick for its state; quiet = keep showing the last state meanwhile. */
  async function load(quiet = false): Promise<void> {
    if (!quiet) {
      status = null;
    }
    try {
      status = await backend.transport.invoke('smart_status');
    } catch (error) {
      console.warn('[settings] smart search status failed', error);
      status = { state: 'unreachable', folders: [], problem: null };
    }
  }

  onMount(() => {
    if (enabled) {
      void load();
    }
  });

  // Folders that are still being read get fresh counts while the page is open.
  $effect(() => {
    const reading = enabled && status?.state === 'ready' && status.folders.some((folder) => folder.state !== 'ready');
    if (!reading) {
      return;
    }
    const timer = setInterval(() => void load(true), POLL_MS);
    return () => clearInterval(timer);
  });

  /** Opt-in: only after switching on does rice contact Emberwick. */
  async function toggle(on: boolean): Promise<void> {
    message = null;
    confirming = null;
    status = null;
    await backend.settings.patch({ launcher: { smartSearch: on } });
    if (on) {
      await load();
    }
  }

  async function share(kind: SmartContent): Promise<void> {
    sharing = kind;
    message = null;
    try {
      const folder = await backend.transport.invoke('smart_add_folder', { kind, title: s.pickerTitle[kind] });
      if (folder) {
        await load(true);
      }
    } catch (error) {
      const code = errorCode(error);
      message =
        code === 'access_denied'
          ? { text: s.errors.declined, tone: 'info' }
          : {
              text: code === 'timeout' ? s.errors.timeout : code === 'invalid_args' ? s.errors.invalid : code === 'not_supported' ? s.errors.unsupported : s.errors.generic,
              tone: 'error',
            };
    } finally {
      sharing = null;
    }
  }

  async function remove(folder: SmartFolder, kind: SmartContent): Promise<void> {
    confirming = null;
    message = null;
    try {
      await backend.transport.invoke('smart_remove_folder', { index: folder.index, kind });
    } catch (error) {
      console.warn('[settings] could not stop sharing', error);
      message = { text: s.errors.remove, tone: 'error' };
    }
    await load(true);
  }

  const openRepo = (): void => void backend.transport.invoke('shell_open', { target: EMBERWICK_REPO });
</script>

<div class="settings-page">
  <h1 class="settings-title">{i18n.m.settings.nav.launcher}</h1>
  <FileSearchCard enabled={filesEnabled} ontoggle={(on) => void backend.settings.patch({ launcher: { files: on } })} />
  <SmartSearchCard
    {enabled}
    {status}
    {sharing}
    {message}
    {confirming}
    ontoggle={(on) => void toggle(on)}
    onretry={() => void load()}
    onshare={(kind) => void share(kind)}
    onconfirm={(row) => (confirming = row)}
    onremove={(folder, kind) => void remove(folder, kind)}
    onrepo={openRepo}
  />
</div>
