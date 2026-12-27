import { describe, expect, it } from 'vitest';
import type { SmartResult } from '$backend/contract';
import { groupStarts, noteDetail, smartEligible, smartRows, tabTarget } from './smart';

const TIMER_WORDS = ['timer', 'min'];

const result = (kind: 'note' | 'photo', title: string, extra: Partial<SmartResult> = {}): SmartResult => ({
  kind,
  path: `C:\\Daten\\${title}`,
  title,
  folder: '',
  heading: null,
  snippet: null,
  taken: null,
  ...extra,
});

describe('smartEligible', () => {
  it('asks Emberwick from three characters on, but not for typed timers', () => {
    expect(smartEligible('br', TIMER_WORDS)).toBe(false);
    expect(smartEligible(' brot ', TIMER_WORDS)).toBe(true);
    expect(smartEligible('25 min', TIMER_WORDS)).toBe(false);
    expect(smartEligible('timer 5', TIMER_WORDS)).toBe(false);
    // Not a timer (over a day): notes from 2026 are worth finding.
    expect(smartEligible('2026', TIMER_WORDS)).toBe(true);
  });
});

describe('smartRows', () => {
  it('keeps two notes and three photos, notes first', () => {
    const rows = smartRows([
      result('photo', 'a.jpg'),
      result('note', 'Eins'),
      result('note', 'Zwei'),
      result('note', 'Drei'),
      result('photo', 'b.jpg'),
      result('photo', 'c.jpg'),
      result('photo', 'd.jpg'),
    ]);
    expect(rows.notes.map((r) => r.label)).toEqual(['Eins', 'Zwei']);
    expect(rows.photos.map((r) => r.label)).toEqual(['a.jpg', 'b.jpg', 'c.jpg']);
    expect(rows.photos[0]?.key).toBe('photo:C:\\Daten\\a.jpg');
  });

  it('describes a note by folder, heading and snippet', () => {
    expect(noteDetail(result('note', 'Brot', { folder: 'Rezepte', heading: 'Backen', snippet: 'Über Nacht' }))).toBe('Rezepte › Backen · Über Nacht');
    expect(noteDetail(result('note', 'Brot', { snippet: 'Über Nacht' }))).toBe('Über Nacht');
    expect(noteDetail(result('note', 'Brot'))).toBe('');
  });
});

describe('tabTarget', () => {
  // Four apps, two notes, three photos.
  const starts = groupStarts([4, 2, 3]);

  it('finds the start of each non-empty group', () => {
    expect(starts).toEqual([0, 4, 6]);
    expect(groupStarts([0, 2, 0, 1])).toEqual([0, 2]);
  });

  it('jumps to the next group and wraps around', () => {
    expect(tabTarget(starts, 1, 9, false)).toBe(4);
    expect(tabTarget(starts, 5, 9, false)).toBe(6);
    expect(tabTarget(starts, 8, 9, false)).toBe(0);
  });

  it('goes back to the group start first, then to the previous group', () => {
    expect(tabTarget(starts, 5, 9, true)).toBe(4);
    expect(tabTarget(starts, 4, 9, true)).toBe(0);
    expect(tabTarget(starts, 0, 9, true)).toBe(6);
  });

  it('moves one row when there is only one group', () => {
    expect(tabTarget([0], 2, 4, false)).toBe(3);
    expect(tabTarget([0], 0, 4, true)).toBe(3);
    expect(tabTarget([], 0, 0, false)).toBe(0);
  });
});
