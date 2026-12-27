/**
 * Simulated backend for the browser. Implements the complete contract with
 * realistic timings and failure cases, so the whole frontend can be built and
 * reviewed without Windows APIs. The lab drives it through `debug`.
 */
import type {
  AgentIntegration, AgentRequest, AppNotification, Appearance, ArgsOf, AudioState, AutostartState, BackendError, BluetoothState, BreakOverlay, CalendarAccount,
  CalendarEvent, ClipEntry, CommandName, DisplayState, EventName, Events, HotkeyState, HotkeyStatus, MediaState, NetworkState,
  NotificationsState, Occlusion, PowerState, ProcessInfo, Rect, ResultOf, RiceAction, StoredSettings,
  Screenshot, SmartFolder, SystemSample, Task, UserTheme, WallpaperInfo, WifiNetwork,
} from '../contract';
import { Emitter, type InvokeArgs, type Transport } from '../transport';
import { applyPatch, resolveSettings } from '../settings';
import { WALLPAPERS } from './art';
import {
  AGENT_REQUESTS, AGENT_STATUS, CALENDARS, CLIP_POOL, CLIPBOARD, DEVICES, eventsOfDay, FILE_CORPUS, type MockClip, SCREENSHOTS, INITIAL_NOTIFICATIONS, initialTasks, LAUNCHER_APPS, NETWORKS, NOTIFICATION_POOL,
  PROCESSES, SMART_CORPUS, SMART_FOLDERS, SYSTEM_FONTS, TRACKS, dayStart,
} from './data';

type Handlers = { [C in CommandName]: (args: ArgsOf<C>) => ResultOf<C> | Promise<ResultOf<C>> };

/** Comparable form of a shortcut: "ctrl + Shift+K" and "Ctrl+Shift+K" are the same keys. */
function hotkeyKeys(text: string): string {
  return text.replace(/\s+/g, '').toLowerCase();
}

/** Events that are relayed to other open pages (settings ↔ island). */
const SHARED_EVENTS = new Set<EventName>([
  'config://changed', 'theme://user-changed', 'calendar://accounts', 'calendar://changed', 'break://state', 'break://finished',
]);

const KEYS = {
  settings: 'rice-mock-settings',
  themes: 'rice-mock-themes',
  accounts: 'rice-mock-accounts',
  break: 'rice-mock-break',
};

const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));

function fail(code: BackendError['code'], message: string): never {
  throw { code, message } satisfies BackendError;
}

function load<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    return raw === null ? fallback : (JSON.parse(raw) as T);
  } catch {
    return fallback;
  }
}

function save(key: string, value: unknown): void {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Storage may be unavailable; the mock then simply forgets.
  }
}

function walk(value: number, min: number, max: number, step: number): number {
  return Math.min(max, Math.max(min, value + (Math.random() - 0.5) * 2 * step));
}

/** The simulated backend. */
export class MockBackend implements Transport {
  readonly kind = 'mock' as const;

  /** Fired when the frontend asks to open a URI (the lab shows a toast). */
  readonly onShellOpen = new Emitter<string>();

  private readonly listeners = new Map<EventName, Set<(payload: unknown) => void>>();
  private readonly channel: BroadcastChannel | null =
    typeof BroadcastChannel === 'undefined' ? null : new BroadcastChannel('rice-mock');

  private settings: StoredSettings = load(KEYS.settings, {});
  private userThemes: UserTheme[] = load(KEYS.themes, []);
  private accounts: CalendarAccount[] = load<CalendarAccount[] | null>(KEYS.accounts, null) ?? [this.demoAccount()];

  private track = 0;
  private playing = true;
  private position = 84;
  private positionAt = Date.now();

  private audio: AudioState = {
    volume: 0.62, muted: false, micMuted: false, micAvailable: true,
    device: { id: 'xm5', name: 'WH-1000XM5', kind: 'bluetooth' },
    devices: [
      { id: 'xm5', name: 'WH-1000XM5', kind: 'bluetooth' },
      { id: 'speakers', name: 'Realtek Lautsprecher', kind: 'speakers' },
      { id: 'hdmi', name: 'LG UltraGear (HDMI)', kind: 'hdmi' },
    ],
  };
  private autostart: AutostartState = { enabled: true, supported: true };
  private display: DisplayState = { brightness: 0.7, nightLight: false };
  // An update is waiting, so the power menu shows its "Update and …" entries in the browser too.
  private power: PowerState = { battery: 0.82, charging: false, energySaver: false, energySaverSupported: true, updatePending: true };
  private network: NetworkState = {
    wifi: { available: true, enabled: true, connected: NETWORKS[0]!, permission: 'granted' },
    airplane: false,
    hotspot: { supported: true, enabled: false },
  };
  private bluetooth: BluetoothState = { available: true, enabled: true, devices: DEVICES.map((d) => ({ ...d })) };
  private notifications: NotificationsState = {
    permission: 'granted',
    items: INITIAL_NOTIFICATIONS.map(({ minutesAgo, ...n }, i) => ({
      ...n, id: `n${i}`, time: new Date(Date.now() - minutesAgo * 60000).toISOString(),
    })),
  };
  private pool = 0;
  private agentRequests: AgentRequest[] = [];
  private agentIntegrations: AgentIntegration[] = [
    { id: 'claude', available: true, connected: false },
    { id: 'opencode', available: true, connected: false },
    { id: 'pi', available: false, connected: false },
  ];
  private agentPool = 0;
  private launcherApps = LAUNCHER_APPS.map((app) => ({ ...app }));
  /** Shortcuts another program holds (normalised, see `debug.takeHotkey`). */
  private hotkeysTaken = new Set<string>();
  /** Smart search: whether "Emberwick" is installed, and the folders shared with rice. */
  private smartInstalled = true;
  private smartFolders: SmartFolder[] = SMART_FOLDERS.map((folder) => ({ ...folder, content: [...folder.content] }));
  private clips: Array<MockClip & { id: string; time: string }> = CLIPBOARD.map(({ minutesAgo, ...clip }, i) => ({
    ...clip, id: `c${i}`, time: new Date(Date.now() - minutesAgo * 60000).toISOString(),
  }));
  private clipPool = 0;
  private shots = SCREENSHOTS.map(({ minutesAgo, ...shot }) => ({ ...shot, time: new Date(Date.now() - minutesAgo * 60000).toISOString() }));
  private statusPool = 0;
  /** The page stands in for the screen: pointer moves are the cursor. */
  private cursorListener: ((e: PointerEvent) => void) | null = null;
  private tasks: Task[] = initialTasks();
  private extraEvents: CalendarEvent[] = [];
  private processes: ProcessInfo[] = PROCESSES.map((p) => ({ ...p }));
  private sample = { cpu: 18, gpu: 9, down: 900_000, up: 120_000, mem: 11.4 * 1024 ** 3 };
  private systemTimer: ReturnType<typeof setInterval> | null = null;
  private systemSubscribers = 0;
  private occlusion: Occlusion = { occluded: false, fullscreen: false };
  private away = false;
  private watching = false;
  private edge = false;
  private hitRects: Rect[] = [];
  private wallpaperUrl = WALLPAPERS[0]!.url;

  constructor() {
    this.channel?.addEventListener('message', (e: MessageEvent<{ event: EventName; payload: unknown }>) => {
      this.syncFromChannel(e.data.event, e.data.payload);
      this.deliver(e.data.event, e.data.payload);
    });
    setInterval(() => this.tickMedia(), 1000);
    if (typeof window !== 'undefined') {
      window.addEventListener('resize', () => this.emit('system://wallpaper', this.wallpaper()));
      document.addEventListener('mousemove', (e) => this.trackEdge(e));
    }
  }

  // ── Transport ───────────────────────────────────────────────────────────

  async invoke<C extends CommandName>(command: C, ...args: InvokeArgs<C>): Promise<ResultOf<C>> {
    await sleep(12);
    const handler = this.handlers[command] as (a: ArgsOf<C>) => ResultOf<C> | Promise<ResultOf<C>>;
    return structuredClone(await handler(args[0] as ArgsOf<C>));
  }

  listen<E extends EventName>(event: E, handler: (payload: Events[E]) => void): () => void {
    let set = this.listeners.get(event);
    if (!set) {
      set = new Set();
      this.listeners.set(event, set);
    }
    const fn = handler as (payload: unknown) => void;
    set.add(fn);
    return () => set.delete(fn);
  }

  private emit<E extends EventName>(event: E, payload: Events[E]): void {
    const copy = structuredClone(payload);
    this.deliver(event, copy);
    if (SHARED_EVENTS.has(event)) {
      this.channel?.postMessage({ event, payload: copy });
    }
  }

  private deliver(event: EventName, payload: unknown): void {
    for (const fn of this.listeners.get(event) ?? []) {
      fn(payload);
    }
  }

  private syncFromChannel(event: EventName, payload: unknown): void {
    if (event === 'config://changed') {
      this.settings = payload as StoredSettings;
    } else if (event === 'theme://user-changed') {
      this.userThemes = payload as UserTheme[];
    } else if (event === 'calendar://accounts') {
      this.accounts = payload as CalendarAccount[];
    } else if (event === 'break://state') {
      this.setBreak(payload as BreakOverlay | null);
    }
  }

  /** Break state is shared through storage so a frame loaded later can read it. */
  private setBreak(overlay: BreakOverlay | null): void {
    save(KEYS.break, overlay);
  }

  // ── Command handlers (must cover the whole contract) ────────────────────

  private readonly handlers: Handlers = {
    app_info: () => ({ version: '0.1.0', themesDir: '%APPDATA%\\rice\\themes', configDir: '%APPDATA%\\rice' }),
    app_autostart_get: () => this.autostart,
    app_autostart_set: async ({ enabled }) => {
      await sleep(150);
      this.autostart = { ...this.autostart, enabled };
      return this.autostart;
    },
    app_quit: () => {
      // A browser tab cannot quit the app; only log the request.
      console.info('[mock] app_quit');
    },
    app_tray_labels: () => {
      // A browser has no tray icon.
    },

    config_get: () => this.settings,
    hotkey_status: () => this.hotkeyStatus(),
    hotkey_retry: () => {
      const status = this.hotkeyStatus();
      this.emit('hotkeys://status', status);
      return status;
    },
    config_set: ({ patch }) => {
      const recording = this.recording();
      const hotkeys = JSON.stringify(this.hotkeyStatus());
      this.settings = applyPatch(this.settings, patch);
      save(KEYS.settings, this.settings);
      this.emit('config://changed', this.settings);
      // Like the backend: the shortcuts are registered again and report how that went.
      if (JSON.stringify(this.hotkeyStatus()) !== hotkeys || patch.island?.hotkey !== undefined || patch.island?.launcherHotkey !== undefined) {
        this.emit('hotkeys://status', this.hotkeyStatus());
      }
      // Like the backend: switching the history off forgets it.
      if (recording && !this.recording()) {
        this.clips = [];
        this.emit('clipboard://changed', []);
      }
      return this.settings;
    },

    theme_list_user: () => this.userThemes,
    theme_save_user: ({ id, manifest, css }) => {
      const theme: UserTheme = { id, manifest, css };
      this.userThemes = [...this.userThemes.filter((t) => t.id !== id), theme];
      save(KEYS.themes, this.userThemes);
      this.emit('theme://user-changed', this.userThemes);
      return theme;
    },
    theme_delete_user: ({ id }) => {
      this.userThemes = this.userThemes.filter((t) => t.id !== id);
      save(KEYS.themes, this.userThemes);
      this.emit('theme://user-changed', this.userThemes);
    },

    system_appearance: () => this.appearance(),
    system_wallpaper: () => this.wallpaper(),
    system_fonts: () => SYSTEM_FONTS,
    system_monitors: () => [
      { index: 0, name: 'LG UltraGear 27GP850', primary: true, width: 2560, height: 1440 },
      { index: 1, name: 'Dell P2419H', primary: false, width: 1920, height: 1080 },
    ],

    island_configure: () => undefined,
    island_set_hit_regions: ({ rects }) => {
      this.hitRects = rects;
    },
    island_set_expanded: () => undefined,
    launcher_apps: async () => {
      await sleep(250);
      return this.launcherApps.map(({ id, name, launches }) => ({ id, name, launches }));
    },
    launcher_icon: async ({ id }) => {
      await sleep(40);
      return (this.launcherApps.find((app) => app.id === id) ?? fail('not_found', `no app ${id}`)).icon;
    },
    launcher_launch: ({ id }) => {
      const app = this.launcherApps.find((a) => a.id === id) ?? fail('not_found', `no app ${id}`);
      app.launches += 1;
      console.info(`[mock] launch ${app.name}`);
    },
    smart_status: async () => {
      if (!this.smartConnected()) {
        return { state: 'off', folders: [], problem: null };
      }
      await sleep(120);
      return this.smartInstalled
        ? { state: 'ready', folders: this.smartFolders.map((folder) => ({ ...folder, content: [...folder.content] })), problem: null }
        : { state: 'not_installed', folders: [], problem: null };
    },
    smart_search: async ({ query }) => {
      const words = query.trim().toLowerCase().split(/\s+/).filter((word) => word.length >= 3);
      if (!this.smartConnected() || !this.smartInstalled || words.length === 0) {
        return [];
      }
      // Meaning is simulated by keyword lists; the delay is that of loaded models.
      await sleep(180);
      const shared = (kind: 'note' | 'photo'): boolean => this.smartFolders.some((folder) => folder.content.includes(kind === 'note' ? 'notes' : 'photos'));
      return SMART_CORPUS.filter((entry) => shared(entry.kind) && words.some((word) => entry.words.includes(word) || entry.title.toLowerCase().includes(word)))
        .map(({ words: _words, preview: _preview, ...result }) => result);
    },
    smart_open: ({ path }) => {
      const entry = SMART_CORPUS.find((e) => e.path === path) ?? fail('not_found', `no result ${path}`);
      console.info(`[mock] open ${entry.title}`);
    },
    smart_thumbnail: async ({ path }) => {
      await sleep(60);
      return (SMART_CORPUS.find((e) => e.path === path) ?? fail('not_found', `no result ${path}`)).preview ?? null;
    },
    smart_add_folder: async ({ kind }) => {
      if (!this.smartConnected() || !this.smartInstalled) {
        fail('not_supported', 'Emberwick is not installed');
      }
      // Picker and consent dialog take a moment; the second folder of a kind is declined, to show that state.
      await sleep(1200);
      const count = this.smartFolders.filter((folder) => folder.content.includes(kind)).length;
      if (count >= 2) {
        fail('access_denied', 'declined in Emberwick');
      }
      const folder: SmartFolder = {
        index: `mock${Date.now().toString(16)}`,
        path: kind === 'notes' ? `C:\\Users\\me\\Documents\\Notizen ${count + 1}` : `C:\\Users\\me\\Pictures\\Album ${count + 1}`,
        content: [kind],
        state: 'queued',
        notes: kind === 'notes' ? 0 : null,
        photos: kind === 'photos' ? 0 : null,
      };
      this.smartFolders = [...this.smartFolders, folder];
      return folder;
    },
    smart_remove_folder: ({ index, kind }) => {
      if (!this.smartConnected()) {
        fail('not_supported', 'smart search is switched off');
      }
      this.smartFolders = this.smartFolders
        .map((folder) => (folder.index === index ? { ...folder, content: folder.content.filter((c) => c !== kind) } : folder))
        .filter((folder) => folder.content.length > 0);
    },
    files_search: async ({ query }) => {
      const words = query.trim().toLowerCase().split(/[\s"'*(),[\]]+/).filter(Boolean);
      if (!resolveSettings(this.settings).launcher.files || query.trim().length < 3 || words.length === 0) {
        return [];
      }
      // Prefix match on the words of the name, as Windows Search does; its answer is quick.
      await sleep(40);
      const nameWords = (name: string): string[] => name.toLowerCase().split(/[\s._\-–]+/);
      return FILE_CORPUS.filter((file) => words.every((word) => nameWords(file.name).some((part) => part.startsWith(word)))).slice(0, 8);
    },
    files_open: ({ path }) => {
      const file = FILE_CORPUS.find((f) => f.path === path) ?? fail('not_found', `no result ${path}`);
      console.info(`[mock] open ${file.name}`);
    },
    clipboard_list: () => this.clipEntries(),
    clipboard_preview: async ({ id }) => {
      await sleep(60);
      return this.clip(id).preview ?? null;
    },
    clipboard_copy: ({ id }) => {
      const clip = this.clip(id);
      this.clips = [{ ...clip, time: new Date().toISOString() }, ...this.clips.filter((c) => c.id !== id)];
      this.emit('clipboard://changed', this.clipEntries());
    },
    clipboard_remove: ({ id }) => {
      this.clips = this.clips.filter((c) => c.id !== id);
      this.emit('clipboard://changed', this.clipEntries());
    },
    clipboard_clear: () => {
      this.clips = [];
      this.emit('clipboard://changed', []);
    },
    clipboard_drag: ({ id }) => {
      const clip = this.clip(id);
      if (clip.kind === 'text' || clip.files.length > 1) {
        fail('not_supported', 'only pictures and single files can be dragged');
      }
      console.info(`[mock] drag ${clip.files[0] ?? 'picture'} out of rice`);
    },
    screenshots_list: () => this.shotList(),
    screenshots_preview: async ({ id }) => {
      await sleep(80);
      return this.shot(id).preview;
    },
    screenshots_copy: ({ id }) => {
      console.info(`[mock] copy ${this.shot(id).id}`);
    },
    screenshots_open: ({ id }) => {
      this.onShellOpen.emit(this.shot(id).id);
    },
    screenshots_open_folder: () => {
      this.onShellOpen.emit('Screenshots');
    },
    screenshots_drag: ({ id }) => {
      console.info(`[mock] drag ${this.shot(id).id} out of rice`);
    },
    island_occlusion: () => this.occlusion,
    island_track_cursor: ({ enabled }) => {
      if (enabled && !this.cursorListener) {
        this.cursorListener = (e) => this.emit('island://cursor', { x: e.clientX, y: e.clientY });
        window.addEventListener('pointermove', this.cursorListener, { passive: true });
      } else if (!enabled && this.cursorListener) {
        window.removeEventListener('pointermove', this.cursorListener);
        this.cursorListener = null;
      }
    },

    window_open_settings: ({ page }) => {
      window.open(`settings.html${page ? `#${page}` : ''}`, 'rice-settings', 'width=1120,height=780');
    },
    shell_open: ({ target }) => {
      console.info(`[mock] shell_open ${target}`);
      this.onShellOpen.emit(target);
    },

    // The lab shows the break window as a full-page frame (see LabApp).
    break_show: (overlay) => {
      this.setBreak(overlay);
      this.emit('break://state', overlay);
    },
    break_hide: () => {
      this.setBreak(null);
      this.emit('break://state', null);
    },
    break_state: () => load<BreakOverlay | null>(KEYS.break, null),
    break_finish: () => {
      this.setBreak(null);
      this.emit('break://state', null);
      this.emit('break://finished', null);
    },

    media_get: () => this.mediaState(),
    media_control: ({ action }) => {
      if (action === 'next' || action === 'previous') {
        this.skip(action === 'next' ? 1 : -1);
      } else {
        this.position = this.currentPosition();
        this.positionAt = Date.now();
        this.playing = action === 'toggle' ? !this.playing : action === 'play';
      }
      this.emit('media://state', this.mediaState());
    },
    media_seek: ({ position }) => {
      this.position = Math.max(0, Math.min(position, TRACKS[this.track]!.duration));
      this.positionAt = Date.now();
      this.emit('media://state', this.mediaState());
    },

    audio_get: () => this.audio,
    audio_set_volume: ({ volume }) => {
      this.audio = { ...this.audio, volume: Math.min(1, Math.max(0, volume)), muted: false };
      this.emit('audio://state', this.audio);
    },
    audio_set_muted: ({ muted }) => {
      this.audio = { ...this.audio, muted };
      this.emit('audio://state', this.audio);
    },
    audio_set_device: ({ id }) => {
      const device = this.audio.devices.find((d) => d.id === id) ?? fail('not_found', `no device ${id}`);
      this.audio = { ...this.audio, device };
      this.emit('audio://state', this.audio);
    },
    audio_set_mic_muted: ({ muted }) => {
      this.audio = { ...this.audio, micMuted: muted };
      this.emit('audio://state', this.audio);
    },

    display_get: () => this.display,
    display_set_brightness: ({ value }) => {
      this.display = { ...this.display, brightness: Math.min(1, Math.max(0, value)) };
      this.emit('display://state', this.display);
    },
    display_set_night_light: ({ enabled }) => {
      this.display = { ...this.display, nightLight: enabled };
      this.emit('display://state', this.display);
    },

    power_get: () => this.power,
    power_set_energy_saver: ({ enabled }) => {
      this.power = { ...this.power, energySaver: enabled };
      this.emit('power://state', this.power);
    },
    power_action: ({ action }) => {
      console.info(`[mock] power_action ${action}`);
      this.onShellOpen.emit(`power:${action}`);
    },

    network_get: () => this.network,
    network_scan: async () => {
      if (!this.network.wifi.enabled) {
        return [];
      }
      if (this.network.wifi.permission !== 'granted') {
        fail('permission_required', 'location access required for Wi-Fi scans');
      }
      await sleep(1400);
      const list = NETWORKS.filter((n) => n.ssid !== this.network.wifi.connected?.ssid)
        .map((n) => ({ ...n, signal: Math.max(1, Math.min(4, n.signal + Math.round(Math.random() - 0.4))) }));
      this.emit('network://scan', list);
      return list;
    },
    network_set_wifi: ({ enabled }) => {
      this.network = {
        ...this.network,
        airplane: enabled ? false : this.network.airplane,
        wifi: { ...this.network.wifi, enabled, connected: enabled ? NETWORKS[0]! : null },
      };
      this.emit('network://state', this.network);
    },
    network_connect: async ({ ssid, key }) => {
      const target: WifiNetwork = NETWORKS.find((n) => n.ssid === ssid) ?? fail('not_found', `unknown network ${ssid}`);
      await sleep(1500);
      if (target.secure && !target.known && (!key || key.length < 8 || /^(falsch|wrong)/i.test(key))) {
        return { ok: false, error: 'wrong_key' };
      }
      this.network = { ...this.network, wifi: { ...this.network.wifi, connected: { ...target, known: true } } };
      this.emit('network://state', this.network);
      return { ok: true };
    },
    network_disconnect: () => {
      this.network = { ...this.network, wifi: { ...this.network.wifi, connected: null } };
      this.emit('network://state', this.network);
    },
    network_set_airplane: ({ enabled }) => {
      this.network = {
        ...this.network,
        airplane: enabled,
        wifi: { ...this.network.wifi, enabled: !enabled, connected: enabled ? null : NETWORKS[0]! },
      };
      this.bluetooth = { ...this.bluetooth, enabled: !enabled };
      this.emit('network://state', this.network);
      this.emit('bluetooth://state', this.bluetooth);
    },
    network_set_hotspot: ({ enabled }) => {
      this.network = { ...this.network, hotspot: { ...this.network.hotspot, enabled } };
      this.emit('network://state', this.network);
    },

    bluetooth_get: () => this.bluetooth,
    bluetooth_set_enabled: ({ enabled }) => {
      this.bluetooth = {
        ...this.bluetooth,
        enabled,
        devices: this.bluetooth.devices.map((d) => ({ ...d, connected: enabled && d.connected })),
      };
      this.emit('bluetooth://state', this.bluetooth);
    },
    bluetooth_connect: async ({ id }) => {
      await sleep(1300);
      const device = this.bluetooth.devices.find((d) => d.id === id) ?? fail('not_found', `no device ${id}`);
      if (!device.canConnect) {
        return { ok: false, error: 'failed' };
      }
      this.setDevice(id, { connected: true, battery: device.battery ?? 0.4 + Math.random() * 0.55 });
      return { ok: true };
    },
    bluetooth_disconnect: async ({ id }) => {
      await sleep(700);
      this.setDevice(id, { connected: false });
    },

    notifications_get: () => this.notifications,
    notifications_request_access: async () => {
      await sleep(400);
      this.notifications = { ...this.notifications, permission: 'granted' };
      this.emit('notifications://state', this.notifications);
      return 'granted' as const;
    },
    notifications_dismiss: ({ id }) => {
      this.notifications = { ...this.notifications, items: this.notifications.items.filter((n) => n.id !== id) };
      this.emit('notifications://removed', { id });
    },
    notifications_open: ({ id }) => {
      const item = this.notifications.items.find((n) => n.id === id) ?? fail('not_found', `no notification ${id}`);
      // The browser cannot start apps; it only logs which one Windows would open.
      console.info(`[mock] open ${item.appName}`);
      this.notifications = { ...this.notifications, items: this.notifications.items.filter((n) => n.id !== id) };
      this.emit('notifications://removed', { id });
    },
    notifications_clear: () => {
      const ids = this.notifications.items.map((n) => n.id);
      this.notifications = { ...this.notifications, items: [] };
      for (const id of ids) {
        this.emit('notifications://removed', { id });
      }
    },

    agents_pending: () => this.agentRequests,
    agents_respond: ({ id, decision }) => {
      const request = this.agentRequests.find((r) => r.id === id) ?? fail('not_found', `no request ${id}`);
      console.info(`[mock] ${decision}: ${request.tool} ${request.detail}`);
      this.agentRequests = this.agentRequests.filter((r) => r.id !== id);
      this.emit('agents://resolved', { id });
    },
    agents_list: () => this.agentIntegrations,
    actions_done: ({ id, outcome }) => {
      console.info(`[mock] action ${id}: ${outcome}`);
    },
    agents_connect: async ({ id }) => this.setAgentConnected(id, true),
    agents_disconnect: async ({ id }) => this.setAgentConnected(id, false),

    calendar_accounts: () => this.accounts,
    calendar_add_account: async ({ name, url, user, password }) => {
      await sleep(1600);
      if (!/^https?:\/\//i.test(url) || /offline/i.test(url)) {
        fail('network', 'server not reachable');
      }
      if (!user || /^(falsch|wrong)/i.test(password)) {
        fail('auth_failed', 'wrong user name or app password');
      }
      const account: CalendarAccount = { ...this.demoAccount(), name: name || 'Nextcloud', url, user };
      this.setAccounts([account]);
      this.emit('calendar://changed', null);
      return account;
    },
    calendar_remove_account: ({ id }) => {
      this.setAccounts(this.accounts.filter((a) => a.id !== id));
      this.emit('calendar://changed', null);
    },
    calendar_set_enabled: ({ calendarId, enabled }) => {
      this.setAccounts(this.accounts.map((a) => ({
        ...a, calendars: a.calendars.map((c) => (c.id === calendarId ? { ...c, enabled } : c)),
      })));
      this.emit('calendar://changed', null);
    },
    calendar_sync: async () => {
      this.setAccounts(this.accounts.map((a) => ({ ...a, status: 'syncing' })));
      await sleep(1200);
      this.setAccounts(this.accounts.map((a) => ({ ...a, status: 'ok', lastSync: new Date().toISOString() })));
      this.emit('calendar://changed', null);
    },
    calendar_events: ({ from, to }) => {
      if (!this.accounts.length) {
        return [];
      }
      const enabled = new Set(this.enabledCalendars());
      const out: CalendarEvent[] = [];
      for (let d = dayStart(new Date(from)); d < new Date(to); d = dayStart(d, 1)) {
        out.push(...eventsOfDay(d));
      }
      out.push(...this.extraEvents);
      return out
        .filter((e) => enabled.has(e.calendarId) && e.end > from && e.start < to)
        .sort((a, b) => a.start.localeCompare(b.start));
    },

    tasks_list: () => {
      const enabled = new Set(this.enabledCalendars());
      return this.accounts.length ? this.tasks.filter((t) => enabled.has(t.calendarId)) : [];
    },
    tasks_create: ({ calendarId, title, due }) => {
      const task: Task = { id: `t${Date.now()}`, calendarId, title, due, done: false, completedAt: null };
      this.tasks = [task, ...this.tasks];
      this.emit('tasks://changed', null);
      return task;
    },
    tasks_update: ({ id, patch }) => {
      const current = this.tasks.find((t) => t.id === id) ?? fail('not_found', `no task ${id}`);
      const next: Task = {
        ...current,
        ...patch,
        completedAt: patch.done === undefined ? current.completedAt : patch.done ? new Date().toISOString() : null,
      };
      this.tasks = this.tasks.map((t) => (t.id === id ? next : t));
      this.emit('tasks://changed', null);
      return next;
    },
    tasks_delete: ({ id }) => {
      this.tasks = this.tasks.filter((t) => t.id !== id);
      this.emit('tasks://changed', null);
    },

    system_subscribe: ({ intervalMs }) => {
      this.systemSubscribers += 1;
      if (!this.systemTimer) {
        this.emit('system://sample', this.nextSample());
        this.systemTimer = setInterval(() => this.emit('system://sample', this.nextSample()), Math.max(250, intervalMs));
      }
    },
    system_unsubscribe: () => {
      this.systemSubscribers = Math.max(0, this.systemSubscribers - 1);
      if (!this.systemSubscribers && this.systemTimer) {
        clearInterval(this.systemTimer);
        this.systemTimer = null;
      }
    },
    system_processes: ({ limit }) => {
      this.processes = this.processes.map((p) => ({
        ...p, cpu: walk(p.cpu, 0, 40, 0.9), memoryBytes: walk(p.memoryBytes, 4e6, 4e9, 2.5e7),
      }));
      return this.processes.slice(0, limit);
    },
    system_kill: async ({ pid }) => {
      await sleep(250);
      const proc = this.processes.find((p) => p.pid === pid) ?? fail('not_found', `no process ${pid}`);
      if (proc.name === 'System' || proc.name === 'explorer.exe') {
        fail('access_denied', 'process is elevated');
      }
      this.processes = this.processes.filter((p) => p.pid !== pid);
    },
  };

  // ── Lab hooks ───────────────────────────────────────────────────────────

  private async setAgentConnected(id: AgentIntegration['id'], connected: boolean): Promise<AgentIntegration> {
    await sleep(250);
    const integration = this.agentIntegrations.find((i) => i.id === id) ?? fail('not_found', `unknown agent ${id}`);
    const next = { ...integration, connected };
    this.agentIntegrations = this.agentIntegrations.map((i) => (i.id === id ? next : i));
    return next;
  }

  /** Simulated system events, triggered from the lab. */
  readonly debug = {
    /** A coding agent asks for permission. */
    agentRequest: (): void => {
      const template = AGENT_REQUESTS[this.agentPool % AGENT_REQUESTS.length]!;
      this.agentPool += 1;
      const request: AgentRequest = { ...template, id: `a${Date.now()}`, time: new Date().toISOString() };
      this.agentRequests = [...this.agentRequests, request];
      this.emit('agents://request', request);
    },
    /** A coding agent finished or waits for input. */
    agentStatus: (): void => {
      const template = AGENT_STATUS[this.statusPool % AGENT_STATUS.length]!;
      this.statusPool += 1;
      this.emit('agents://status', { ...template, time: new Date().toISOString() });
    },
    pushNotification: (): void => {
      const template = NOTIFICATION_POOL[this.pool % NOTIFICATION_POOL.length]!;
      this.pool += 1;
      const n: AppNotification = { ...template, id: `n${Date.now()}`, time: new Date().toISOString() };
      this.notifications = { ...this.notifications, items: [n, ...this.notifications.items] };
      this.emit('notifications://posted', n);
    },
    changeVolume: (delta: number): void => {
      this.audio = { ...this.audio, volume: Math.min(1, Math.max(0, this.audio.volume + delta)), muted: false };
      this.emit('audio://state', this.audio);
    },
    changeBrightness: (delta: number): void => {
      const current = this.display.brightness ?? 0.5;
      this.display = { ...this.display, brightness: Math.min(1, Math.max(0, current + delta)) };
      this.emit('display://state', this.display);
    },
    togglePlay: (): void => {
      void this.invoke('media_control', { sessionId: null, action: 'toggle' });
    },
    nextTrack: (): void => {
      void this.invoke('media_control', { sessionId: null, action: 'next' });
    },
    toggleCharging: (): void => {
      this.power = { ...this.power, charging: !this.power.charging };
      this.emit('power://state', this.power);
    },
    /** Locks or unlocks the "PC" (`system://presence`). */
    toggleAway: (): void => {
      this.away = !this.away;
      this.emit('system://presence', { away: this.away, since: new Date().toISOString() });
    },
    /** Another program triggers an action, like `rice.exe --action pomodoro.start`. */
    /** Something is copied (text, picture, file in turn). */
    copy: (): void => {
      if (!this.recording()) {
        return;
      }
      const template = CLIP_POOL[this.clipPool % CLIP_POOL.length]!;
      this.clipPool += 1;
      this.clips = [{ ...template, id: `c${Date.now()}`, time: new Date().toISOString() }, ...this.clips];
      this.emit('clipboard://changed', this.clipEntries());
    },
    /** Win+PrtScn: a screenshot lands in the folder. */
    screenshot: (): void => {
      const now = new Date();
      const stamp = now.toISOString().replace(/[-:]/g, '').replace('T', ' ').slice(0, 15);
      const shot = { id: `Screenshot ${stamp}.png`, time: now.toISOString(), preview: WALLPAPERS[this.shots.length % WALLPAPERS.length]?.url ?? null };
      this.shots = [shot, ...this.shots.filter((s) => s.id !== shot.id)];
      this.emit('screenshots://changed', this.shotList());
      this.emit('screenshots://added', { id: shot.id, time: shot.time });
    },
    /** The launcher hotkey was pressed. */
    launcherHotkey: (): void => {
      this.emit('island://launcher', null);
    },
    /** Another program takes a shortcut (e.g. "Alt+Space"), or lets all go (null). */
    takeHotkey: (accelerator: string | null): void => {
      this.hotkeysTaken = new Set(accelerator === null ? [] : [hotkeyKeys(accelerator)]);
    },
    /** Simulates Emberwick being installed or not (smart search). */
    setSmartInstalled: (installed: boolean): void => {
      this.smartInstalled = installed;
    },
    runAction: (action: RiceAction, minutes?: number): void => {
      this.emit('actions://run', { id: `x${Date.now()}`, action, minutes });
    },
    /** Starts or stops a "film" in full screen (`system://watching`). */
    toggleWatching: (): void => {
      this.watching = !this.watching;
      this.emit('system://watching', { watching: this.watching, since: new Date().toISOString() });
    },
    /** Adds an event that starts in five minutes, so a reminder fires. */
    addSoonEvent: (): void => {
      const start = new Date(Date.now() + 5 * 60000);
      this.extraEvents = [{
        id: `soon${Date.now()}`, calendarId: 'work', title: 'Abstimmung Tauri-Backend', location: 'Teams',
        allDay: false, start: start.toISOString(), end: new Date(start.getTime() + 30 * 60000).toISOString(),
      }];
      this.emit('calendar://changed', null);
    },
    setOccluded: (occluded: boolean): void => {
      this.occlusion = { ...this.occlusion, occluded };
      this.emit('island://occlusion', this.occlusion);
    },
    setWallpaper: (url: string): void => {
      this.wallpaperUrl = url;
      this.emit('system://wallpaper', this.wallpaper());
    },
    setWifiPermission: (granted: boolean): void => {
      this.network = { ...this.network, wifi: { ...this.network.wifi, permission: granted ? 'granted' : 'location_required' } };
      this.emit('network://state', this.network);
    },
  };

  // ── Internals ───────────────────────────────────────────────────────────

  private recording(): boolean {
    return resolveSettings(this.settings).clipboard.history;
  }

  /** What registering the two shortcuts gives, as the backend reports it. */
  private hotkeyStatus(): HotkeyStatus {
    const island = resolveSettings(this.settings).island;
    const launcherKeys = island.launcherHotkeyEnabled ? hotkeyKeys(island.launcherHotkey) : '';
    const state = (text: string, enabled: boolean, rice: string): HotkeyState => {
      const keys = enabled ? hotkeyKeys(text) : '';
      if (keys === '') {
        return 'off';
      }
      if (!/^((ctrl|control|alt|shift|super|meta|cmd|commandorcontrol)\+)+[a-z0-9]+$/.test(keys)) {
        return 'invalid';
      }
      if (keys === rice) {
        return 'duplicate';
      }
      return this.hotkeysTaken.has(keys) ? 'taken' : 'active';
    };
    const launcher = state(island.launcherHotkey, island.launcherHotkeyEnabled, '');
    return { launcher, panel: state(island.hotkey, island.hotkeyEnabled, launcher === 'active' ? launcherKeys : '') };
  }

  /** Whether the user connected Emberwick (opt-in), as the real backend checks. */
  private smartConnected(): boolean {
    return resolveSettings(this.settings).launcher.smartSearch;
  }

  private clipEntries(): ClipEntry[] {
    return this.recording() ? this.clips.map(({ preview: _preview, ...entry }) => entry) : [];
  }

  private clip(id: string): MockClip & { id: string; time: string } {
    return this.clips.find((c) => c.id === id) ?? fail('not_found', `no clipboard entry ${id}`);
  }

  private shotList(): Screenshot[] {
    return this.shots.map(({ id, time }) => ({ id, time }));
  }

  private shot(id: string): { id: string; time: string; preview: string | null } {
    return this.shots.find((s) => s.id === id) ?? fail('not_found', `no screenshot ${id}`);
  }

  private demoAccount(): CalendarAccount {
    return {
      id: 'demo', name: 'Nextcloud', url: 'https://cloud.example.org/remote.php/dav', user: 'demo',
      status: 'ok', lastSync: new Date(Date.now() - 2 * 60000).toISOString(),
      calendars: CALENDARS.map((c) => ({ ...c })),
    };
  }

  private setAccounts(accounts: CalendarAccount[]): void {
    this.accounts = accounts;
    save(KEYS.accounts, accounts);
    this.emit('calendar://accounts', accounts);
  }

  private enabledCalendars(): string[] {
    return this.accounts.flatMap((a) => a.calendars.filter((c) => c.enabled).map((c) => c.id));
  }

  private setDevice(id: string, patch: Partial<BluetoothState['devices'][number]>): void {
    this.bluetooth = {
      ...this.bluetooth,
      devices: this.bluetooth.devices.map((d) => (d.id === id ? { ...d, ...patch } : d)),
    };
    this.emit('bluetooth://state', this.bluetooth);
  }

  private appearance(): Appearance {
    const media = (q: string) => typeof matchMedia !== 'undefined' && matchMedia(q).matches;
    return {
      dark: !media('(prefers-color-scheme: light)'),
      accent: '#0078d4',
      reducedMotion: media('(prefers-reduced-motion: reduce)'),
      transparency: true,
    };
  }

  private wallpaper(): WallpaperInfo {
    const width = typeof window === 'undefined' ? 1920 : window.innerWidth;
    const height = typeof window === 'undefined' ? 1080 : window.innerHeight;
    return { url: this.wallpaperUrl, color: '#1d1730', fit: 'fill', monitor: { width, height }, window: { x: 0, y: 0 } };
  }

  private currentPosition(): number {
    const elapsed = this.playing ? (Date.now() - this.positionAt) / 1000 : 0;
    return Math.min(TRACKS[this.track]!.duration, this.position + elapsed);
  }

  private mediaState(): MediaState {
    const t = TRACKS[this.track]!;
    return {
      currentId: 'spotify',
      sessions: [{
        id: 'spotify', appName: 'Spotify', title: t.title, artist: t.artist, album: t.album, artUrl: t.art,
        playing: this.playing, position: this.currentPosition(), positionAt: new Date().toISOString(),
        duration: t.duration, canPrevious: true, canNext: true, canSeek: true,
      }],
    };
  }

  private skip(dir: number): void {
    this.track = (this.track + dir + TRACKS.length) % TRACKS.length;
    this.position = 0;
    this.positionAt = Date.now();
  }

  private tickMedia(): void {
    if (this.playing && this.currentPosition() >= TRACKS[this.track]!.duration) {
      this.skip(1);
      this.emit('media://state', this.mediaState());
    }
  }

  private nextSample(): SystemSample {
    const s = this.sample;
    s.cpu = walk(s.cpu, 3, 92, 9);
    s.gpu = walk(s.gpu, 1, 85, 6);
    s.down = walk(s.down, 10_000, 9_000_000, 700_000);
    s.up = walk(s.up, 8_000, 900_000, 60_000);
    s.mem = walk(s.mem, 8 * 1024 ** 3, 30 * 1024 ** 3, 0.15 * 1024 ** 3);
    return {
      time: new Date().toISOString(),
      cpu: { usage: s.cpu, name: 'AMD Ryzen 7 7800X3D', ghz: 4.7 },
      memory: { usedBytes: s.mem, totalBytes: 32 * 1024 ** 3 },
      gpu: { usage: s.gpu, name: 'NVIDIA GeForce RTX 4070', vramUsedBytes: 2.1 * 1024 ** 3, vramTotalBytes: 12 * 1024 ** 3 },
      network: { downBytesPerSec: s.down, upBytesPerSec: s.up },
    };
  }

  /**
   * Simulates the Windows-side edge detection: pushing the cursor against
   * the top edge near the centre activates, leaving the island area ends it.
   */
  private trackEdge(e: MouseEvent): void {
    const nearTop = e.clientY <= 2 && Math.abs(e.clientX - window.innerWidth / 2) <= 160;
    if (!this.edge && nearTop) {
      this.edge = true;
      this.emit('island://edge', { active: true });
      return;
    }
    if (this.edge && !nearTop) {
      const margin = 32;
      const inside = this.hitRects.some((r) =>
        e.clientX >= r.x - margin && e.clientX <= r.x + r.width + margin && e.clientY <= r.y + r.height + margin);
      if (!inside && e.clientY > 40) {
        this.edge = false;
        this.emit('island://edge', { active: false });
      }
    }
  }
}
