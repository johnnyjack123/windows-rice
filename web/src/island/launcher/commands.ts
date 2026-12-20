/**
 * rice's own commands in the launcher. New commands go in this list; each one
 * finds itself through its label and the localised keywords.
 */
import { i18n } from '$i18n/i18n.svelte';
import { runAction, type ActionTargets } from '../actions';
import type { IslandContext } from '../context.svelte';
import { timerMinutes, type LauncherCommand } from './search';

/**
 * The commands for the current state, e.g. "Pause pomodoro" while one runs.
 * A typed number ("25", "timer 25") adds a pinned timer command.
 *
 * @param ctx - Island context.
 * @param query - What the user typed.
 * @returns Commands in their resting order.
 */
export function launcherCommands(ctx: IslandContext, query: string): LauncherCommand[] {
  const { backend, controller, pomodoro, timers } = ctx;
  const c = i18n.m.launcher.commands;
  const k = i18n.m.launcher.keywords;
  const targets: ActionTargets = { pomodoro, timers, media: backend.media, controller };
  const warn = (error: unknown): void => console.warn('[launcher] command failed', error);
  const list: LauncherCommand[] = [];

  const minutes = timerMinutes(query, k.timer);
  if (minutes !== null) {
    list.push({ id: 'timer', label: c.timer(minutes), keywords: '', icon: 'hourglass_top', pinned: true, run: () => timers.start(minutes * 60_000, '') });
  }

  const status = pomodoro.state.status;
  list.push({
    id: 'pomodoro',
    label: { idle: c.pomodoroStart, running: c.pomodoroPause, paused: c.pomodoroResume, waiting: c.pomodoroNext }[status],
    keywords: k.pomodoro,
    icon: status === 'running' ? 'pause' : 'timer',
    run: () => runAction({ action: 'pomodoro.toggle' }, targets),
  });

  list.push({ id: 'controlCenter', label: c.controlCenter, keywords: k.controlCenter, icon: 'dashboard', run: () => controller.expand(null) });

  list.push({
    id: 'settings',
    label: c.settings,
    keywords: k.settings,
    icon: 'settings',
    run: () => {
      // The settings window takes the keyboard, not the app rice came from.
      controller.collapse(false);
      backend.transport.invoke('window_open_settings', {}).catch(warn);
    },
  });

  const session = backend.media.current;
  if (session) {
    list.push({
      id: 'media',
      label: session.playing ? c.mediaPause : c.mediaPlay,
      keywords: k.media,
      icon: session.playing ? 'pause' : 'play_arrow',
      run: () => runAction({ action: 'media.toggle' }, targets),
    });
    list.push({ id: 'mediaNext', label: c.mediaNext, keywords: k.mediaNext, icon: 'skip_next', run: () => runAction({ action: 'media.next' }, targets) });
  }

  const dnd = backend.settings.value.notifications.dnd;
  list.push({
    id: 'dnd',
    label: dnd ? c.dndOff : c.dndOn,
    keywords: k.dnd,
    icon: dnd ? 'notifications' : 'do_not_disturb_on',
    run: () => void backend.settings.patch({ notifications: { dnd: !dnd } }).catch(warn),
  });

  list.push({ id: 'lock', label: c.lock, keywords: k.lock, icon: 'lock', run: () => void backend.transport.invoke('power_action', { action: 'lock' }).catch(warn) });
  list.push({ id: 'sleep', label: c.sleep, keywords: k.sleep, icon: 'nightlight', run: () => void backend.transport.invoke('power_action', { action: 'sleep' }).catch(warn) });

  return list;
}
