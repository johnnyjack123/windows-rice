/**
 * Further sources of the quick search: files by name (Windows Search index)
 * and notes and photos (smart search through Emberwick, opt-in). Their rows
 * only ever join below apps and commands, in this order: files, notes,
 * photos; a row the user already sees never moves (docs/ui-plan.md §5).
 */
import type { FileResult, SmartResult } from '$backend/contract';
import { timerMinutes } from './search';

/** Apps and commands at most while other rows may join (fixed before they arrive). */
export const APP_LIMIT_WITH_SOURCES = 4;
/** Files shown at most. */
export const FILE_LIMIT = 3;
/** Notes shown at most. */
export const NOTE_LIMIT = 2;
/** Photos shown at most, as one row of thumbnails. */
export const PHOTO_LIMIT = 3;
/** Pause after the last keystroke before the sources are asked. */
export const SOURCE_DEBOUNCE_MS = 250;
/** A search running this long shows that it is searching. */
export const SOURCE_SLOW_MS = 300;
/** Emberwick still searching after this long is loading its models. */
export const SMART_WARMING_MS = 1500;
/** Shortest query worth asking a source (the backend ignores shorter ones). */
const MIN_QUERY_CHARS = 3;

/** A row of the quick search that comes from a further source. */
export type SourceRow =
  | { kind: 'file'; key: string; label: string; result: FileResult }
  | { kind: 'note'; key: string; label: string; result: SmartResult }
  | { kind: 'photo'; key: string; label: string; result: SmartResult }
  /** Emberwick did not answer: leads to the settings. */
  | { kind: 'info'; key: string; label: string };

/**
 * Whether a query goes to the sources: long enough and not a command such as
 * a typed timer ("25 min").
 *
 * @param query - What the user typed.
 * @param timerWords - Localised words around a timer number.
 * @returns True if files, notes and photos should be searched.
 */
export function queryEligible(query: string, timerWords: readonly string[]): boolean {
  return query.trim().length >= MIN_QUERY_CHARS && timerMinutes(query, timerWords) === null;
}

/**
 * The rows for Emberwick's results, notes first, each kind within its limit.
 *
 * @param results - Answer of `smart_search`, best first per kind.
 * @returns Note rows and photo rows.
 */
export function smartRows(results: readonly SmartResult[]): { notes: SourceRow[]; photos: SourceRow[] } {
  const row = (result: SmartResult): SourceRow =>
    result.kind === 'photo' ? { kind: 'photo', key: `photo:${result.path}`, label: result.title, result } : { kind: 'note', key: `note:${result.path}`, label: result.title, result };
  return {
    notes: results.filter((r) => r.kind === 'note').slice(0, NOTE_LIMIT).map(row),
    photos: results.filter((r) => r.kind === 'photo').slice(0, PHOTO_LIMIT).map(row),
  };
}

/**
 * The rows for files found by name, without those Emberwick shows as a note
 * or photo already.
 *
 * @param files - Answer of `files_search`, newest first.
 * @param shown - Notes and photos on screen.
 * @returns At most {@link FILE_LIMIT} file rows.
 */
export function fileRows(files: readonly FileResult[], shown: readonly SourceRow[]): SourceRow[] {
  const taken = new Set(shown.flatMap((row) => (row.kind === 'note' || row.kind === 'photo' ? [row.result.path.toLowerCase()] : [])));
  return files
    .filter((file) => !taken.has(file.path.toLowerCase()))
    .slice(0, FILE_LIMIT)
    .map((result) => ({ kind: 'file', key: `file:${result.path}`, label: result.name, result }));
}

/**
 * The second line of a file: where it lies and when it changed, e.g.
 * "Dokumente › Steuer · 18. Dez. 2026".
 *
 * @param file - A file or folder.
 * @param date - Formats the date of the last change.
 * @returns Location and date, as far as known.
 */
export function fileDetail(file: FileResult, date: (day: Date) => string): string {
  return [file.location, file.modified ? date(new Date(file.modified)) : null].filter(Boolean).join(' · ');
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
