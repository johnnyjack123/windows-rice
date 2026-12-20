/**
 * State of the app launcher: the query, the Start menu's apps and their icons.
 * Lives as long as the island page, so the next visit shows the apps at once
 * while they are read again.
 */
import { SvelteMap } from 'svelte/reactivity';
import type { LauncherApp } from '$backend/contract';
import type { Transport } from '$backend/transport';

/** The launcher's data and the calls behind it. */
export class LauncherStore {
  query = $state('');
  /** Selected row (may lie past the end; the view clamps it). */
  selected = $state(0);
  apps = $state.raw<LauncherApp[]>([]);
  /** Name of the app that just failed to start. */
  failed = $state<string | null>(null);
  /** Icon per app id; null = Windows has none (letter avatar). */
  readonly icons = new SvelteMap<string, string | null>();
  private readonly pending = new Set<string>();
  private refreshing: Promise<void> | null = null;

  /** @param transport - Backend. */
  constructor(private readonly transport: Transport) {}

  /** Starts a visit: empty field, first row. */
  reset(): void {
    this.query = '';
    this.selected = 0;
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
      this.failed = app.name;
      return false;
    }
    this.failed = null;
    this.apps = this.apps.map((a) => (a.id === app.id ? { ...a, launches: a.launches + 1 } : a));
    return true;
  }
}
