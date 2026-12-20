import { describe, expect, it } from 'vitest';
import type { CalendarEvent } from '../contract';
import type { Transport } from '../transport';
import { CalendarStore } from './data.svelte';

/** An event on 2026-12-20 from `from` to `to` (local "HH:MM"). */
function event(id: string, from: string, to: string, allDay = false): CalendarEvent {
  return {
    id, calendarId: 'work', title: id, location: '', allDay,
    start: new Date(`2026-12-20T${from}:00`).toISOString(),
    end: new Date(`2026-12-20T${to}:00`).toISOString(),
  };
}

describe('calendar store', () => {
  it('finds the next event that starts later today', () => {
    const store = new CalendarStore({} as Transport);
    store.events = [
      event('holiday', '00:00', '23:59', true),
      event('standup', '09:00', '09:15'),
      event('review', '14:00', '15:00'),
      event('late', '23:30', '23:45'),
    ];
    const at = (time: string): number => new Date(`2026-12-20T${time}:00`).getTime();
    expect(store.nextToday(at('08:00'))?.id).toBe('standup');
    // A running event is not "next"; all-day events never are.
    expect(store.nextToday(at('09:05'))?.id).toBe('review');
    expect(store.nextToday(at('23:40'))).toBeNull();
    // Tomorrow's events wait for tomorrow.
    store.events = [{ ...event('tomorrow', '09:00', '10:00'), start: new Date('2026-12-21T09:00:00').toISOString() }];
    expect(store.nextToday(at('20:00'))).toBeNull();
  });
});
