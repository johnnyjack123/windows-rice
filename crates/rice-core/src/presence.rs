//! Whether the user is at the computer (docs/BACKEND.md §4 "System"): away
//! while the session is locked or the computer sleeps.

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
}
