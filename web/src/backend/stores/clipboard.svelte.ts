import type { ClipEntry, Screenshot } from '../contract';
import { Emitter, type Transport } from '../transport';

/** Clipboard history and the newest screenshots, with their previews. */
export class ClipboardStore {
  /** Clipboard history, newest first. */
  entries = $state<ClipEntry[]>([]);
  /** Newest screenshots first. */
  screenshots = $state<Screenshot[]>([]);
  /** Fires when a screenshot was just taken (the island shows it). */
  readonly screenshotTaken = new Emitter<Screenshot>();

  /** Preview requests by key; a promise each, so a preview loads once. */
  private readonly previews = new Map<string, Promise<string | null>>();

  /** @param t - Backend transport. */
  constructor(private readonly t: Transport) {}

  /** Loads both lists and subscribes. */
  async init(): Promise<void> {
    const [entries, screenshots] = await Promise.all([this.t.invoke('clipboard_list'), this.t.invoke('screenshots_list')]);
    this.entries = entries;
    this.screenshots = screenshots;
    this.t.listen('clipboard://changed', (list) => {
      this.entries = list;
      this.prune();
    });
    this.t.listen('screenshots://changed', (list) => {
      this.screenshots = list;
      this.prune();
    });
    this.t.listen('screenshots://added', (shot) => this.screenshotTaken.emit(shot));
  }

  /**
   * Preview of a copied picture (null for text and files, or if Windows has none).
   *
   * @param id - Entry id.
   */
  preview(id: string): Promise<string | null> {
    return this.cached(`c:${id}`, () => this.t.invoke('clipboard_preview', { id }));
  }

  /**
   * Preview of a screenshot; a file written again gets a new one.
   *
   * @param shot - Listed screenshot.
   */
  shotPreview(shot: Screenshot): Promise<string | null> {
    return this.cached(`s:${shot.id}|${shot.time}`, () => this.t.invoke('screenshots_preview', { id: shot.id }));
  }

  /**
   * Puts an entry back on the clipboard; the backend moves it to the top.
   *
   * @param id - Entry id.
   */
  async copy(id: string): Promise<void> {
    await this.t.invoke('clipboard_copy', { id });
  }

  /**
   * Removes one entry.
   *
   * @param id - Entry id.
   */
  async remove(id: string): Promise<void> {
    this.entries = this.entries.filter((e) => e.id !== id);
    await this.t.invoke('clipboard_remove', { id });
  }

  /** Forgets the whole history. */
  async clear(): Promise<void> {
    this.entries = [];
    await this.t.invoke('clipboard_clear');
  }

  /**
   * Starts a native drag of a picture or file; call while the button is down.
   *
   * @param id - Entry id.
   */
  async drag(id: string): Promise<void> {
    await this.t.invoke('clipboard_drag', { id });
  }

  /**
   * Puts a screenshot on the clipboard.
   *
   * @param id - Screenshot id.
   */
  async copyShot(id: string): Promise<void> {
    await this.t.invoke('screenshots_copy', { id });
  }

  /**
   * Opens a screenshot in its default app.
   *
   * @param id - Screenshot id.
   */
  async openShot(id: string): Promise<void> {
    await this.t.invoke('screenshots_open', { id });
  }

  /** Opens the Screenshots folder in Explorer. */
  async openFolder(): Promise<void> {
    await this.t.invoke('screenshots_open_folder');
  }

  /**
   * Starts a native drag of a screenshot file; call while the button is down.
   *
   * @param id - Screenshot id.
   */
  async dragShot(id: string): Promise<void> {
    await this.t.invoke('screenshots_drag', { id });
  }

  /** Whether an entry can be dragged out (pictures and single files). */
  static draggable(entry: ClipEntry): boolean {
    return entry.kind === 'image' || (entry.kind === 'files' && entry.files.length === 1);
  }

  private cached(key: string, load: () => Promise<string | null>): Promise<string | null> {
    let request = this.previews.get(key);
    if (!request) {
      request = load().catch(() => null);
      this.previews.set(key, request);
    }
    return request;
  }

  /** Drops previews of entries and screenshots that are gone. */
  private prune(): void {
    const keep = new Set([
      ...this.entries.map((e) => `c:${e.id}`),
      ...this.screenshots.map((s) => `s:${s.id}|${s.time}`),
    ]);
    for (const key of this.previews.keys()) {
      if (!keep.has(key)) {
        this.previews.delete(key);
      }
    }
  }
}
