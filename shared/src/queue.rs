//! Nobody can hold a game's queue up by joining and leaving it over and
//! over (since 2026-12-06; Hajun, 2026-12-05, of Home Builder's queue:
//! "timer reset every time new person join or leave (also make it so if
//! someone spamming join/leave it will not reset the timer, so that the
//! troll cannot stall the queue forever - i guess this applies to other
//! queue system as well for the other minigames.)").
//!
//! Every queue waits a while after someone joins before its game begins
//! (Bridge Wars' and the tables' before the computer takes the seats left,
//! Home Builder's before its people go in), and waited again from the start
//! at every join: one person joining and leaving over and over held everyone
//! there for ever. Now **each account starts a queue's wait again at most
//! once** while that queue gathers one game ([`Restarts::join`]): its first
//! join does; its leaving, coming back and leaving again do nothing to the
//! wait, which goes on from where it was. Whoever is there is still counted
//! as they come and go (a game of at least two never begins with one); it
//! is only the clock that they no longer move. Home Builder's wait starts
//! again when someone leaves as well (his words above), and the same goes
//! for that: once an account ([`Restarts::leave`]). Forgotten as the game
//! is found and begins, and when its queue empties ([`Restarts::forget`]):
//! the next game's is anyone's to start again (mine, all of it).

/// Which accounts have started a queue's wait again, joining and leaving,
/// while it gathers the game it gathers now: held by each queue, Bridge
/// Wars', each table's and Home Builder's, beside its own clock.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Restarts {
    joined: Vec<u64>,
    left: Vec<u64>,
}

impl Restarts {
    /// `account` has joined the queue: whether its wait starts again for
    /// it, which it does for an account's first join alone.
    pub fn join(&mut self, account: u64) -> bool {
        first(&mut self.joined, account)
    }

    /// `account` has left the queue: whether its wait starts again for it,
    /// in a queue whose wait does at a leaving (Home Builder's), which it
    /// does for an account's first leaving alone.
    pub fn leave(&mut self, account: u64) -> bool {
        first(&mut self.left, account)
    }

    /// The game gathered has begun, or its queue is empty: the next game's
    /// wait is anyone's to start again.
    pub fn forget(&mut self) {
        self.joined.clear();
        self.left.clear();
    }
}

/// Whether `account` is new to `seen`, which it is in from now.
fn first(seen: &mut Vec<u64>, account: u64) -> bool {
    if seen.contains(&account) {
        return false;
    }
    seen.push(account);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_account_starts_the_wait_again_once_joining_and_once_leaving_until_it_is_forgotten() {
        let mut restarts = Restarts::default();
        // Two people come: each starts it again.
        assert!(restarts.join(1));
        assert!(restarts.join(2));
        // One of them goes and comes back, again and again: once going,
        // and never coming back.
        assert!(restarts.leave(2));
        for _ in 0..20 {
            assert!(!restarts.join(2));
            assert!(!restarts.leave(2));
        }
        // A third, new, still does.
        assert!(restarts.join(3));
        assert!(!restarts.join(1) && !restarts.join(3));
        // The game begins: the next one's is anyone's.
        restarts.forget();
        assert!(restarts.join(2) && restarts.leave(2) && restarts.join(1));
    }
}
