import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { RiceAction, Settings, SettingsPatch } from '$backend/contract';
import type { Transport } from '$backend/transport';
import { applyPatch, DEFAULT_SETTINGS } from '$backend/settings';
import { listenForActions, runAction, type ActionTargets } from './actions';
import { PomodoroStore } from './pomodoro.svelte';
import { TimersStore } from './timers.svelte';

function setup() {
  let current: Settings = structuredClone(DEFAULT_SETTINGS);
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
  const pomodoro = new PomodoroStore(settings, transport, timers);
  const media = { current: null as { id: string } | null, control: vi.fn(() => Promise.resolve()) };
  const controller = { toggle: vi.fn(), toggleLauncher: vi.fn() };
  const targets = { pomodoro, timers, media, controller } as unknown as ActionTargets;
  /** Runs one action by name. */
  const run = (action: RiceAction, minutes?: number) => runAction({ action, minutes }, targets);
  const emit = (event: string, payload: unknown): void => listeners.get(event)?.(payload);
  return { pomodoro, timers, media, controller, targets, run, transport, calls, emit };
}

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

describe('actions', () => {
  it('starts a pomodoro only when none is in progress', () => {
    const { pomodoro, run } = setup();
    expect(run('pomodoro.start')).toBe('done');
    expect(pomodoro.state).toMatchObject({ phase: 'focus', status: 'running' });
    expect(run('pomodoro.start')).toBe('unchanged');

    pomodoro.pause();
    expect(run('pomodoro.start')).toBe('unchanged');
    expect(pomodoro.state.status).toBe('paused');
  });

  it('pauses, resumes, skips and stops', () => {
    const { pomodoro, run } = setup();
    expect(run('pomodoro.pause')).toBe('unchanged');
    pomodoro.start();
    expect(run('pomodoro.pause')).toBe('done');
    expect(run('pomodoro.pause')).toBe('unchanged');
    expect(run('pomodoro.resume')).toBe('done');
    expect(pomodoro.state.status).toBe('running');
    expect(run('pomodoro.skip')).toBe('done');
    expect(pomodoro.state.phase).toBe('short');
    expect(run('pomodoro.stop')).toBe('done');
    expect(run('pomodoro.stop')).toBe('unchanged');
    expect(run('pomodoro.skip')).toBe('unchanged');
  });

  it('answers the backend with what changed', () => {
    const { targets, transport, calls, emit } = setup();
    listenForActions(transport, targets);
    emit('actions://run', { id: 'x1', action: 'pomodoro.start' });
    emit('actions://run', { id: 'x2', action: 'pomodoro.start' });
    const answers = calls.filter(([command]) => command === 'actions_done').map(([, args]) => args);
    expect(answers).toEqual([
      { id: 'x1', outcome: 'done' },
      { id: 'x2', outcome: 'unchanged' },
    ]);
  });

  it('toggles the pomodoro with one button', () => {
    const { pomodoro, run } = setup();
    expect(run('pomodoro.toggle')).toBe('done');
    expect(pomodoro.state.status).toBe('running');
    run('pomodoro.toggle');
    expect(pomodoro.state.status).toBe('paused');
    run('pomodoro.toggle');
    expect(pomodoro.state.status).toBe('running');
  });

  it('starts timers, controls music and opens the control centre', () => {
    const { timers, media, controller, run } = setup();
    expect(run('timer.start', 10)).toBe('done');
    expect(timers.active).toHaveLength(1);
    expect(timers.active[0]!.duration).toBe(600_000);
    expect(run('timer.start')).toBe('unchanged');

    // Without a player there is nothing to control.
    expect(run('media.toggle')).toBe('unchanged');
    media.current = { id: 'spotify' };
    expect(run('media.next')).toBe('done');
    expect(media.control).toHaveBeenCalledWith('next');

    expect(run('island.toggle')).toBe('done');
    expect(controller.toggle).toHaveBeenCalledOnce();
    expect(run('launcher.toggle')).toBe('done');
    expect(controller.toggleLauncher).toHaveBeenCalledOnce();
  });
});
