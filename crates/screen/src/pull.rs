//! The player pulls at a corner of our window. The desktop does the pulling, but it does not know that the picture keeps
//! its shape: the corner goes along the diagonal, and the pointer goes wherever the hand goes. So we put the pointer back
//! onto the diagonal after each step of the hand, and the corner feels like a slide on a rail.
//!
//! All that the desktop says is which size it would give the window. This size follows the pointer, so every step of the
//! hand is seen in it. Here the pointer is therefore always "there" for a size: at the place where it belongs when the
//! window is that big.
//!
//! Nobody says at which corner the hand is, and how far beside it. So at the start the pointer is sent to two places near
//! one, and the sizes that come back tell that. It takes a few thousandths of a second, so nobody sees the pointer there,
//! and the window keeps its size until then. If the pointer came straight from another program to our frame, the desktop
//! does not move it for us. Then the answers don't fit the places, and everything goes on without us.
use std::collections::VecDeque;

use shiocore::sizes;

use crate::own::Reach;

type Size = (i32, i32);
type Place = (f64, f64);

/// So far from its place the pointer may be, in dots of the desktop. Sizes only have whole dots, so for less it would be
/// sent back again and again.
const BESIDE: f64 = 1.5;
/// So far outside of a side the pointer usually is, and so far above the picture when it holds the title bar.
const OUTSIDE: f64 = 3.0;
const ABOVE: f64 = 28.0;
/// The places for the questions, counted from the one that we believe to be right. All are towards the middle of the
/// window, because on the other side the screen may end. They are so far apart that a step of the hand does not look like
/// the way from one to the next.
const QUESTIONS: [Place; 4] = [(-8.0, -6.0), (-22.0, -4.0), (-6.0, -21.0), (-20.0, -18.0)];
/// More are not asked, even if a quick hand spoils the answers.
const MOST: usize = 8;
/// Two answers that differ by less say the same.
const SAME: f64 = 1.5;
/// After so many answers that only followed the hand, we know that the desktop refuses.
const REFUSED: u32 = 3;
/// After so many sizes in a row that have nothing to do with the place of the pointer, something else pulls: a finger.
const STRANGE: u32 = 8;
/// After so many sizes that did not follow the pointer, we know about an edge.
const HELD: u32 = 3;
/// The desktop lets go of an edge when the pointer is so far away.
const MAGNET: f64 = 10.0;

pub struct Pull {
    /// How big the window was when it began.
    start: Size,
    /// How big it has to be now, exactly on its line. The window itself only has whole dots.
    now: Place,
    /// The desktop changes both sides. At one side it never does that.
    at_corner: bool,
    stage: Stage,
    /// Which corner. 1: right or lower, -1: left or upper.
    sides: (i32, i32),
    /// So far outside of the corner the hand holds it.
    beside: Place,
    /// So many questions were asked. What the answers say about `beside`, and how many of them only followed the hand.
    questions: usize,
    answers: Vec<Place>,
    followed: u32,
    across: Way,
    down: Way,
    /// The pointer was sent to where it is "there" for these sizes, but the desktop has not done that yet. And whether it
    /// will answer: it says nothing about a size that the window has already.
    sent: VecDeque<(Size, bool)>,
    strange: u32,
    /// The picture that went to the desktop last was that big.
    drawn: Size,
    /// How big the window was when it got its reach. All places count from its upper left corner at that time.
    then: Size,
    reach: Option<Reach>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// It may still be only one side.
    Begins,
    /// The reach is on its way to the desktop, together with a picture.
    Reaches,
    /// The next question can be asked.
    Asks,
    /// The pointer was sent to this place, counted from the corner that stays. `done`: the desktop has done that, so the
    /// next size is the answer.
    Hears {
        place: Place,
        done: bool,
    },
    Known,
    /// This desktop does not put the pointer anywhere for us.
    Refused,
}

/// One direction of a size.
#[derive(Default)]
struct Way {
    /// The pointer is there for this size.
    there: i32,
    /// It was put there, and what the desktop proposes next is its answer to that.
    put: bool,
    /// An edge of another window or of the screen, at which the desktop holds the edge of ours. And how often it proposed
    /// just that although the pointer had been put beside it.
    edge: i32,
    seen: u32,
    /// The edge holds our window right now, and the pointer is so far beyond it.
    held: Option<f64>,
}

impl Way {
    /// The desktop proposes this. The answer is how far the hand went, or `None` while an edge holds the window, because
    /// then nobody sees that. `other_fits`: in the other direction it is just what the pointer was put to.
    fn hears(&mut self, asked: i32, other_fits: bool) -> Option<f64> {
        // The hand hardly ever goes exactly across or down in such a short time, and never to the same place again.
        if std::mem::take(&mut self.put) && other_fits && asked != self.there {
            self.seen = if asked == self.edge { self.seen + 1 } else { 1 };
            self.edge = asked;
        }
        if asked == self.edge && self.seen >= HELD {
            self.held.get_or_insert(f64::from(self.there - asked).clamp(1.0 - MAGNET, MAGNET - 1.0));
            return None;
        }
        self.held = None;
        Some(f64::from(asked - std::mem::replace(&mut self.there, asked)))
    }

    /// It is held, and the hand goes on. On the way back nothing has to be made up for but the magnet.
    fn goes_on(&mut self, by: f64) {
        if let Some(beyond) = &mut self.held {
            let from = if *beyond * by < 0.0 { beyond.clamp(-MAGNET, MAGNET) } else { *beyond };
            *beyond = from + by;
        }
    }

    /// For which size the pointer has to be there.
    fn aim(&self, now: f64) -> i32 {
        (now + self.held.unwrap_or(0.0)).round() as i32
    }

    /// What the desktop says when the pointer was put to this place.
    fn answer(&self, aim: i32) -> i32 {
        if self.held.is_some() { self.edge } else { aim }
    }

    /// So far it is from there. `there`: where it will be when everything is done.
    fn off(&self, there: i32, now: f64) -> f64 {
        if self.held.is_some() { 0.0 } else { f64::from(there) - now }
    }
}

impl Pull {
    /// `size`: of the window. `seen`: where the pointer was in our window the last time. `inside`: it was still there when
    /// the pull began, because the player held a key of the desktop.
    pub fn begin(size: Size, seen: Place, inside: bool) -> Self {
        let side = |at: f64, long: i32| if at < f64::from(long) / 2.0 { -1 } else { 1 };
        let sides = (side(seen.0, size.0), side(seen.1, size.1));
        let beyond = |at: f64, long: i32, side: i32| if side > 0 { at - f64::from(long) } else { -at };
        let held_at = (beyond(seen.0, size.0, sides.0), beyond(seen.1, size.1, sides.1));
        Self {
            start: size,
            now: exact(size),
            at_corner: false,
            stage: Stage::Begins,
            sides,
            beside: if inside { held_at } else { (OUTSIDE, usual(sides.1)) },
            questions: 0,
            answers: Vec::new(),
            followed: 0,
            across: Way::default(),
            down: Way::default(),
            sent: VecDeque::new(),
            strange: 0,
            drawn: size,
            then: size,
            reach: None,
        }
    }

    /// It is a corner, so the pointer has to be put beside our window from now on.
    pub fn wants_reach(&self) -> bool {
        self.at_corner && self.stage == Stage::Begins
    }
    /// `None`: this desktop can't do that.
    pub fn takes(&mut self, reach: Option<Reach>) {
        self.then = self.size();
        self.stage = if reach.is_some() { Stage::Reaches } else { Stage::Refused };
        self.reach = reach;
    }
    /// The desktop shows a picture that came together with the reach.
    pub fn reaches(&mut self) {
        if self.stage == Stage::Reaches {
            self.stage = Stage::Asks;
        }
    }
    pub fn reach(&self) -> Option<&Reach> {
        self.reach.as_ref()
    }
    /// A picture of this size goes to the desktop.
    pub fn draws(&mut self, size: Size) {
        self.drawn = size;
        if let Some(reach) = &self.reach {
            reach.move_by(self.moves_reach(size));
        }
    }
    /// So far the reach has to move in our window, to stay where it is on the desktop: at the left and at the top it is
    /// the window that moves.
    fn moves_reach(&self, size: Size) -> Size {
        let one = |side: i32, long: i32, then: i32| if side > 0 { 0 } else { long - then };
        (one(self.sides.0, size.0, self.then.0), one(self.sides.1, size.1, self.then.1))
    }

    /// The size that the window gets.
    fn size(&self) -> Size {
        match self.stage {
            Stage::Reaches | Stage::Asks | Stage::Hears { .. } => self.then,
            Stage::Begins | Stage::Known | Stage::Refused => (self.now.0.round() as i32, self.now.1.round() as i32),
        }
    }
    /// One of our questions has moved the pointer already, so it is not where the hand is.
    fn is_moved(&self) -> bool {
        match self.stage {
            Stage::Asks => self.questions > 0,
            Stage::Hears { .. } => self.questions > 1,
            _ => false,
        }
    }

    /// The desktop proposes this size. `own`: how big the picture of the game is, for its shape. The answer is the size
    /// that the window gets.
    pub fn asked(&mut self, own: Size, asked: Size) -> Size {
        self.at_corner |= asked.0 != self.start.0 && asked.1 != self.start.1;
        match self.stage {
            _ if !self.at_corner => self.now = exact(sizes::pulled(own, self.start, asked)),
            Stage::Known => self.follow(own, asked),
            Stage::Hears { place, done: true } => self.answered(own, place, asked),
            _ if self.is_moved() => {}
            _ => self.now = sizes::on_diagonal(own, exact(asked)),
        }
        self.size()
    }

    /// We know where the pointer is, so we only look at how far it went.
    fn follow(&mut self, own: Size, asked: Size) {
        let (now, shape) = (self.now, f64::from(own.0.max(1)) / f64::from(own.1.max(1)));
        let held = (self.across.held.is_some(), self.down.held.is_some());
        let fits = (asked.0 == self.across.there, asked.1 == self.down.there);
        if self.across.put {
            let near = |way: &Way, asked: i32| (asked - way.answer(way.there)).abs() <= 2;
            let near = near(&self.across, asked.0) || near(&self.down, asked.1);
            self.strange = if near { 0 } else { self.strange + 1 };
        }
        let (across, down) = (self.across.hears(asked.0, fits.1), self.down.hears(asked.1, fits.0));
        let wide = |wide: f64| sizes::on_diagonal(own, (wide, wide / shape));
        let asked = exact(asked);
        self.now = match (across, down) {
            // An edge let go of the window. Where the pointer is in that direction is where the hand is. In the other one
            // it was kept at the corner.
            (Some(_), Some(_)) if held.0 => wide(asked.0),
            (Some(_), Some(_)) if held.1 => wide(asked.1 * shape),
            (Some(x), Some(y)) => sizes::on_diagonal(own, (now.0 + x, now.1 + y)),
            // The hand most likely goes along the diagonal, so the direction that is seen tells the other one.
            (None, Some(y)) => {
                self.across.goes_on(y * shape);
                wide(asked.0)
            }
            (Some(x), None) => {
                self.down.goes_on(x / shape);
                wide(asked.1 * shape)
            }
            (None, None) => wide(asked.0.min(asked.1 * shape)),
        };
        if self.strange >= STRANGE {
            (self.stage, self.now) = (Stage::Refused, sizes::on_diagonal(own, asked));
        }
    }

    /// The pointer was at this place, and the desktop makes that size of it.
    fn answered(&mut self, own: Size, place: Place, asked: Size) {
        // The place was near a corner of our window. If the hand holds another one, hardly anything is left of the window.
        let other = (f64::from(asked.0) < self.now.0 / 2.0, f64::from(asked.1) < self.now.1 / 2.0);
        if self.questions == 1 && (other.0 || other.1) {
            let turn = |side: i32, other: bool| if other { -side } else { side };
            self.sides = (turn(self.sides.0, other.0), turn(self.sides.1, other.1));
            self.beside = (OUTSIDE, usual(self.sides.1));
            self.stage = Stage::Asks;
            return;
        }
        let beside = (place.0 - f64::from(asked.0), place.1 - f64::from(asked.1));
        let far = |one: Place, other: Place| (one.0 - other.0).hypot(one.1 - other.1);
        let said = self.answers.iter().any(|said| far(*said, beside) <= SAME);
        if let Some(said) = self.answers.last() {
            // Did it follow the pointer to the new place, or is it still where it was?
            let followed = far((place.0 - said.0, place.1 - said.1), exact(asked));
            let stayed = far(exact((self.across.there, self.down.there)), exact(asked));
            self.followed += u32::from(stayed < followed);
        }
        self.answers.push(beside);
        (self.across.there, self.down.there) = asked;
        if said {
            (self.stage, self.beside) = (Stage::Known, beside);
        } else if self.followed < REFUSED && self.questions < MOST {
            self.stage = Stage::Asks;
        } else {
            self.stage = Stage::Refused;
            self.now = sizes::on_diagonal(own, exact(asked));
        }
    }

    /// The desktop has put the pointer where we sent it.
    pub fn done(&mut self) {
        if let Stage::Hears { done, .. } = &mut self.stage {
            *done = true;
        } else if let Some((size, answers)) = self.sent.pop_front() {
            (self.across.there, self.down.there) = size;
            (self.across.put, self.down.put) = (answers, answers);
        }
    }

    /// Where the pointer has to go now. `done` has to be called when it is there.
    pub fn pointer_goes(&mut self) -> Option<Place> {
        match self.stage {
            Stage::Asks => {
                let by = QUESTIONS[self.questions % QUESTIONS.len()];
                let place = (self.now.0.round() + self.beside.0 + by.0, self.now.1.round() + self.beside.1 + by.1);
                self.questions += 1;
                self.stage = Stage::Hears { place, done: false };
                Some(self.seen_from_upper_left(place))
            }
            Stage::Known => {
                let there = self.sent.back().map_or((self.across.there, self.down.there), |sent| sent.0);
                let off = (self.across.off(there.0, self.now.0), self.down.off(there.1, self.now.1));
                if off.0.hypot(off.1) <= BESIDE {
                    return None;
                }
                let aim = (self.across.aim(self.now.0), self.down.aim(self.now.1));
                let answers = (self.across.answer(aim.0), self.down.answer(aim.1)) != self.drawn;
                self.sent.push_back((aim, answers));
                let aim = exact(aim);
                Some(self.seen_from_upper_left((aim.0 + self.beside.0, aim.1 + self.beside.1)))
            }
            _ => None,
        }
    }

    /// From a place that is counted from the corner that stays.
    fn seen_from_upper_left(&self, place: Place) -> Place {
        let one = |side: i32, at: f64, long: i32| if side > 0 { at } else { f64::from(long) - at };
        (one(self.sides.0, place.0, self.then.0), one(self.sides.1, place.1, self.then.1))
    }

    /// For the log.
    pub fn about(&self) -> String {
        let held = (self.across.held, self.down.held);
        format!("{:?}, corner {:?}, beside {:?}, {:?}, held {held:?}", self.stage, self.sides, self.beside, self.now)
    }
}

fn usual(side: i32) -> f64 {
    if side > 0 { OUTSIDE } else { ABOVE }
}

fn exact(size: Size) -> Place {
    (f64::from(size.0), f64::from(size.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: Size = (1280, 720);
    const BEGUN: Size = (1200, 675);
    const CORNERS: [Size; 4] = [(1, 1), (-1, 1), (1, -1), (-1, -1)];

    #[derive(Debug)]
    enum Told {
        Size(Size),
        Done,
        Reached,
    }
    #[derive(Debug)]
    enum Wanted {
        Pointer(Place),
        Picture { size: Size, reach: Option<Size>, first: bool },
    }

    /// A desktop that does the same as KWin, and we. The messages between them take time, and in every run they cross in
    /// another way.
    struct World {
        pull: Pull,
        shown: Size,
        /// They hold this corner, and so far outside of it.
        sides: (i32, i32),
        beside: Place,
        /// The pointer. It counts from the corner that stays, outwards. So does everything here.
        at: Place,
        /// The window as it is on the desktop, and as the pull wants it.
        size: Size,
        wants: Size,
        /// Where the reach begins, in the same way as the pointer.
        reach: Option<Place>,
        /// The edges of other windows, and the end of the screen for the pointer.
        edges: Vec<Size>,
        end: Place,
        refuses: bool,
        speaks_soon: bool,
        told: VecDeque<Told>,
        wanted: VecDeque<Wanted>,
        chance: u64,
        sent: usize,
        smallest: i32,
    }

    impl World {
        fn new(sides: (i32, i32), beside: Place, seen: Place, chance: u64) -> Self {
            let size = exact(BEGUN);
            Self {
                pull: Pull::begin(BEGUN, seen, false),
                shown: BEGUN,
                sides,
                beside,
                at: (size.0 + beside.0, size.1 + beside.1),
                size: BEGUN,
                wants: BEGUN,
                reach: None,
                edges: Vec::new(),
                end: (1e6, 1e6),
                refuses: false,
                speaks_soon: false,
                told: VecDeque::new(),
                wanted: VecDeque::new(),
                chance,
                sent: 0,
                smallest: BEGUN.0,
            }
        }

        /// The size that KWin makes of the place of the pointer.
        fn follows_pointer(&self) -> Size {
            let one = |at: f64, beside: f64, edge: fn(&Size) -> i32| {
                let size = (at - beside).round() as i32;
                self.edges.iter().map(edge).find(|edge| (edge - size).abs() < 10).unwrap_or(size).max(1)
            };
            (one(self.at.0, self.beside.0, |edge| edge.0), one(self.at.1, self.beside.1, |edge| edge.1))
        }
        fn pointer_moves(&mut self, to: Place) {
            self.at = (to.0.min(self.end.0), to.1.min(self.end.1));
            let wants = self.follows_pointer();
            if wants != self.wants {
                self.wants = wants;
                // It says nothing about a size that the window has already.
                self.speaks_soon |= wants != self.size;
            }
        }
        /// One step of the hand, away from the corner that stays.
        fn hand(&mut self, by: Place) {
            self.pointer_moves((self.at.0 + by.0, self.at.1 + by.1));
        }

        fn desktop_listens(&mut self) {
            match self.wanted.pop_front() {
                Some(Wanted::Pointer(to)) => {
                    let one = |side: i32, reach: f64, to: f64| if side > 0 { reach + to } else { reach - to };
                    if let Some(reach) = self.reach.filter(|_| !self.refuses) {
                        self.pointer_moves((one(self.sides.0, reach.0, to.0), one(self.sides.1, reach.1, to.1)));
                    }
                    self.told.push_back(Told::Done);
                }
                Some(Wanted::Picture { size, reach, first }) => {
                    self.size = size;
                    if let Some(by) = reach {
                        // It hangs on the upper left corner of the window.
                        let one = |side: i32, long: i32, by: i32| f64::from(if side > 0 { by } else { long - by });
                        self.reach = Some((one(self.sides.0, size.0, by.0), one(self.sides.1, size.1, by.1)));
                    }
                    if first {
                        self.told.push_back(Told::Reached);
                    }
                }
                None => {}
            }
        }
        fn desktop_speaks(&mut self) {
            if std::mem::take(&mut self.speaks_soon) {
                self.told.push_back(Told::Size(self.wants));
            }
        }

        fn we_listen(&mut self) {
            let Some(told) = self.told.pop_front() else { return };
            let mut size = None;
            match told {
                Told::Size(asked) => size = Some(self.pull.asked(GAME, asked)),
                Told::Done => self.pull.done(),
                Told::Reached => self.pull.reaches(),
            }
            let first = self.pull.wants_reach();
            if first {
                (self.pull.then, self.pull.stage) = (self.pull.size(), Stage::Reaches);
            }
            if let Some(to) = self.pull.pointer_goes() {
                self.sent += 1;
                self.wanted.push_back(Wanted::Pointer(to));
            }
            if let Some(size) = size {
                self.shown = size;
                self.smallest = self.smallest.min(size.0);
                let has_reach = self.pull.stage != Stage::Begins && self.pull.stage != Stage::Refused;
                let reach = has_reach.then(|| self.pull.moves_reach(size));
                self.pull.draws(size);
                self.wanted.push_back(Wanted::Picture { size, reach, first });
            }
        }

        fn is_quiet(&self) -> bool {
            self.told.is_empty() && self.wanted.is_empty() && !self.speaks_soon
        }
        fn dice(&mut self, sides: u64) -> u64 {
            self.chance = self.chance.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (self.chance >> 33) % sides
        }
        fn one_turn(&mut self) {
            match self.dice(3) {
                0 => self.desktop_listens(),
                1 => self.desktop_speaks(),
                _ => self.we_listen(),
            }
        }
        /// The hand makes these steps. Between two of them there are `turns` messages.
        fn moves(&mut self, steps: impl Iterator<Item = Place>, turns: u64) {
            for step in steps {
                self.hand(step);
                for _ in 0..turns {
                    self.one_turn();
                }
            }
        }
        /// The hand rests, and everything is said.
        fn rests(&mut self) {
            for _ in 0..600 {
                if self.is_quiet() {
                    return;
                }
                self.one_turn();
            }
            panic!("it has no end: {}", self.pull.about());
        }
        /// How far the pointer is from its place at the corner that is shown.
        fn gap(&self) -> f64 {
            let size = exact(self.shown);
            (self.at.0 - size.0 - self.beside.0).hypot(self.at.1 - size.1 - self.beside.1)
        }
    }

    /// Ways of a hand, all of them away from the corner that stays.
    const HANDS: [(&str, &[Place]); 6] = [
        ("unsteady", &[(14., 2.), (3., 13.), (12., 9.), (2., 11.), (15., 6.), (4., 12.), (18., -3.), (-2., 12.)]),
        ("along", &[(2., 1.), (2., 1.), (1., 1.), (2., 1.)]),
        ("slow", &[(1., 0.), (0., 1.), (1., 0.), (1., 1.)]),
        ("down", &[(0., 2.), (0., 3.), (0., 1.)]),
        ("across", &[(3., 0.), (2., 0.)]),
        ("quick", &[(31., 12.), (28., 19.), (35., 22.)]),
    ];

    fn along(way: Place) -> f64 {
        let (w, h) = exact(GAME);
        (way.0 * w + way.1 * h) / w.hypot(h)
    }

    #[test]
    fn the_pointer_stays_at_the_corner() {
        for (n, sides) in CORNERS.into_iter().enumerate() {
            for beside in [(3.0, 3.0), (0.0, 9.0), (8.4, -2.0), (1.0, 36.0), (10.0, 8.0), (-3.0, 12.0)] {
                for (hand, steps) in HANDS {
                    for out in [1.0, -1.0] {
                        for turns in [40, 12, 5] {
                            let seen = (if sides.0 > 0 { 1190.0 } else { 4.0 }, if sides.1 > 0 { 660.0 } else { 9.0 });
                            let mut world = World::new(sides, beside, seen, n as u64 * 77 + turns);
                            let case = format!("{sides:?} {beside:?} {hand} {out} {turns}");
                            let steps = || steps.iter().map(|step| (step.0 * out, step.1 * out)).cycle().take(40);
                            // Not before the hand went in both directions, and the desktop showed a picture after that.
                            world.moves([(2.0 * out, out); 4].into_iter(), 60);
                            world.rests();
                            assert_eq!(world.pull.stage, Stage::Known, "{case}");
                            let before = world.pull.now.0.hypot(world.pull.now.1);
                            world.moves(steps(), turns);
                            world.rests();
                            let (gap, about) = (world.gap(), world.pull.about());
                            assert!(gap <= 2.5, "{case}: {gap} beside, {about}");
                            // Each time when the pointer is put somewhere, one step of the hand may get lost.
                            let went = (world.pull.now.0.hypot(world.pull.now.1) - before).abs();
                            // The smallest window ends some of the ways.
                            let hand = steps().map(along).sum::<f64>().abs();
                            let hand = if out < 0.0 { hand.min(before - 184.0) } else { hand };
                            let least = [(40, 0.9), (12, 0.7), (5, 0.4)].into_iter().find(|least| least.0 == turns);
                            let least = least.unwrap().1;
                            let right = hand * least - 3.0..hand * 1.05 + 3.0;
                            assert!(right.contains(&went), "{case}: {went} of {hand}, {about}");
                        }
                    }
                }
            }
        }
    }

    /// A world in which everything is known already.
    fn known(sides: (i32, i32), edges: &[Size], end: Place, chance: u64) -> World {
        let seen = (if sides.0 > 0 { 1190.0 } else { 4.0 }, if sides.1 > 0 { 660.0 } else { 9.0 });
        let mut world = World::new(sides, (3.0, 5.0), seen, chance);
        world.moves([(3.0, 2.0), (2.0, 1.0), (2.0, 1.0), (2.0, 1.0)].into_iter(), 60);
        world.rests();
        assert_eq!(world.pull.stage, Stage::Known);
        (world.edges, world.end) = (edges.to_vec(), end);
        world
    }

    #[test]
    fn a_desktop_that_refuses_pulls_as_before() {
        for (hand, steps) in HANDS {
            for turns in [40, 12, 5] {
                let mut world = World::new((1, 1), (4.0, 4.0), (1190.0, 660.0), 5 + turns);
                world.refuses = true;
                world.moves([(2.0, 1.0)].into_iter().chain(steps.iter().copied().cycle().take(60)), turns);
                world.rests();
                let about = world.pull.about();
                assert_eq!(world.pull.stage, Stage::Refused, "{hand} {turns}: {about}");
                assert!(world.sent <= MOST, "{hand} {turns}: {}", world.sent);
                let size = sizes::on_diagonal(GAME, exact(world.wants));
                assert_eq!(world.shown, (size.0.round() as i32, size.1.round() as i32), "{hand} {turns}: {about}");
            }
        }
    }

    #[test]
    fn a_wrong_corner_is_found_out() {
        for sides in CORNERS {
            for seen in [(5.0, 5.0), (1190.0, 5.0), (5.0, 660.0), (1190.0, 660.0)] {
                let mut world = World::new(sides, (3.0, 12.0), seen, 3);
                world.moves(HANDS[0].1.iter().copied().cycle().take(24), 60);
                world.rests();
                assert_eq!((world.pull.stage, world.pull.sides), (Stage::Known, sides), "{seen:?}");
                assert!(world.gap() <= 2.5, "{sides:?} {seen:?}: {}", world.gap());
                assert_eq!(world.smallest, BEGUN.0, "{sides:?} {seen:?}");
            }
        }
    }

    #[test]
    fn a_finger_is_followed_too() {
        for (hand, steps) in HANDS {
            let mut world = known((1, 1), &[], (1e6, 1e6), 31);
            let mut finger = world.at;
            for step in steps.iter().cycle().take(60) {
                finger = (finger.0 + step.0, finger.1 + step.1);
                // Wherever the pointer is put, the finger stays where it is.
                world.pointer_moves(finger);
                for _ in 0..40 {
                    world.one_turn();
                }
            }
            world.pointer_moves(finger);
            world.rests();
            let right = sizes::on_diagonal(GAME, (finger.0 - world.beside.0, finger.1 - world.beside.1));
            let wrong = (f64::from(world.shown.0) - right.0).abs();
            assert!(wrong <= 3.0, "{hand}: {:?} for {right:?}, {}", world.shown, world.pull.about());
        }
    }

    #[test]
    fn with_a_key_they_hold_it_anywhere() {
        for (sides, seen) in [((1, 1), (800.0, 500.0)), ((-1, -1), (90.0, 310.0)), ((-1, 1), (590.0, 420.0))] {
            let size = exact(BEGUN);
            let beside = |at: f64, long: f64, side: i32| if side > 0 { at - long } else { -at };
            let beside = (beside(seen.0, size.0, sides.0), beside(seen.1, size.1, sides.1));
            let mut world = World::new(sides, beside, seen, 9);
            world.pull = Pull::begin(BEGUN, seen, true);
            world.moves(HANDS[0].1.iter().copied().cycle().take(24), 60);
            world.rests();
            assert_eq!((world.pull.stage, world.pull.sides), (Stage::Known, sides), "{seen:?}");
            assert!(world.gap() <= 2.5, "{sides:?} {seen:?}: {}", world.gap());
        }
    }

    #[test]
    fn edges_of_other_windows_let_go() {
        for sides in CORNERS {
            for (hand, steps) in HANDS {
                for (edges, out) in
                    [([(1240, 0), (1300, 0)], 1.0), ([(0, 700), (0, 731)], 1.0), ([(1150, 0), (0, 610)], -1.0)]
                {
                    for turns in [40, 12] {
                        let case = format!("{sides:?} {hand} {edges:?} {turns}");
                        let mut world = known(sides, &edges, (1e6, 1e6), 11 + turns);
                        let steps = || steps.iter().map(|step| (step.0 * out, step.1 * out)).cycle().take(240);
                        let before = world.pull.now.0.hypot(world.pull.now.1);
                        world.moves(steps(), turns);
                        world.rests();
                        let went = (world.pull.now.0.hypot(world.pull.now.1) - before).abs();
                        let hand: f64 = steps().map(along).sum::<f64>().abs();
                        // The smallest window ends some of the ways.
                        let hand = if out < 0.0 { hand.min(before - 184.0) } else { hand };
                        // Each edge draws the window to itself, and it may stand at one when the hand rests.
                        let (wrong, about) = ((went - hand).abs(), world.pull.about());
                        assert!(wrong <= 0.35 * hand + 45.0, "{case}: {went} of {hand}, {about}");
                        assert!(world.gap() <= 12.0, "{case}: {} beside, {about}", world.gap());
                    }
                }
            }
        }
    }

    #[test]
    fn at_the_end_of_the_screen_the_window_stops() {
        for (hand, steps) in HANDS {
            for border in [&[][..], &[(1300, 0)]] {
                // The pointer comes as far as this, and the window's edge belongs a few dots before that.
                let mut world = known((1, 1), border, (1302.0, 1e6), 23);
                world.moves(steps.iter().copied().cycle().take(240), 40);
                world.rests();
                let (size, about) = (world.shown, world.pull.about());
                assert!((1295..=1304).contains(&size.0), "{hand} {border:?}: {size:?}, {about}");
                assert!(world.gap() <= 6.0, "{hand} {border:?}: {}, {about}", world.gap());
                // On the way back it follows at once.
                world.moves([(-3.0, -2.0); 20].into_iter(), 40);
                world.rests();
                assert!((1230..=1255).contains(&world.shown.0), "{hand} {border:?}: {:?}", world.shown);
            }
        }
    }

    #[test]
    fn at_a_side_the_pointer_is_left_alone() {
        let mut pull = Pull::begin(BEGUN, (1190.0, 300.0), false);
        for wide in 1201..1300 {
            // The desktop only changes one side, wherever the pointer is.
            pull.asked(GAME, (wide, BEGUN.1));
            assert!(!pull.wants_reach());
            assert_eq!(pull.pointer_goes(), None);
        }
        assert_eq!(pull.size().0, 1299);
    }
}
