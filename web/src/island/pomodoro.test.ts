import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { PomodoroSettings, Settings, SettingsPatch } from '$backend/contract';
import type { Transport } from '$backend/transport';
import { applyPatch, DEFAULT_SETTINGS } from '$backend/settings';
import { nextPhase, POMODORO_SIGNAL, PomodoroStore } from './pomodoro.svelte';
import { TimersStore } from './timers.svelte';

const MIN = 60_000;

function setup(pomodoro: Partial<PomodoroSettings> = {}) {
  let current: Settings = applyPatch(structuredClone(DEFAULT_SETTINGS), { timers: { pomodoro } });
  const settings = (): Settings => current;
  const patch = (p: SettingsPatch): Promise<void> => {
    current = applyPatch(current, p);
    return Promise.resolve();
  };
  const calls: Array<[string, unknown]> = [];
  const listeners = new Map<string, (payload: unknown) => void>();
  const transport = {
    kind: 'mock',
    invoke: (command: string, args?: unknown) => {
      calls.push([command, args]);
      return Promise.resolve(undefined);
    },
    listen: (event: string, handler: (payload: unknown) => void) => {
      listeners.set(event, handler);
      return () => listeners.delete(event);
    },
  } as unknown as Transport;
  const timers = new TimersStore(settings, patch);
  const store = new PomodoroStore(settings, transport, timers);
  const commands = (): string[] => calls.map(([c]) => c);
  const emit = (event: string, payload: unknown = null): void => listeners.get(event)?.(payload);
  /** The session locks or unlocks; `ago` ms ago (the event may arrive late). */
  const presence = (away: boolean, ago = 0): void => emit('system://presence', { away, since: new Date(Date.now() - ago).toISOString() });
  /** A full-screen app starts or stops playing sound; `ago` ms ago (the backend confirms it late). */
  const watch = (watching: boolean, ago = 0): void => emit('system://watching', { watching, since: new Date(Date.now() - ago).toISOString() });
  return { store, timers, calls, commands, emit, presence, watch };
}

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(new Date(2026, 9, 15, 9, 0, 0));
});

afterEach(() => {
  vi.useRealTimers();
});

describe('pomodoro', () => {
  it('ends every cycle with a long break and starts over', () => {
    expect(nextPhase('focus', 0, 4)).toEqual({ phase: 'short', round: 1 });
    expect(nextPhase('short', 1, 4)).toEqual({ phase: 'focus', round: 1 });
    expect(nextPhase('focus', 3, 4)).toEqual({ phase: 'long', round: 4 });
    expect(nextPhase('long', 4, 4)).toEqual({ phase: 'focus', round: 0 });
  });

  it('starts breaks on its own and waits with a signal before the next focus', () => {
    const { store, timers } = setup({ focusMinutes: 25, shortBreakMinutes: 5, autoStartBreaks: true, autoStartFocus: false });
    store.start();
    expect(store.state).toMatchObject({ phase: 'focus', status: 'running', round: 0 });

    vi.advanceTimersByTime(25 * MIN + 300);
    expect(store.state).toMatchObject({ phase: 'short', status: 'running', round: 1 });
    expect(store.change?.phase).toBe('short');
    expect(timers.ringing).toBeNull();

    vi.advanceTimersByTime(5 * MIN + 300);
    expect(store.state).toMatchObject({ phase: 'focus', status: 'waiting', round: 1 });
    expect(timers.ringing).toMatchObject({ kind: 'pomodoro', id: POMODORO_SIGNAL, label: 'focus' });

    store.startNext();
    expect(timers.ringing).toBeNull();
    expect(store.state).toMatchObject({ phase: 'focus', status: 'running' });
  });

  it('pauses without losing time and skips to the next phase', () => {
    const { store } = setup({ focusMinutes: 25 });
    store.start();
    vi.advanceTimersByTime(10 * MIN);
    store.pause();
    vi.advanceTimersByTime(30 * MIN);
    expect(store.remaining).toBe(15 * MIN);
    store.resume();
    store.skip();
    expect(store.state).toMatchObject({ phase: 'short', status: 'running', round: 1 });
  });

  it('covers the screen during breaks in overlay mode and leaves it from the break window', () => {
    const { store, commands, emit } = setup({ breakMode: 'overlay', autoStartBreaks: true, autoStartFocus: false });
    store.start();
    expect(commands()).not.toContain('break_show');

    store.skip();
    expect(commands().at(-1)).toBe('break_show');

    // The user holds "skip" in the break window.
    emit('break://finished');
    expect(store.state).toMatchObject({ phase: 'focus', status: 'running' });
    expect(commands().at(-1)).toBe('break_hide');
  });

  it('keeps the break window open when the break ends and waits for the user', () => {
    const { store, calls, emit, timers } = setup({ breakMode: 'overlay', shortBreakMinutes: 5, autoStartFocus: false });
    store.start();
    store.skip();
    vi.advanceTimersByTime(5 * MIN + 300);
    const [command, overlay] = calls.at(-1)!;
    expect(command).toBe('break_show');
    expect(overlay).toMatchObject({ remaining: 0 });
    expect(timers.ringing?.kind).toBe('pomodoro');

    emit('break://finished');
    expect(store.state).toMatchObject({ phase: 'focus', status: 'running' });
    expect(timers.ringing).toBeNull();
  });

  it('stops the focus time while the PC is locked and resumes on unlock', () => {
    const { store, presence } = setup({ focusMinutes: 25 });
    store.start();
    vi.advanceTimersByTime(10 * MIN);
    presence(true);
    expect(store.state.status).toBe('paused');
    vi.advanceTimersByTime(60 * MIN);
    presence(false);
    expect(store.state.status).toBe('running');
    expect(store.remaining).toBe(15 * MIN);
  });

  it('counts from the moment the user left when the event arrives late', () => {
    const { store, presence } = setup({ focusMinutes: 25 });
    store.start();
    vi.advanceTimersByTime(10 * MIN);
    // Delivered only after waking up, two minutes after the computer went to sleep.
    presence(true, 2 * MIN);
    expect(store.remaining).toBe(17 * MIN);
  });

  it('lets breaks run while away and holds the next focus until the user is back', () => {
    const { store, presence } = setup({ shortBreakMinutes: 5, autoStartFocus: true });
    store.start();
    store.skip();
    presence(true);
    expect(store.state).toMatchObject({ phase: 'short', status: 'running' });

    vi.advanceTimersByTime(5 * MIN + 300);
    expect(store.state).toMatchObject({ phase: 'focus', status: 'paused' });
    expect(store.remaining).toBe(25 * MIN);

    vi.advanceTimersByTime(10 * MIN);
    presence(false);
    expect(store.state).toMatchObject({ phase: 'focus', status: 'running' });
    expect(store.remaining).toBe(25 * MIN);
  });

  it('keeps a pause made by hand and respects the setting', () => {
    const manual = setup();
    manual.store.start();
    manual.store.pause();
    manual.presence(true);
    manual.presence(false);
    expect(manual.store.state.status).toBe('paused');

    const off = setup({ pauseWhenAway: false });
    off.store.start();
    off.presence(true);
    expect(off.store.state.status).toBe('running');
  });

  it('holds the focus time while a film plays in full screen', () => {
    const { store, watch } = setup({ focusMinutes: 25 });
    store.start();
    vi.advanceTimersByTime(10 * MIN);
    // Confirmed four seconds after the film started.
    watch(true, 4000);
    expect(store.state.status).toBe('paused');
    expect(store.remaining).toBe(15 * MIN + 4000);

    vi.advanceTimersByTime(90 * MIN);
    // Confirmed eight seconds after the film stopped: those count as focus again.
    watch(false, 8000);
    expect(store.state.status).toBe('running');
    expect(store.remaining).toBe(15 * MIN + 4000 - 8000);
  });

  it('resumes only once the user is back and the film is over', () => {
    const { store, presence, watch } = setup();
    store.start();
    watch(true);
    presence(true);
    watch(false);
    expect(store.state.status).toBe('paused');
    presence(false);
    expect(store.state.status).toBe('running');

    const off = setup({ pauseWhileWatching: false });
    off.store.start();
    off.watch(true);
    expect(off.store.state.status).toBe('running');
  });

  it('stops cleanly from anywhere', () => {
    const { store, commands, timers } = setup({ breakMode: 'overlay', autoStartBreaks: false });
    store.start();
    vi.advanceTimersByTime(25 * MIN + 300);
    expect(timers.ringing?.kind).toBe('pomodoro');
    store.stop();
    expect(timers.ringing).toBeNull();
    expect(store.state.status).toBe('idle');
    expect(commands()).not.toContain('break_show');
  });
});
