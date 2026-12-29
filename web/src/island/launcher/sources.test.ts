import { describe, expect, it } from 'vitest';
import type { FileResult, SmartResult } from '$backend/contract';
import { FILE_LIMIT, fileDetail, fileRows, groupStarts, noteDetail, queryEligible, smartRows, tabTarget } from './sources';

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

describe('queryEligible', () => {
  it('asks the sources from three characters on, but not for typed timers', () => {
    expect(queryEligible('br', TIMER_WORDS)).toBe(false);
    expect(queryEligible(' brot ', TIMER_WORDS)).toBe(true);
    expect(queryEligible('25 min', TIMER_WORDS)).toBe(false);
    expect(queryEligible('timer 5', TIMER_WORDS)).toBe(false);
    // Not a timer (over a day): notes from 2026 are worth finding.
    expect(queryEligible('2026', TIMER_WORDS)).toBe(true);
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

const file = (name: string, extra: Partial<FileResult> = {}): FileResult => ({
  kind: 'file',
  path: `C:\\Daten\\${name}`,
  name,
  location: 'Dokumente',
  modified: null,
  ...extra,
});

describe('fileRows', () => {
  it('keeps three files and drops those Emberwick already shows', () => {
    const notes = smartRows([result('note', 'Brot.md')]).notes;
    const rows = fileRows([file('brot.MD', { path: 'c:\\daten\\brot.md' }), file('a.pdf'), file('b.pdf'), file('c.pdf'), file('d.pdf')], notes);
    expect(rows.map((r) => r.label)).toEqual(['a.pdf', 'b.pdf', 'c.pdf']);
    expect(rows).toHaveLength(FILE_LIMIT);
    expect(rows[0]?.key).toBe('file:C:\\Daten\\a.pdf');
  });

  it('describes a file by place and date of its last change', () => {
    const day = (date: Date): string => date.toISOString().slice(0, 10);
    expect(fileDetail(file('a.pdf', { location: 'Dokumente › Steuer', modified: '2026-12-18T16:40:00.000+01:00' }), day)).toBe('Dokumente › Steuer · 2026-12-18');
    expect(fileDetail(file('a.pdf', { location: '' }), day)).toBe('');
    expect(fileDetail(file('a.pdf'), day)).toBe('Dokumente');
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
