//! On our own small screen the game draws its next picture when it gets a sign from us. Here stands when it gets one.
//! Over a running game the desktop gives the signs, and we only choose which pictures we show.
use std::time::{Duration, Instant};

use shiocore_engine::work::HIDDEN;
use smithay::xwayland::X11Surface;

use crate::{game, host::Host, state::State};

impl State {
    /// The desktop wants the next picture.
    pub fn next_wanted(&mut self) {
        if let Some(shown) = &mut self.own.shown {
            shown.canvas.waiting = None;
        }
        // The player wants fewer pictures than the screen can show, so the game draws fewer too. `keep_beat` gives the
        // sign.
        if self.slowest().is_some_and(|turn| Instant::now() < self.last_beat + turn) {
            return;
        }
        let (waited, work) = self.core.draw.waits(self.now());
        if !self.rhythm.skip(Instant::now(), waited, work) {
            self.beat_game();
        }
    }

    /// Tells the game that its picture was shown. Then it draws the next one.
    pub fn beat_game(&mut self) {
        self.game_waits = false;
        self.last_beat = Instant::now();
        let windows = self.windows.all.iter().filter_map(X11Surface::wl_surface);
        game::send_frames(windows.chain(self.own.mouse.picture_surface()), self.core.clock.now().as_millis());
    }

    /// The time between two signs for the game.
    fn beat(&self) -> Duration {
        self.slowest().unwrap_or(self.screen_turn())
    }

    /// The time when the game gets a sign even if the desktop does not ask for a picture.
    fn next_beat(&self) -> Instant {
        let usual = self.last_beat + self.beat();
        // One of our pictures is on its way, so the desktop will ask soon. If it does not, our window is hidden.
        let waiting = self.canvas().and_then(|canvas| canvas.waiting);
        waiting.map_or(usual, |since| usual.max(since + HIDDEN))
    }

    /// Nobody asks for pictures while ours stands still or is hidden. The game has to go on in its own time all the
    /// same.
    pub fn keep_beat(&mut self) {
        if !self.game_waits {
            return;
        }
        let (now, at) = (Instant::now(), self.next_beat());
        if !self.bell.set(now, at) {
            return;
        }
        self.after(at.saturating_duration_since(now), |state| {
            // The desktop may have asked meanwhile. Two signs in one turn would bring back the delay, so the time is
            // looked up again.
            if state.game_waits && Instant::now() >= state.next_beat() {
                state.beat_game();
            }
        });
    }
}

/// Rings when the game has to get a sign although the desktop asks for nothing. Whoever hears it looks up the time
/// again, so it does no harm when it rings too often.
#[derive(Default)]
pub struct Bell(Option<Instant>);

impl Bell {
    /// Has somebody to set a clock for this moment? Not if one rings before it anyway. One that rings later is no
    /// reason to wait: it was set while a picture was on its way, for the case that our window is hidden. Meanwhile the
    /// desktop has shown that picture, and when the next one of the game looks the same, nobody else gives a sign.
    pub fn set(&mut self, now: Instant, at: Instant) -> bool {
        if self.0.is_some_and(|rings| now < rings && rings <= at) {
            return false;
        }
        self.0 = Some(at);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_bell_does_not_hold_up_an_early_one() {
        let start = Instant::now();
        let at = |milliseconds: u64| start + Duration::from_millis(milliseconds);
        let mut bell = Bell::default();
        // A picture is on its way to the desktop. If that says nothing, our window is hidden.
        assert!(bell.set(at(7), at(107)));
        assert!(!bell.set(at(8), at(108)), "one that rings before is enough");
        // The desktop has shown it, and the next one looks the same.
        assert!(bell.set(at(8), at(14)), "the game would stand still until 107");
        assert!(!bell.set(at(9), at(14)));
        // It has rung, and the next one is set.
        assert!(bell.set(at(14), at(21)));
        assert!(bell.set(at(21), at(121)));
    }
}
