//! Whose turn it is to write. SQLite takes one writer at a time, so every request that writes waits for the same connection. Here it
//! waits without a thread and without a connection, in a queue of its class, and the classes take turns: a burst of one kind does
//! not hold up the others. Each class has a bound, for all its requests from `admit` to the answer, whatever they wait for: one above
//! it is refused at once, and can be sent again.
//!
//! The jobs of the server (sweep, import) are few and do not wait here. They lock the connection itself, which a turn locks too.
use crate::util::{ApiError, Category};
use parking_lot::Mutex;
use std::{collections::VecDeque, sync::{Arc, atomic::{AtomicUsize, Ordering}}, time::Duration};
use tokio::sync::oneshot;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    /// Short work on a lease somebody holds, and the gate's events: milliseconds. A heartbeat that fails can cost a lease.
    Quick,
    /// Gives out work: ranks the tasks on offer.
    Assign,
    /// Everything else, with all that calls GitHub: a request that gives the writer back meanwhile comes back here.
    Other,
}
const CLASSES: usize = 3;
/// One round: the first class in it that has somebody waiting goes next.
const ROUND: [Class; 5] = [Class::Quick, Class::Other, Class::Quick, Class::Assign, Class::Quick];
/// Of the open connections, how many may belong to each class: `n` of 8. Two of 8 always remain for reads.
const SHARE: [usize; CLASSES] = [3, 1, 2];
/// How long a request waits for its turn. Longer than an import holds the writer, and shorter than a connection may be idle.
pub const PATIENCE: Duration = Duration::from_secs(20);

pub fn class_of(method: &str, path: &str) -> Class {
    match (method, path) {
        ("POST", "/api/v1/leases/:id/heartbeat" | "/api/v1/leases/:id/extend" | "/api/v1/leases/:id/notes" | "/api/v1/leases/:id/release" | "/api/v1/ids/reserve"
            | "/api/v1/leases/reservations/:id/cancel" | "/internal/events") => Class::Quick,
        ("POST", "/api/v1/leases/next" | "/api/v1/leases/claim" | "/api/v1/leases/reserve" | "/api/v1/leases/confirm") => Class::Assign,
        _ => Class::Other,
    }
}

#[derive(Default)]
struct State {
    taken: bool,
    waiting: [VecDeque<oneshot::Sender<Turn>>; CLASSES],
    next: usize,
}

pub struct Turns {
    state: Mutex<State>,
    bounds: [usize; CLASSES],
    /// The requests of each class that are admitted and not answered.
    inside: [AtomicUsize; CLASSES],
}

/// One of the connections that a class may take. Dropped when the request is answered or its client gone.
pub struct Admitted(Arc<Turns>, Class);
impl Drop for Admitted {
    fn drop(&mut self) {
        self.0.inside[self.1 as usize].fetch_sub(1, Ordering::AcqRel);
    }
}

/// The right to lock the writer. Dropped, it goes to the next one.
pub struct Turn(Option<Arc<Turns>>);
impl Drop for Turn {
    fn drop(&mut self) {
        if let Some(turns) = self.0.take() {
            turns.pass();
        }
    }
}

/// A place in the queue. Dropped, it is given up.
pub enum Place {
    Now(Turn),
    Wait(oneshot::Receiver<Turn>),
}

impl Turns {
    pub fn new(connections: usize) -> Arc<Turns> {
        Arc::new(Turns { state: Mutex::default(), bounds: SHARE.map(|n| (connections * n / 8).max(1)), inside: Default::default() })
    }

    /// None when the class has all its connections in use.
    pub fn admit(self: &Arc<Turns>, class: Class) -> Option<Admitted> {
        let bound = self.bounds[class as usize];
        let room = self.inside[class as usize].try_update(Ordering::AcqRel, Ordering::Acquire, |n| (n < bound).then_some(n + 1));
        room.ok().map(|_| Admitted(self.clone(), class))
    }

    pub fn enter(self: &Arc<Turns>, class: Class) -> Place {
        let mut s = self.state.lock();
        if !s.taken {
            s.taken = true;
            return Place::Now(Turn(Some(self.clone())));
        }
        let queue = &mut s.waiting[class as usize];
        // Those whose client is gone, so that they do not pile up while one request has the writer for long.
        if queue.len() >= 2 * self.bounds[class as usize] {
            queue.retain(|w| !w.is_closed());
        }
        let (tell, told) = oneshot::channel();
        queue.push_back(tell);
        Place::Wait(told)
    }

    /// Waits on this thread, for a request that has begun and gave the writer back.
    pub fn back(self: &Arc<Turns>) -> Turn {
        match self.enter(Class::Other) {
            Place::Now(turn) => turn,
            // The other end lives as long as the queue, which `self` keeps.
            Place::Wait(told) => told.blocking_recv().expect("the queue for the writer"),
        }
    }

    fn pass(self: Arc<Turns>) {
        let mut s = self.state.lock();
        loop {
            let found = (0..ROUND.len()).map(|i| (s.next + i) % ROUND.len()).find(|i| !s.waiting[ROUND[*i] as usize].is_empty());
            let Some(i) = found else { break s.taken = false };
            s.next = (i + 1) % ROUND.len();
            let waiter = s.waiting[ROUND[i] as usize].pop_front().expect("somebody waits");
            match waiter.send(Turn(Some(self.clone()))) {
                Ok(()) => break,
                Err(mut turn) => drop(turn.0.take()), // Gave up. The turn must not pass itself on while the queue is locked.
            }
        }
    }

    #[cfg(test)]
    fn waiting(&self) -> usize {
        self.state.lock().waiting.iter().map(VecDeque::len).sum()
    }
}

impl Place {
    pub async fn turn(self) -> Option<Turn> {
        match self { Place::Now(turn) => Some(turn), Place::Wait(told) => told.await.ok() }
    }
}

/// The answer to a write that cannot wait: it did nothing.
pub fn busy() -> ApiError {
    ApiError::new(Category::Unavailable, "writes-overloaded").retry(5.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn classes_take_turns() {
        let turns = Turns::new(80);
        let Place::Now(first) = turns.enter(Class::Assign) else { panic!("free") };
        let order = Arc::new(Mutex::new(vec![]));
        let mut all = vec![];
        for (class, n) in [(Class::Assign, 8), (Class::Quick, 6), (Class::Other, 2)] {
            for _ in 0..n {
                let (place, order) = (turns.enter(class), order.clone());
                all.push(tokio::spawn(async move { let t = place.turn().await.unwrap(); order.lock().push(class); tokio::task::yield_now().await; drop(t); }));
            }
        }
        drop(first);
        for t in all { t.await.unwrap() }
        let order = order.lock().clone();
        use Class::{Assign as A, Other as O, Quick as Q};
        assert_eq!(order, [Q, O, Q, A, Q, Q, O, Q, A, Q, A, A, A, A, A, A]);
        assert!(!turns.state.lock().taken);
    }

    /// Who leaves at the moment its turn comes must not take the turn along.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn no_turn_is_lost() {
        let (turns, inside) = (Turns::new(1 << 20), Arc::new(std::sync::atomic::AtomicUsize::new(0)));
        let all: Vec<_> = (0..20_000_u64).map(|n| {
            let (place, inside) = (turns.enter([Class::Quick, Class::Assign, Class::Other][n as usize % 3]), inside.clone());
            tokio::spawn(async move {
                let Ok(Some(turn)) = tokio::time::timeout(Duration::from_micros(n * 7919 % 30_000), place.turn()).await else { return false };
                assert_eq!(inside.fetch_add(1, std::sync::atomic::Ordering::SeqCst), 0, "two at once");
                tokio::task::yield_now().await;
                inside.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                drop(turn);
                true
            })
        }).collect();
        let mut served = 0;
        for t in all { served += usize::from(t.await.unwrap()) }
        assert!(served > 0 && served < 20_000, "{served}");
        assert_eq!(turns.waiting(), 0);
        assert!(matches!(turns.enter(Class::Other), Place::Now(_)));
    }

    #[tokio::test]
    async fn a_full_class_refuses_and_who_left_frees_a_place() {
        let turns = Turns::new(16);
        let held = turns.enter(Class::Other);
        let mut inside: Vec<_> = (0..2).map(|_| (turns.admit(Class::Assign).unwrap(), turns.enter(Class::Assign))).collect();
        assert!(turns.admit(Class::Assign).is_none() && turns.admit(Class::Quick).is_some());
        inside.remove(0);
        let last = (turns.admit(Class::Assign).expect("a place"), turns.enter(Class::Assign));
        // Given up after the turn was already sent: it goes on.
        drop(held);
        inside.clear();
        assert!(last.1.turn().await.is_some());
        assert_eq!(turns.waiting(), 0);
        assert!(matches!(turns.enter(Class::Other), Place::Now(_)));
        // All classes full: a quarter is left, whatever the number.
        for n in [8, 64, 512, 800, 1000] {
            let turns = Turns::new(n);
            let all: Vec<_> = [Class::Quick, Class::Assign, Class::Other].into_iter().flat_map(|c| { let t = turns.clone(); std::iter::from_fn(move || t.admit(c)) }).collect();
            assert!(n - all.len() >= n / 4, "{n}: {}", all.len());
        }
    }
}
