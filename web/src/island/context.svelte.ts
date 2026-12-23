import { getContext, setContext } from 'svelte';
import type { AgentDecision, AgentRequest, AgentStatus, AppNotification, CalendarEvent, Screenshot } from '$backend/contract';
import type { Backend } from '$backend/index';
import type { ThemeEngine } from '$design/engine.svelte';
import type { ActivityRegistry } from './activities.svelte';
import { FocusInbox } from './focus-inbox.svelte';
import type { IslandController } from './controller.svelte';
import type { PomodoroStore } from './pomodoro.svelte';
import type { TimersStore } from './timers.svelte';

/** Data the transient views display. */
export class IslandUiState {
  notification = $state<AppNotification | null>(null);
  osd = $state<{ kind: 'volume' | 'brightness'; value: number; muted: boolean }>({ kind: 'volume', value: 0.5, muted: false });
  event = $state<CalendarEvent | null>(null);
  /** Last "done" / "waiting" report of a coding agent. */
  agentStatus = $state<AgentStatus | null>(null);
  /** An answered request that stays a moment for the mascot's reaction. */
  agentFarewell = $state<{ request: AgentRequest; decision: AgentDecision } | null>(null);
  /** Notifications held back during focus. */
  readonly inbox = new FocusInbox();
  /** Tab of the clipboard section (the screenshot activity opens "screenshots"). */
  clipboardTab = $state<'history' | 'screenshots'>('history');
  /** A screenshot just taken, while the island shows it. */
  screenshot = $state<Screenshot | null>(null);
}

/** Panel navigation state. */
export class PanelState {
  /** Active section (tab). */
  section = $state('notifications');
  /** Page of the left column. */
  page = $state<'home' | 'wifi' | 'bluetooth'>('home');
}

/** Everything views, sections and tiles of one island need. */
export interface IslandContext {
  backend: Backend;
  engine: ThemeEngine;
  registry: ActivityRegistry;
  controller: IslandController;
  timers: TimersStore;
  pomodoro: PomodoroStore;
  ui: IslandUiState;
  panel: PanelState;
}

const KEY = Symbol('island');

/**
 * Provides the island context to child components.
 *
 * @param ctx - Context of this island.
 */
export function provideIsland(ctx: IslandContext): void {
  setContext(KEY, ctx);
}

/**
 * Reads the island context.
 *
 * @returns The context provided by the island root.
 */
export function useIsland(): IslandContext {
  return getContext<IslandContext>(KEY);
}
