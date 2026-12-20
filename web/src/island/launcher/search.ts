/**
 * Ranking of the app launcher: Start menu apps and rice's own commands in one
 * list, best match first.
 */
import type { LauncherApp } from '$backend/contract';

/** Rows the launcher shows at most. */
export const MAX_RESULTS = 7;

/** One of rice's own commands in the launcher. */
export interface LauncherCommand {
  id: string;
  label: string;
  /** Extra words that find it, separated by spaces. */
  keywords: string;
  /** Material Symbols name. */
  icon: string;
  /** Always first (e.g. the timer offered for a typed number). */
  pinned?: boolean;
  run: () => void;
}

/** A row of the launcher. */
export type LauncherItem =
  | { kind: 'app'; key: string; label: string; app: LauncherApp }
  | { kind: 'command'; key: string; label: string; command: LauncherCommand };

/**
 * Lowercase without accents, so typing "gerat" finds "Gerät".
 *
 * @param text - Any text.
 * @returns Its comparable form.
 */
export function normalize(text: string): string {
  return text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
}

const WORD_SPLIT = /[\s\-_.()[\]/\\:,+&]+/;

/**
 * How well `query` matches `text`; null = not at all. Higher is better:
 * whole name > name prefix > word prefixes > initials ("vsc") > substring >
 * letters in order.
 *
 * @param query - What the user typed.
 * @param text - Name to match against.
 * @returns Score or null.
 */
export function matchScore(query: string, text: string): number | null {
  const q = normalize(query).trim();
  const t = normalize(text).trim();
  if (!q || !t) {
    return null;
  }
  if (t === q) {
    return 120;
  }
  if (t.startsWith(q)) {
    // Shorter names first: "Code" before "Code Insiders".
    return 100 - Math.min(t.length - q.length, 20) * 0.25;
  }
  const words = t.split(WORD_SPLIT).filter(Boolean);
  const parts = q.split(WORD_SPLIT).filter(Boolean);
  if (parts.every((part) => words.some((word) => word.startsWith(part)))) {
    return 80;
  }
  if (q.length >= 2 && words.map((word) => word[0]).join('').startsWith(q)) {
    return 70;
  }
  if (t.includes(q)) {
    return 50;
  }
  // Letters in order ("ptshp" → "Photoshop"), fewer gaps first.
  let found = 0;
  let gaps = 0;
  let last = -1;
  for (let i = 0; i < t.length && found < q.length; i++) {
    if (t[i] === q[found]) {
      if (last >= 0 && i > last + 1) {
        gaps++;
      }
      last = i;
      found++;
    }
  }
  return found === q.length && q.length >= 3 ? Math.max(10, 30 - gaps * 4) : null;
}

/** Frequently started apps rise, but never past a clearly better match. */
function usageBoost(launches: number): number {
  return Math.min(Math.log2(1 + launches) * 4, 18);
}

const collator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

const appItem = (app: LauncherApp): LauncherItem => ({ kind: 'app', key: `app:${app.id}`, label: app.name, app });
const commandItem = (command: LauncherCommand): LauncherItem => ({ kind: 'command', key: `cmd:${command.id}`, label: command.label, command });

/**
 * The launcher's rows for a query. Without a query: the most started apps,
 * or rice's commands as long as nothing was started from rice yet.
 *
 * @param query - What the user typed.
 * @param apps - Start menu apps.
 * @param commands - rice's commands for this query.
 * @param limit - Rows at most.
 * @returns Rows, best first.
 */
export function search(query: string, apps: readonly LauncherApp[], commands: readonly LauncherCommand[], limit = MAX_RESULTS): LauncherItem[] {
  if (!query.trim()) {
    const frequent = apps
      .filter((app) => app.launches > 0)
      .sort((a, b) => b.launches - a.launches || collator.compare(a.name, b.name))
      .slice(0, limit);
    return frequent.length > 0 ? frequent.map(appItem) : commands.slice(0, limit).map(commandItem);
  }
  const scored: Array<{ item: LauncherItem; score: number }> = [];
  for (const app of apps) {
    const score = matchScore(query, app.name);
    if (score !== null) {
      scored.push({ item: appItem(app), score: score + usageBoost(app.launches) });
    }
  }
  for (const command of commands) {
    let score = command.pinned ? 200 : matchScore(query, command.label);
    for (const keyword of command.keywords.split(/\s+/)) {
      const hit = matchScore(query, keyword);
      // A keyword hit counts a little less than a hit in the visible name.
      if (hit !== null && hit - 10 > (score ?? -1)) {
        score = hit - 10;
      }
    }
    if (score !== null) {
      scored.push({ item: commandItem(command), score });
    }
  }
  return scored
    .sort((a, b) => b.score - a.score || collator.compare(a.item.label, b.item.label))
    .slice(0, limit)
    .map((entry) => entry.item);
}

/**
 * Minutes of a typed timer ("25", "25 min", "timer 25"), if the query is one.
 *
 * @param query - What the user typed.
 * @param words - Words that may precede or follow the number (localised "timer", "min").
 * @returns Minutes 1–1440, or null.
 */
export function timerMinutes(query: string, words: readonly string[]): number | null {
  const parts = normalize(query).split(/\s+/).filter(Boolean);
  const numbers = parts.filter((part) => /^\d{1,4}$/.test(part));
  const known = new Set(words.map(normalize));
  if (numbers.length !== 1 || !parts.every((part) => part === numbers[0] || known.has(part))) {
    return null;
  }
  const minutes = Number(numbers[0]);
  return minutes >= 1 && minutes <= 1440 ? minutes : null;
}
