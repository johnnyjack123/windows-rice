import { describe, expect, it } from 'vitest';
import type { AppNotification } from '$backend/contract';
import { FocusInbox } from './focus-inbox.svelte';

const note = (id: string): AppNotification => ({
  id, appId: 'signal', appName: 'Signal', iconUrl: null, title: id, body: '', time: '2026-12-20T10:00:00Z',
});

const listed = (): boolean => true;

describe('focus inbox', () => {
  it('holds notifications during focus and hands them over when it stops', () => {
    const inbox = new FocusInbox();
    expect(inbox.offer(note('a'), false)).toBe(false);
    expect(inbox.offer(note('b'), true)).toBe(true);
    expect(inbox.offer(note('c'), true)).toBe(true);
    expect(inbox.update(true, false, listed)).toBeNull();
    // Focus ends without a full-screen break (or is paused).
    expect(inbox.update(false, false, listed)?.map((n) => n.id)).toEqual(['b', 'c']);
    expect(inbox.held).toEqual([]);
    expect(inbox.update(false, false, listed)).toBeNull();
  });

  it('waits for the full-screen break to close, even if focus starts right away', () => {
    const inbox = new FocusInbox();
    inbox.offer(note('a'), true);
    expect(inbox.update(false, true, listed)).toBeNull();
    expect(inbox.update(false, true, listed)).toBeNull();
    // Automatic next focus: the break window closes and focus runs again in one step.
    expect(inbox.update(true, false, listed)?.map((n) => n.id)).toEqual(['a']);
    inbox.offer(note('b'), true);
    expect(inbox.update(true, false, listed)).toBeNull();
  });

  it('leaves out notifications the user dismissed meanwhile', () => {
    const inbox = new FocusInbox();
    inbox.offer(note('a'), true);
    inbox.offer(note('b'), true);
    expect(inbox.update(false, false, (id) => id === 'b')?.map((n) => n.id)).toEqual(['b']);
    inbox.offer(note('c'), true);
    expect(inbox.update(false, false, () => false)).toBeNull();
    expect(inbox.batch.map((n) => n.id)).toEqual(['b']);
  });
});
