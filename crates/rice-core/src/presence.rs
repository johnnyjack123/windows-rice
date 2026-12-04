//! Whether the user is at work (docs/BACKEND.md §4 "System"): away while the
//! session is locked or the computer sleeps, watching while a full-screen app
//! in front plays sound (a film, a video, a game).

/// A full-screen player counts once it has played this long without a break.
pub const WATCH_ENTER_MS: u64 = 4_000;
/// Watching ends once nothing has played for this long (pausing to grab a
/// drink, leaving full screen to pick the next episode).
pub const WATCH_LEAVE_MS: u64 = 8_000;

/// A session change Windows reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionSignal {
    /// Win+L, the lock screen after sleep, switching users.
    Locked,
    Unlocked,
    /// The computer is about to sleep (also Modern Standby).
    Suspending,
    Resumed,
}

/// Lock and sleep are tracked separately: waking up on the lock screen
/// still counts as away, and Windows may report a signal twice.
#[derive(Debug, Default, Clone, Copy)]
pub struct PresenceTracker {
    locked: bool,
    asleep: bool,
}

impl PresenceTracker {
    /// Whether the user is away right now.
    pub fn away(&self) -> bool {
        self.locked || self.asleep
    }

    /// Applies a signal; `Some(away)` when the overall state changed.
    pub fn apply(&mut self, signal: SessionSignal) -> Option<bool> {
        let before = self.away();
        match signal {
            SessionSignal::Locked => self.locked = true,
            SessionSignal::Unlocked => self.locked = false,
            SessionSignal::Suspending => self.asleep = true,
            SessionSignal::Resumed => self.asleep = false,
        }
        let after = self.away();
        (before != after).then_some(after)
    }
}

/// Turns samples of "a full-screen app plays sound" into a steady state, so
/// a blip (a game's splash screen, a buffering video) changes nothing.
#[derive(Debug, Default, Clone, Copy)]
pub struct WatchTracker {
    watching: bool,
    /// Since when the samples say "playing" without interruption.
    playing_since: Option<u64>,
    /// The last sample that said "playing".
    last_played: Option<u64>,
}

impl WatchTracker {
    /// Feeds one sample taken at `now` (ms on a monotonic clock).
    ///
    /// Returns `Some((watching, since))` when the state changed; `since` is
    /// when the new state really began, not when it was confirmed.
    pub fn observe(&mut self, now: u64, playing: bool) -> Option<(bool, u64)> {
        if playing {
            let since = *self.playing_since.get_or_insert(now);
            self.last_played = Some(now);
            if !self.watching && now.saturating_sub(since) >= WATCH_ENTER_MS {
                self.watching = true;
                return Some((true, since));
            }
        } else {
            self.playing_since = None;
            let last = self.last_played.unwrap_or(now);
            if self.watching && now.saturating_sub(last) >= WATCH_LEAVE_MS {
                self.watching = false;
                return Some((false, last));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::SessionSignal::{Locked, Resumed, Suspending, Unlocked};
    use super::*;

    #[test]
    fn lock_and_unlock_toggle_away() {
        let mut presence = PresenceTracker::default();
        assert_eq!(presence.apply(Locked), Some(true));
        assert_eq!(presence.apply(Locked), None);
        assert_eq!(presence.apply(Unlocked), Some(false));
    }

    #[test]
    fn waking_up_on_the_lock_screen_stays_away_until_unlocked() {
        let mut presence = PresenceTracker::default();
        assert_eq!(presence.apply(Locked), Some(true));
        assert_eq!(presence.apply(Suspending), None);
        // Windows sends both PBT_APMRESUMEAUTOMATIC and PBT_APMRESUMESUSPEND.
        assert_eq!(presence.apply(Resumed), None);
        assert_eq!(presence.apply(Resumed), None);
        assert_eq!(presence.apply(Unlocked), Some(false));
    }

    #[test]
    fn sleep_without_a_lock_screen_ends_on_wake() {
        let mut presence = PresenceTracker::default();
        assert_eq!(presence.apply(Suspending), Some(true));
        assert_eq!(presence.apply(Resumed), Some(false));
        assert!(!presence.away());
    }

    #[test]
    fn a_wake_without_a_suspend_changes_nothing() {
        let mut presence = PresenceTracker::default();
        assert_eq!(presence.apply(Resumed), None);
        assert_eq!(presence.apply(Unlocked), None);
    }

    /// Samples every two seconds, like the backend.
    fn feed(tracker: &mut WatchTracker, from: u64, to: u64, playing: bool) -> Vec<(bool, u64)> {
        (from..=to).step_by(2_000).filter_map(|now| tracker.observe(now, playing)).collect()
    }

    #[test]
    fn watching_starts_when_the_film_began_and_ends_when_it_stopped() {
        let mut tracker = WatchTracker::default();
        assert_eq!(feed(&mut tracker, 10_000, 60_000, true), [(true, 10_000)]);
        assert_eq!(feed(&mut tracker, 62_000, 80_000, false), [(false, 60_000)]);
    }

    #[test]
    fn blips_change_nothing() {
        let mut tracker = WatchTracker::default();
        // A splash screen with sound, shorter than the enter delay.
        assert!(feed(&mut tracker, 0, 2_000, true).is_empty());
        assert!(feed(&mut tracker, 4_000, 6_000, false).is_empty());
        // A short pause of the film keeps watching.
        assert_eq!(feed(&mut tracker, 8_000, 20_000, true), [(true, 8_000)]);
        assert!(feed(&mut tracker, 22_000, 26_000, false).is_empty());
        assert!(feed(&mut tracker, 28_000, 40_000, true).is_empty());
        assert_eq!(feed(&mut tracker, 42_000, 60_000, false), [(false, 40_000)]);
    }
}
