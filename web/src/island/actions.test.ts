import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Settings, SettingsPatch } from '$backend/contract';
import type { Transport } from '$backend/transport';
import { applyPatch, DEFAULT_SETTINGS } from '$backend/settings';
import { listenForActions, runAction } from './actions';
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
  const pomodoro = new PomodoroStore(settings, transport, new TimersStore(settings, patch));
  const emit = (event: string, payload: unknown): void => listeners.get(event)?.(payload);
  return { pomodoro, transport, calls, emit };
}

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

describe('actions', () => {
  it('starts a pomodoro only when none is in progress', () => {
    const { pomodoro } = setup();
    expect(runAction('pomodoro.start', pomodoro)).toBe('done');
    expect(pomodoro.state).toMatchObject({ phase: 'focus', status: 'running' });
    expect(runAction('pomodoro.start', pomodoro)).toBe('unchanged');

    pomodoro.pause();
    expect(runAction('pomodoro.start', pomodoro)).toBe('unchanged');
    expect(pomodoro.state.status).toBe('paused');
  });

  it('pauses, resumes, skips and stops', () => {
    const { pomodoro } = setup();
    expect(runAction('pomodoro.pause', pomodoro)).toBe('unchanged');
    pomodoro.start();
    expect(runAction('pomodoro.pause', pomodoro)).toBe('done');
    expect(runAction('pomodoro.pause', pomodoro)).toBe('unchanged');
    expect(runAction('pomodoro.resume', pomodoro)).toBe('done');
    expect(pomodoro.state.status).toBe('running');
    expect(runAction('pomodoro.skip', pomodoro)).toBe('done');
    expect(pomodoro.state.phase).toBe('short');
    expect(runAction('pomodoro.stop', pomodoro)).toBe('done');
    expect(runAction('pomodoro.stop', pomodoro)).toBe('unchanged');
    expect(runAction('pomodoro.skip', pomodoro)).toBe('unchanged');
  });

  it('answers the backend with what changed', () => {
    const { pomodoro, transport, calls, emit } = setup();
    listenForActions(transport, pomodoro);
    emit('actions://run', { id: 'x1', action: 'pomodoro.start' });
    emit('actions://run', { id: 'x2', action: 'pomodoro.start' });
    const answers = calls.filter(([command]) => command === 'actions_done').map(([, args]) => args);
    expect(answers).toEqual([
      { id: 'x1', outcome: 'done' },
      { id: 'x2', outcome: 'unchanged' },
    ]);
  });
});
