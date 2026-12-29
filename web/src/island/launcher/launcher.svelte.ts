/**
 * State of the quick search: the query, the Start menu's apps and their icons,
 * files found by name and the notes and photos Emberwick found (opt-in).
 * Lives as long as the island page, so the next visit shows the apps at once
 * while they are read again.
 */
import { SvelteMap } from 'svelte/reactivity';
import type { FileResult, LauncherApp, SmartResult } from '$backend/contract';
import type { Transport } from '$backend/transport';
import { SMART_WARMING_MS, SOURCE_DEBOUNCE_MS, SOURCE_SLOW_MS } from './sources';

/** Something the user chose that did not open. */
export interface LaunchFailure {
  name: string;
  /** A file, note or photo (did not open) rather than an app (did not start). */
  file: boolean;
}

/** Which further sources a query goes to. */
export interface SourceAsk {
  /** Files by name (`launcher.files`). */
  files: boolean;
  /** Notes and photos through Emberwick (`launcher.smartSearch`). */
  smart: boolean;
}

/** The launcher's data and the calls behind it. */
export class LauncherStore {
  query = $state('');
  /** Selected row (may lie past the end; the view clamps it). */
  selected = $state(0);
  apps = $state.raw<LauncherApp[]>([]);
  /** What just failed to start or open. */
  failed = $state<LaunchFailure | null>(null);
  /** Icon per app id; null = Windows has none (letter avatar). */
  readonly icons = new SvelteMap<string, string | null>();
  /** Files of the last answer; kept until the next one, so rows do not flicker while typing. */
  files = $state.raw<FileResult[]>([]);
  /** Notes and photos of the last answer; kept like {@link files}. */
  smart = $state.raw<SmartResult[]>([]);
  /** A source is waiting for the pause in typing or for its answer. */
  filesPending = $state(false);
  smartPending = $state(false);
  /** The running search takes longer than {@link SOURCE_SLOW_MS}. */
  slow = $state(false);
  /** Emberwick is still searching after {@link SMART_WARMING_MS} (loading its models). */
  smartWarming = $state(false);
  /** Emberwick did not answer during this visit; it is not asked again until the next one. */
  smartFailed = $state(false);
  /** Photo thumbnails per path; null = Windows has none. */
  readonly thumbnails = new SvelteMap<string, string | null>();
  private readonly pending = new Set<string>();
  private refreshing: Promise<void> | null = null;
  private sourceToken = 0;
  private sourceTimers: Array<ReturnType<typeof setTimeout>> = [];

  /** @param transport - Backend. */
  constructor(private readonly transport: Transport) {}

  /** Starts a visit: empty field, first row, Emberwick may be asked again. */
  reset(): void {
    this.query = '';
    this.selected = 0;
    this.smartFailed = false;
    this.cancelSources();
  }

  /**
   * Asks the further sources once typing pauses. Only the answers to the
   * latest query count. Notes and photos are shown only once the files are in,
   * because they sit below them: no visible row moves.
   *
   * @param query - What the user typed (already checked with `queryEligible`).
   * @param ask - The sources the user switched on.
   */
  searchSources(query: string, ask: SourceAsk): void {
    this.stopSourceTimers();
    const token = ++this.sourceToken;
    const smart = ask.smart && !this.smartFailed;
    if (!ask.files) {
      this.files = [];
    }
    if (!smart) {
      this.smart = [];
    }
    if (!ask.files && !smart) {
      return;
    }
    this.filesPending = ask.files;
    this.smartPending = smart;
    const current = (): boolean => token === this.sourceToken;
    this.sourceTimers.push(
      setTimeout(() => {
        const after = (ms: number, then: () => void): ReturnType<typeof setTimeout> =>
          setTimeout(() => {
            if (current()) {
              then();
            }
          }, ms);
        this.sourceTimers.push(after(SOURCE_SLOW_MS, () => (this.slow = true)));
        const files: Promise<FileResult[]> = ask.files
          ? this.transport.invoke('files_search', { query }).catch((error: unknown) => {
              console.warn('[launcher] file search failed', error);
              return [];
            })
          : Promise.resolve([]);
        const filesDone = files.then((results) => {
          if (current()) {
            this.files = results;
            this.filesPending = false;
          }
        });
        let smartDone: Promise<void> = Promise.resolve();
        if (smart) {
          this.sourceTimers.push(after(SMART_WARMING_MS, () => (this.smartWarming = this.smartPending)));
          smartDone = Promise.all([this.transport.invoke('smart_search', { query }), files])
            .then(([results]) => {
              if (current()) {
                this.smart = results;
              }
            })
            .catch((error: unknown) => {
              console.warn('[launcher] smart search failed', error);
              if (current()) {
                this.smartFailed = true;
                this.smart = [];
              }
            })
            .finally(() => {
              if (current()) {
                this.smartPending = false;
                this.smartWarming = false;
              }
            });
        }
        void Promise.all([filesDone, smartDone]).finally(() => {
          if (current()) {
            this.stopSourceTimers();
          }
        });
      }, SOURCE_DEBOUNCE_MS),
    );
  }

  /** Forgets files, notes and photos and any search still on its way. */
  cancelSources(): void {
    this.sourceToken++;
    this.stopSourceTimers();
    this.files = [];
    this.smart = [];
  }

  private stopSourceTimers(): void {
    this.sourceTimers.forEach(clearTimeout);
    this.sourceTimers = [];
    this.filesPending = false;
    this.smartPending = false;
    this.slow = false;
    this.smartWarming = false;
  }

  /**
   * Opens a file or folder found by name.
   *
   * @param file - File search result.
   * @returns Whether Windows opened it.
   */
  async openFile(file: FileResult): Promise<boolean> {
    try {
      await this.transport.invoke('files_open', { path: file.path });
    } catch (error) {
      console.warn('[launcher] could not open', file.name, error);
      this.failed = { name: file.name, file: true };
      return false;
    }
    this.failed = null;
    return true;
  }

  /**
   * Loads a photo's thumbnail once.
   *
   * @param path - Path from a smart search result.
   */
  loadThumbnail(path: string): void {
    if (this.thumbnails.has(path) || this.pending.has(path)) {
      return;
    }
    this.pending.add(path);
    this.transport
      .invoke('smart_thumbnail', { path })
      .then((url) => this.thumbnails.set(path, url))
      .catch(() => this.thumbnails.set(path, null))
      .finally(() => this.pending.delete(path));
  }

  /**
   * Opens a note or photo with its default app.
   *
   * @param result - Smart search result.
   * @returns Whether Windows opened it.
   */
  async openSmart(result: SmartResult): Promise<boolean> {
    try {
      await this.transport.invoke('smart_open', { path: result.path });
    } catch (error) {
      console.warn('[launcher] could not open', result.title, error);
      this.failed = { name: result.title, file: true };
      return false;
    }
    this.failed = null;
    return true;
  }

  /** Reads the Start menu again; the known apps stay visible meanwhile. */
  refresh(): Promise<void> {
    this.refreshing ??= this.transport
      .invoke('launcher_apps')
      .then((apps) => {
        this.apps = apps;
      })
      .catch((error: unknown) => {
        console.warn('[launcher] could not list the apps', error);
      })
      .finally(() => {
        this.refreshing = null;
      });
    return this.refreshing;
  }

  /**
   * Loads an app's icon once.
   *
   * @param id - App id from the list.
   */
  loadIcon(id: string): void {
    if (this.icons.has(id) || this.pending.has(id)) {
      return;
    }
    this.pending.add(id);
    this.transport
      .invoke('launcher_icon', { id })
      .then((url) => this.icons.set(id, url))
      .catch(() => this.icons.set(id, null))
      .finally(() => this.pending.delete(id));
  }

  /**
   * Starts an app and counts the start right away, so the ranking follows.
   *
   * @param app - App from the list.
   * @returns Whether Windows started it.
   */
  async launch(app: LauncherApp): Promise<boolean> {
    try {
      await this.transport.invoke('launcher_launch', { id: app.id });
    } catch (error) {
      console.warn('[launcher] could not start', app.name, error);
      this.failed = { name: app.name, file: false };
      return false;
    }
    this.failed = null;
    this.apps = this.apps.map((a) => (a.id === app.id ? { ...a, launches: a.launches + 1 } : a));
    return true;
  }
}
