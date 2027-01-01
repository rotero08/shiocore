//! Games move the pointer: onto the first button of a page, or to "No" in a question. As long as the pointer can be
//! seen, the X server says nothing about that to its Wayland side. So we listen to the server's mice ourselves, and the
//! player's own pointer goes to the same place. Otherwise it would stay where it was, and the next step of the hand
//! would pull the game's pointer back to it.
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
};

use anyhow::Result;
use smithay::reexports::{
    calloop::channel::Sender,
    x11rb::{
        connection::Connection,
        protocol::{
            Event,
            xinput::{ConnectionExt as _, Device, DeviceType, EventMask, XIEventMask},
            xproto::ConnectionExt as _,
        },
        rust_connection::RustConnection,
    },
};

use crate::{focus::Answer, say};

/// More places are never on their way to the X server.
const MOST: usize = 256;

/// One dot of the game's screen.
pub type Dot = (i32, i32);

/// Where we send the game's pointer, and where the X server says that it is. The listening thread has the same one.
#[derive(Clone, Default)]
pub struct Places(Arc<Mutex<Inner>>);

#[derive(Default)]
struct Inner {
    /// On the way to the X server.
    sent: VecDeque<Dot>,
    /// It is here now.
    last: Option<Dot>,
    /// And the game has put it there.
    by_game: bool,
}

impl Places {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// We send the pointer there. Nobody hears of a pointer that is there already.
    pub fn send(&self, to: Dot) {
        let mut inner = self.lock();
        if inner.sent.back().copied().or(inner.last) == Some(to) {
            return;
        }
        if inner.sent.len() == MOST {
            inner.sent.pop_front();
        }
        inner.sent.push_back(to);
    }

    /// The pointer stands where the game has put it, and nothing of ours is on the way.
    pub fn are_the_games(&self) -> bool {
        let inner = self.lock();
        inner.sent.is_empty() && inner.by_game
    }

    /// The pointer came to this dot because we sent it there.
    fn were_ours(&self, at: Dot) -> bool {
        let mut inner = self.lock();
        let Some(n) = inner.sent.iter().position(|sent| *sent == at) else { return false };
        // The X server can leave out what came before.
        inner.sent.drain(..=n);
        (inner.last, inner.by_game) = (Some(at), false);
        true
    }

    /// The pointer is here now, and what we sent does not explain it. `false`: it was there before.
    fn are_new(&self, at: Dot) -> bool {
        let mut inner = self.lock();
        let is_new = inner.last.replace(at) != Some(at);
        inner.by_game |= is_new;
        is_new
    }
}

/// Tells the main loop each time when the game moves the pointer.
pub fn listen(display: String, places: Places, answers: Sender<Answer>) -> Result<()> {
    thread::Builder::new().name("the game's pointer".into()).spawn(move || {
        if let Err(e) = hear(&display, &places, &answers) {
            say!("nobody listens to the game's pointer: {e:#}");
        }
    })?;
    Ok(())
}

fn hear(display: &str, places: &Places, answers: &Sender<Answer>) -> Result<()> {
    let (conn, screen) = RustConnection::connect(Some(display))?;
    let root = conn.setup().roots[screen].root;
    conn.xinput_xi_query_version(2, 2)?.reply()?;
    let news = EventMask { deviceid: Device::ALL.into(), mask: vec![XIEventMask::HIERARCHY] };
    conn.xinput_xi_select_events(root, &[news])?;
    find_mice(&conn, root)?;
    loop {
        match conn.wait_for_event()? {
            Event::XinputMotion(event) => {
                if places.were_ours((event.root_x >> 16, event.root_y >> 16)) {
                    continue;
                }
                // When a program moves the pointer, this message has the place where it was before. So the X server is
                // asked where it is now.
                let now = conn.query_pointer(root)?.reply()?;
                let at = (now.root_x.into(), now.root_y.into());
                if !places.were_ours(at) && places.are_new(at) && answers.send(Answer::Moved(at)).is_err() {
                    return Ok(());
                }
            }
            Event::XinputHierarchy(_) => find_mice(&conn, root)?,
            _ => {}
        }
    }
}

/// The X server moves the pointer in the name of the mouse that was used last. What a mouse says goes past the game's
/// windows, because those only listen to the pointer itself. So nobody loses anything to us.
fn find_mice(conn: &RustConnection, root: u32) -> Result<()> {
    let all = conn.xinput_xi_query_device(Device::ALL)?.reply()?.infos;
    let mice = all.iter().filter(|device| device.enabled && device.type_ == DeviceType::SLAVE_POINTER);
    let masks: Vec<_> =
        mice.map(|mouse| EventMask { deviceid: mouse.deviceid, mask: vec![XIEventMask::MOTION] }).collect();
    if !masks.is_empty() {
        conn.xinput_xi_select_events(root, &masks)?.check()?;
    }
    conn.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The X server says that the pointer is here. `true`: that was the game.
    fn heard(places: &Places, at: Dot) -> bool {
        !places.were_ours(at) && places.are_new(at)
    }

    #[test]
    fn only_what_nobody_sent_was_the_game() {
        let places = Places::default();
        for to in [(10, 10), (12, 11), (15, 13)] {
            places.send(to);
        }
        // Two steps came at the same moment, so nobody hears of the first one.
        assert!(!heard(&places, (12, 11)) && !heard(&places, (15, 13)));
        assert!(!places.are_the_games());
        assert!(heard(&places, (300, 40)), "the game put it on a button");
        assert!(!heard(&places, (300, 40)), "the same place once more is nothing new");
        assert!(places.are_the_games());
        assert!(heard(&places, (15, 13)), "and back to where the hand had left it");
    }

    #[test]
    fn a_step_of_the_hand_can_come_after_the_game() {
        let places = Places::default();
        places.send((10, 10));
        assert!(!heard(&places, (10, 10)));
        places.send((11, 10));
        assert!(heard(&places, (300, 40)));
        assert!(!places.are_the_games(), "a step is still on the way");
        assert!(!heard(&places, (11, 10)));
        assert!(!places.are_the_games(), "so the pointer has to be sent to the button once more");
    }

    #[test]
    fn a_place_where_the_pointer_is_already_is_not_waited_for() {
        let places = Places::default();
        places.send((10, 10));
        assert!(!heard(&places, (10, 10)));
        places.send((10, 10));
        assert!(heard(&places, (50, 50)) && heard(&places, (10, 10)) && places.are_the_games());
        (0..2 * MOST as i32).for_each(|x| places.send((x, 0)));
        assert!(!heard(&places, (2 * MOST as i32 - 1, 0)) && !places.are_the_games());
        assert!(heard(&places, (0, 0)), "nobody waits for the older ones any more");
    }
}
