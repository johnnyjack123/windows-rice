/**
 * Notes and photos in the quick search (smart search through Emberwick,
 * opt-in). They only ever join below apps and commands, so a row the user
 * already sees never moves (docs/ui-plan.md §5).
 */
import type { SmartResult } from '$backend/contract';
import { timerMinutes } from './search';

/** Apps and commands at most while notes and photos may join (fixed before they arrive). */
export const APP_LIMIT_WITH_SMART = 4;
/** Notes shown at most. */
export const NOTE_LIMIT = 2;
/** Photos shown at most, as one row of thumbnails. */
export const PHOTO_LIMIT = 3;
/** Pause after the last keystroke before Emberwick is asked. */
export const SMART_DEBOUNCE_MS = 250;
/** A search running this long shows that it is searching. */
export const SMART_SLOW_MS = 300;
/** A search running this long is loading Emberwick's models. */
export const SMART_WARMING_MS = 1500;
/** Shortest query worth asking Emberwick (the backend ignores shorter ones). */
const MIN_QUERY_CHARS = 3;

/** A row of the quick search that comes from the smart search. */
export type SmartRow =
  | { kind: 'note'; key: string; label: string; result: SmartResult }
  | { kind: 'photo'; key: string; label: string; result: SmartResult }
  /** Emberwick did not answer: leads to the settings. */
  | { kind: 'info'; key: string; label: string };

/**
 * Whether a query goes to Emberwick: long enough and not a command such as a
 * typed timer ("25 min").
 *
 * @param query - What the user typed.
 * @param timerWords - Localised words around a timer number.
 * @returns True if the smart search should run.
 */
export function smartEligible(query: string, timerWords: readonly string[]): boolean {
  return query.trim().length >= MIN_QUERY_CHARS && timerMinutes(query, timerWords) === null;
}

/**
 * The rows for Emberwick's results, notes first, each kind within its limit.
 *
 * @param results - Answer of `smart_search`, best first per kind.
 * @returns Note rows and photo rows.
 */
export function smartRows(results: readonly SmartResult[]): { notes: SmartRow[]; photos: SmartRow[] } {
  const row = (result: SmartResult): SmartRow =>
    result.kind === 'photo' ? { kind: 'photo', key: `photo:${result.path}`, label: result.title, result } : { kind: 'note', key: `note:${result.path}`, label: result.title, result };
  return {
    notes: results.filter((r) => r.kind === 'note').slice(0, NOTE_LIMIT).map(row),
    photos: results.filter((r) => r.kind === 'photo').slice(0, PHOTO_LIMIT).map(row),
  };
}

/**
 * The second line of a note: where it lies and what matched, e.g.
 * "Rezepte › Backen · Über Nacht gehen lassen …".
 *
 * @param result - A note.
 * @returns Folder, heading and snippet, as far as known.
 */
export function noteDetail(result: SmartResult): string {
  const place = [result.folder, result.heading].filter(Boolean).join(' › ');
  return [place, result.snippet].filter(Boolean).join(' · ');
}

/**
 * Where each group of rows starts, for Tab / Shift+Tab.
 *
 * @param sizes - Rows per group in order (empty groups are skipped).
 * @returns Start indices of the non-empty groups.
 */
export function groupStarts(sizes: readonly number[]): number[] {
  const starts: number[] = [];
  let index = 0;
  for (const size of sizes) {
    if (size > 0) {
      starts.push(index);
    }
    index += size;
  }
  return starts;
}

/**
 * The row Tab (or Shift+Tab) moves to: the first row of the next (previous)
 * group, wrapping around. With a single group it moves one row.
 *
 * @param starts - Group starts from {@link groupStarts}.
 * @param selected - Selected row.
 * @param count - Rows in total.
 * @param back - Shift+Tab.
 * @returns The new selected row.
 */
export function tabTarget(starts: readonly number[], selected: number, count: number, back: boolean): number {
  if (count === 0) {
    return 0;
  }
  if (starts.length < 2) {
    return (selected + (back ? -1 : 1) + count) % count;
  }
  const current = starts.filter((start) => start <= selected).length - 1;
  if (back) {
    // From inside a group, Shift+Tab first goes to the group's own start.
    const target = starts[current] === selected ? current - 1 : current;
    return starts[(target + starts.length) % starts.length] ?? 0;
  }
  return starts[(current + 1) % starts.length] ?? 0;
}
