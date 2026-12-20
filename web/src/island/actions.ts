/**
 * Actions other programs trigger (`rice.exe --action <name>`, docs/AUTOMATION.md).
 * The backend forwards each one as `actions://run` and waits for `actions_done`;
 * when to trigger what is decided outside rice (AutoHotkey, Task Scheduler …).
 */
import type { ActionOutcome, ActionRun } from '$backend/contract';
import type { MediaStore } from '$backend/stores/devices.svelte';
import type { Transport } from '$backend/transport';
import type { IslandController } from './controller.svelte';
import type { PomodoroStore } from './pomodoro.svelte';
import type { TimersStore } from './timers.svelte';

/** What actions act on. */
export interface ActionTargets {
  pomodoro: PomodoroStore;
  timers: Pick<TimersStore, 'start'>;
  media: Pick<MediaStore, 'current' | 'control'>;
  controller: Pick<IslandController, 'toggle' | 'toggleLauncher'>;
}

/**
 * Carries out one action.
 *
 * @param run - What another program asked for.
 * @param targets - The island's stores and controller.
 * @returns Whether anything changed.
 */
export function runAction(run: Pick<ActionRun, 'action' | 'minutes'>, targets: ActionTargets): ActionOutcome {
  const { pomodoro } = targets;
  const status = pomodoro.state.status;
  switch (run.action) {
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
    case 'pomodoro.toggle':
      if (status === 'idle') {
        pomodoro.start();
      } else if (status === 'running') {
        pomodoro.pause();
      } else if (status === 'paused') {
        pomodoro.resume();
      } else {
        pomodoro.startNext();
      }
      return 'done';
    case 'timer.start':
      if (!run.minutes) {
        return 'unchanged';
      }
      targets.timers.start(run.minutes * 60_000, '');
      return 'done';
    case 'media.toggle':
    case 'media.next':
    case 'media.previous':
      if (!targets.media.current) {
        return 'unchanged';
      }
      targets.media.control(run.action === 'media.toggle' ? 'toggle' : run.action === 'media.next' ? 'next' : 'previous').catch((error: unknown) => {
        console.warn('[actions] media control failed', error);
      });
      return 'done';
    case 'island.toggle':
      targets.controller.toggle();
      return 'done';
    case 'launcher.toggle':
      targets.controller.toggleLauncher();
      return 'done';
    default:
      return 'unchanged';
  }
}

/**
 * Answers `actions://run` for the lifetime of the island.
 *
 * @param transport - Backend of the island window.
 * @param targets - The island's stores and controller.
 * @returns Stops listening.
 */
export function listenForActions(transport: Transport, targets: ActionTargets): () => void {
  return transport.listen('actions://run', (run) => {
    const outcome = runAction(run, targets);
    transport.invoke('actions_done', { id: run.id, outcome }).catch((error: unknown) => {
      console.warn('[actions] answer failed', error);
    });
  });
}
