import { describe, expect, it, vi } from 'vitest';
import type { LauncherApp } from '$backend/contract';
import { matchScore, search, timerMinutes, type LauncherCommand } from './search';

const app = (name: string, launches = 0): LauncherApp => ({ id: name.toLowerCase().replace(/\s+/g, '.'), name, launches });

const command = (id: string, label: string, keywords = '', pinned = false): LauncherCommand => ({
  id,
  label,
  keywords,
  icon: 'timer',
  pinned,
  run: vi.fn(),
});

describe('matchScore', () => {
  it('ranks prefix over word start over initials over substring over scattered letters', () => {
    const prefix = matchScore('vis', 'Visual Studio Code')!;
    const word = matchScore('stu', 'Visual Studio Code')!;
    const initials = matchScore('vsc', 'Visual Studio Code')!;
    const inside = matchScore('udi', 'Visual Studio Code')!;
    const scattered = matchScore('vsdo', 'Visual Studio Code')!;
    expect(prefix).toBeGreaterThan(word);
    expect(word).toBeGreaterThan(initials);
    expect(initials).toBeGreaterThan(inside);
    expect(inside).toBeGreaterThan(scattered);
    expect(matchScore('xyz', 'Visual Studio Code')).toBeNull();
  });

  it('ignores case and accents and matches several words', () => {
    expect(matchScore('gerat', 'Geräte-Manager')).not.toBeNull();
    expect(matchScore('VIS cod', 'Visual Studio Code')).toBe(80);
    expect(matchScore('firefox', 'Firefox')).toBe(120);
  });

  it('prefers the shorter name for the same prefix', () => {
    expect(matchScore('code', 'Code')!).toBeGreaterThan(matchScore('code', 'Code Insiders')!);
  });
});

describe('search', () => {
  const apps = [app('Firefox', 3), app('Visual Studio Code', 12), app('Terminal'), app('Rechner')];
  const commands = [command('pomodoro', 'Pomodoro starten', 'fokus focus'), command('settings', 'Einstellungen von rice öffnen', 'optionen')];

  it('shows the most started apps without a query, else the commands', () => {
    expect(search('', apps, commands).map((r) => r.label)).toEqual(['Visual Studio Code', 'Firefox']);
    expect(search('', [app('Terminal')], commands).map((r) => r.label)).toEqual(['Pomodoro starten', 'Einstellungen von rice öffnen']);
  });

  it('finds apps and commands by name and keyword', () => {
    expect(search('ter', apps, commands)[0]?.label).toBe('Terminal');
    expect(search('fokus', apps, commands)[0]?.label).toBe('Pomodoro starten');
    expect(search('optionen', apps, commands)[0]?.key).toBe('cmd:settings');
  });

  it('lets frequent apps rise among equal matches only', () => {
    const list = [app('Code Runner'), app('Code Studio', 40)];
    expect(search('code', list, []).map((r) => r.label)).toEqual(['Code Studio', 'Code Runner']);
    // An exact name still beats a much-used prefix match.
    expect(search('code', [app('Code'), app('Code Studio', 40)], [])[0]?.label).toBe('Code');
  });

  it('puts pinned commands first and stops at the limit', () => {
    const pinned = command('timer', 'Timer für 5 Min. starten', '', true);
    expect(search('5', apps, [pinned])[0]?.key).toBe('cmd:timer');
    const many = Array.from({ length: 12 }, (_, i) => app(`App ${i}`));
    expect(search('app', many, [], 7)).toHaveLength(7);
  });
});

describe('timerMinutes', () => {
  const words = ['timer', 'min', 'minuten'];

  it('reads a number alone or with the timer words', () => {
    expect(timerMinutes('25', words)).toBe(25);
    expect(timerMinutes('timer 10', words)).toBe(10);
    expect(timerMinutes('5 Minuten', words)).toBe(5);
  });

  it('rejects other text and lengths outside 1–1440', () => {
    expect(timerMinutes('word 25', words)).toBeNull();
    expect(timerMinutes('0', words)).toBeNull();
    expect(timerMinutes('2000', words)).toBeNull();
    expect(timerMinutes('5 10', words)).toBeNull();
    expect(timerMinutes('timer', words)).toBeNull();
  });
});
