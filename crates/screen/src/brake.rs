//! Some games never wait for the screen. They draw thousands of pictures a second that nobody can see, and the computer
//! gets hot for nothing. Signs (see `beat`) say nothing to them. But a game can only draw into a buffer that came back
//! from us, so here such a game gets its buffers back a little later, at even times.
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use smithay::{backend::renderer::utils::Buffer, reexports::wayland_server::protocol::wl_surface::WlSurface};

use crate::{
    host::Host,
    state::{State, buffers_of},
};

/// A game that draws without an end still gets at least so many pictures for each one of the screen. Many of them only look
/// at a clock of their own in between, whether it is time for the next picture. With fewer looks they would be late for it.
const LOOKS: f64 = 3.;

/// Most games draw this many pictures a second. Some count the time since their last one, and then only a whole multiple of
/// it does no harm: with 144 looks a second the third one is the first that is not too early, and 48 pictures are left.
const USUAL: f64 = 60.;

/// The time between two looks. `turn`: the one between two pictures of the screen.
fn look(turn: Duration) -> Duration {
    // Screens with 60 pictures a second show 59.94 of them, or 60.02.
    let multiple = (LOOKS / turn.as_secs_f64() / USUAL - 0.02).ceil().max(1.);
    Duration::from_secs_f64(1. / (multiple * USUAL))
}

impl State {
    /// A window of the game comes with a new buffer, so its old one is free.
    pub fn take_back(&mut self, surface: &WlSurface) {
        let Some(apart) = self.apart() else { return };
        let now = Instant::now();
        for buffer in buffers_of(surface) {
            let Some(at) = self.brake.hold(buffer, now, apart) else { continue };
            self.after(at.saturating_duration_since(now), |state| state.brake.let_go(Instant::now()));
        }
    }

    /// The time between two buffers that go back. None: each one goes back at once, as for all games that wait for the
    /// screen.
    fn apart(&self) -> Option<Duration> {
        // The player wants the game to draw as much as it can, whatever that costs.
        if self.core.wish.most == Some(0) {
            return None;
        }
        let turn = self.screen_turn();
        // Whoever set a limit means every game, whether it waits or not.
        self.slowest().or_else(|| self.core.draw.is_crowded(turn).then(|| look(turn)))
    }
}

/// Buffers that the game gets back later, with the time for each.
pub struct Brake<T = Buffer> {
    held: VecDeque<(Instant, T)>,
    last: Option<Instant>,
}

impl<T> Default for Brake<T> {
    fn default() -> Self {
        Self { held: VecDeque::new(), last: None }
    }
}

impl<T> Brake<T> {
    /// Keeps a buffer until the last one is so long ago. None: it goes back at once.
    ///
    /// A game that waits for its signs comes as often as that anyway, only now and then a little late. That must not move
    /// all times after it, or each of them is later than the game and it loses pictures. So up to half a step is made up
    /// for.
    fn hold(&mut self, buffer: T, now: Instant, apart: Duration) -> Option<Instant> {
        let earliest = now.checked_sub(apart / 2).unwrap_or(now);
        let at = self.last.map_or(now, |last| earliest.max(last + apart));
        self.last = Some(at);
        (at > now).then(|| {
            self.held.push_back((at, buffer));
            at
        })
    }

    fn let_go(&mut self, now: Instant) {
        while self.held.front().is_some_and(|(at, _)| *at <= now) {
            self.held.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TURN: Duration = Duration::from_millis(6);

    #[test]
    fn a_game_that_never_waits_gets_its_buffers_back_at_even_times() {
        let start = Instant::now();
        let mut brake = Brake::default();
        // It has three, and uses each one as soon as it has it.
        let back: Vec<_> = (0..3).map(|n| brake.hold(n, start, TURN / 3)).collect();
        assert_eq!(back, [None, Some(start + TURN / 3), Some(start + TURN * 2 / 3)]);
        brake.let_go(start + Duration::from_millis(1));
        assert_eq!(brake.held.len(), 2, "not yet");
        brake.let_go(start + TURN / 3);
        assert_eq!(brake.held.len(), 1);
        brake.let_go(start + TURN);
        assert!(brake.held.is_empty());
    }

    #[test]
    fn a_game_that_waits_for_the_screen_feels_nothing_of_it() {
        let start = Instant::now();
        let mut brake = Brake::default();
        for n in 0..100 {
            assert_eq!(brake.hold(n, start + TURN * n, TURN / 3), None);
        }
        // After a pause no more than half a step is made up for.
        let later = start + Duration::from_secs(5);
        assert_eq!(brake.hold(100, later, TURN / 3), None);
        assert_eq!(brake.hold(101, later, TURN / 3), Some(later + TURN / 6));
    }

    #[test]
    fn a_game_that_counts_from_its_last_picture_loses_none() {
        for rate in [30., 59.94, 60.02, 75., 90., 119.88, 144., 165., 240., 360.] {
            let look = look(Duration::from_secs_f64(1. / rate)).as_secs_f64();
            // It draws a new one at the first look that comes at least 16 milliseconds after the last one.
            let new = 1. / ((0.016 / look).ceil() * look);
            assert!((59.9..62.6).contains(&new), "{rate} a second: {new} new ones");
            let looks = 1. / look / rate;
            assert!((2.99..4.01).contains(&looks), "{rate} a second: {looks} for each");
        }
        // A screen that says something strange.
        assert_eq!(look(Duration::from_secs(9)), Duration::from_secs_f64(1. / 60.));
    }

    #[test]
    fn a_limit_leaves_a_game_alone_that_keeps_to_it() {
        let start = Instant::now();
        let mut brake = Brake::default();
        // The signs come as often as the limit says, and the game needs a little more or less time after each.
        let late = [0, 3, 1, 4, 0, 2, 5, 1, 0, 3].map(Duration::from_millis);
        let step = Duration::from_millis(33);
        let mut held = Duration::ZERO;
        for n in 0..300u32 {
            let now = start + step * n + late[n as usize % late.len()];
            held = held.max(brake.hold(n, now, step).map_or(Duration::ZERO, |at| at - now));
        }
        assert!(held <= Duration::from_millis(5), "held for {held:?}");
        // One that does not care about signs is kept to it exactly.
        let mut brake = Brake::default();
        let mut now = start;
        for n in 0..100 {
            now = brake.hold(n, now, step).unwrap_or(now);
        }
        assert_eq!(now - start, step * 99);
    }
}
