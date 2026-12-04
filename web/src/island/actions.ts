/**
 * Actions other programs trigger (`rice.exe --action <name>`, docs/AUTOMATION.md).
 * The backend forwards each one as `actions://run` and waits for `actions_done`;
 * when to trigger what is decided outside rice (AutoHotkey, Task Scheduler …).
 */
import type { ActionOutcome, RiceAction } from '$backend/contract';
import type { Transport } from '$backend/transport';
import type { PomodoroStore } from './pomodoro.svelte';

/**
 * Carries out one action.
 *
 * @param action - What another program asked for.
 * @param pomodoro - The island's pomodoro.
 * @returns Whether anything changed.
 */
export function runAction(action: RiceAction, pomodoro: PomodoroStore): ActionOutcome {
  const status = pomodoro.state.status;
  switch (action) {
    case 'pomodoro.start':
      // Only from idle: a running, paused or waiting cycle stays as it is.
      if (status !== 'idle') {
        return 'unchanged';
      }
      pomodoro.start();
      return 'done';
    case 'pomodoro.pause':
      if (status !== 'running') {
        return 'unchanged';
      }
      pomodoro.pause();
      return 'done';
    case 'pomodoro.resume':
      if (status === 'paused') {
        pomodoro.resume();
        return 'done';
      }
      if (status === 'waiting') {
        pomodoro.startNext();
        return 'done';
      }
      return 'unchanged';
    case 'pomodoro.skip':
      if (status === 'idle') {
        return 'unchanged';
      }
      pomodoro.skip();
      return 'done';
    case 'pomodoro.stop':
      if (status === 'idle') {
        return 'unchanged';
      }
      pomodoro.stop();
      return 'done';
    default:
      return 'unchanged';
  }
}

/**
 * Answers `actions://run` for the lifetime of the island.
 *
 * @param transport - Backend of the island window.
 * @param pomodoro - The island's pomodoro.
 * @returns Stops listening.
 */
export function listenForActions(transport: Transport, pomodoro: PomodoroStore): () => void {
  return transport.listen('actions://run', ({ id, action }) => {
    const outcome = runAction(action, pomodoro);
    transport.invoke('actions_done', { id, outcome }).catch((error: unknown) => {
      console.warn('[actions] answer failed', error);
    });
  });
}
