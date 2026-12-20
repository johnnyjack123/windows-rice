/**
 * Quiet focus: notifications that arrive while a pomodoro focus phase runs do
 * not pop up in the island. They are listed in the control centre as usual
 * and summed up once, when the user can look again: when the focus phase
 * stops running, or, if a full-screen break covers the screen, when the break
 * window closes.
 */
import type { AppNotification } from '$backend/contract';

/** Notifications held back during focus. */
export class FocusInbox {
  /** Held since the focus phase began. */
  held = $state<AppNotification[]>([]);
  /** The last batch handed over (what the summary shows). */
  batch = $state<AppNotification[]>([]);
  private wasCovered = false;

  /**
   * Holds a new notification back while the user focuses.
   *
   * @param n - The new notification.
   * @param quiet - Whether a focus phase runs and holding is switched on.
   * @returns True when it was held (no banner now).
   */
  offer(n: AppNotification, quiet: boolean): boolean {
    if (!quiet) {
      return false;
    }
    this.held = [...this.held, n];
    return true;
  }

  /**
   * Hands the held notifications over once the user can look again.
   *
   * @param quiet - Whether a focus phase runs and holding is switched on.
   * @param covered - Whether a full-screen break window covers the screen.
   * @param listed - Whether a notification is still listed (the user may have dismissed it meanwhile).
   * @returns The batch to sum up, or null when nothing is due.
   */
  update(quiet: boolean, covered: boolean, listed: (id: string) => boolean): AppNotification[] | null {
    // Back from a full-screen break counts even if the next focus starts at once.
    const due = !covered && (!quiet || this.wasCovered);
    this.wasCovered = covered;
    if (!due || this.held.length === 0) {
      return null;
    }
    const batch = this.held.filter((n) => listed(n.id));
    this.held = [];
    if (batch.length === 0) {
      return null;
    }
    this.batch = batch;
    return batch;
  }
}
