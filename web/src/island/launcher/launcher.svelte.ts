/**
 * State of the quick search: the query, the Start menu's apps and their icons,
 * and the notes and photos Emberwick found (opt-in). Lives as long as the
 * island page, so the next visit shows the apps at once while they are read
 * again.
 */
import { SvelteMap } from 'svelte/reactivity';
import type { LauncherApp, SmartResult } from '$backend/contract';
import type { Transport } from '$backend/transport';
import { SMART_DEBOUNCE_MS, SMART_SLOW_MS, SMART_WARMING_MS } from './smart';

/** Something the user chose that did not open. */
export interface LaunchFailure {
  name: string;
  /** A note or photo (did not open) rather than an app (did not start). */
  file: boolean;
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
  /** Notes and photos of the last answer; kept until the next one, so rows do not flicker while typing. */
  smart = $state.raw<SmartResult[]>([]);
  /** A search is waiting for the pause in typing or for Emberwick's answer. */
  smartPending = $state(false);
  /** The running search takes longer than {@link SMART_SLOW_MS} / {@link SMART_WARMING_MS}. */
  smartSlow = $state(false);
  smartWarming = $state(false);
  /** Emberwick did not answer during this visit; it is not asked again until the next one. */
  smartFailed = $state(false);
  /** Photo thumbnails per path; null = Windows has none. */
  readonly thumbnails = new SvelteMap<string, string | null>();
  private readonly pending = new Set<string>();
  private refreshing: Promise<void> | null = null;
  private smartToken = 0;
  private smartTimers: Array<ReturnType<typeof setTimeout>> = [];

  /** @param transport - Backend. */
  constructor(private readonly transport: Transport) {}

  /** Starts a visit: empty field, first row, Emberwick may be asked again. */
  reset(): void {
    this.query = '';
    this.selected = 0;
    this.smartFailed = false;
    this.cancelSmart();
  }

  /**
   * Asks Emberwick for notes and photos once typing pauses. Only the answer to
   * the latest query counts.
   *
   * @param query - What the user typed (already checked with `smartEligible`).
   */
  searchSmart(query: string): void {
    this.stopSmartTimers();
    const token = ++this.smartToken;
    if (this.smartFailed) {
      return;
    }
    this.smartPending = true;
    this.smartTimers.push(
      setTimeout(() => {
        const after = (ms: number, then: () => void): ReturnType<typeof setTimeout> =>
          setTimeout(() => {
            if (token === this.smartToken) {
              then();
            }
          }, ms);
        this.smartTimers.push(
          after(SMART_SLOW_MS, () => (this.smartSlow = true)),
          after(SMART_WARMING_MS, () => (this.smartWarming = true)),
        );
        this.transport
          .invoke('smart_search', { query })
          .then((results) => {
            if (token === this.smartToken) {
              this.smart = results;
            }
          })
          .catch((error: unknown) => {
            console.warn('[launcher] smart search failed', error);
            if (token === this.smartToken) {
              this.smartFailed = true;
              this.smart = [];
            }
          })
          .finally(() => {
            if (token === this.smartToken) {
              this.stopSmartTimers();
            }
          });
      }, SMART_DEBOUNCE_MS),
    );
  }

  /** Forgets notes and photos and any search still on its way. */
  cancelSmart(): void {
    this.smartToken++;
    this.stopSmartTimers();
    this.smart = [];
  }

  private stopSmartTimers(): void {
    this.smartTimers.forEach(clearTimeout);
    this.smartTimers = [];
    this.smartPending = false;
    this.smartSlow = false;
    this.smartWarming = false;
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
