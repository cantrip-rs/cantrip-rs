//! How an object keeps the counters on it (CR 122): the kinds it has, with how many of each, and nothing for a kind it has none
//! of, so that an object's size does not grow with the kinds of counter there are.

use super::*;

/// How many kinds are kept in place. Few permanents ever have more.
const IN_PLACE: usize = 4;

/// The counters on an object: each kind it has once, in `CounterKind` order, with how many (never none, never fewer). Which
/// kinds those are is all it says - not the order they were put on in, nor whether they are in place or in a box - so two
/// objects with the same counters are equal, hash alike and list them alike.
///
/// Up to `IN_PLACE` kinds are kept in place and copying them allocates nothing: with every object's counters boxed, a copy of
/// the state allocates for every object that has one, and costs more than the bytes it saves (measured).
#[derive(Clone)]
pub(super) enum Counters {
    Few { kinds: u8, held: [(CounterKind, i32); IN_PLACE] },
    /// More kinds than there is room for in place.
    Many(Vec<(CounterKind, i32)>),
}

impl Counters {
    pub(super) const NONE: Counters = Counters::Few { kinds: 0, held: [(CounterKind::PlusOne, 0); IN_PLACE] };

    pub(super) fn as_slice(&self) -> &[(CounterKind, i32)] {
        match self {
            Counters::Few { kinds, held } => &held[..usize::from(*kinds)],
            Counters::Many(held) => held,
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.as_slice().is_empty()
    }

    pub(super) fn of(&self, kind: CounterKind) -> i32 {
        self.as_slice().iter().find(|&&(k, _)| k == kind).map_or(0, |&(_, n)| n)
    }

    /// Makes `n` the number of `kind` counters; none, or fewer, is having none.
    pub(super) fn set(&mut self, kind: CounterKind, n: i32) {
        let on = self.as_slice();
        let at = on.partition_point(|&(k, _)| (k as usize) < kind as usize);
        let had = on.get(at).is_some_and(|&(k, _)| k == kind);
        match (had, n > 0) {
            (false, false) => {}
            (true, true) => match self {
                Counters::Few { held, .. } => held[at].1 = n,
                Counters::Many(held) => held[at].1 = n,
            },
            (false, true) => match self {
                Counters::Few { kinds, held } if usize::from(*kinds) < IN_PLACE => {
                    held.copy_within(at..usize::from(*kinds), at + 1);
                    held[at] = (kind, n);
                    *kinds += 1;
                }
                Counters::Few { held, .. } => {
                    let mut many = held.to_vec();
                    many.insert(at, (kind, n));
                    *self = Counters::Many(many);
                }
                Counters::Many(held) => held.insert(at, (kind, n)),
            },
            (true, false) => match self {
                Counters::Few { kinds, held } => {
                    held.copy_within(at + 1..usize::from(*kinds), at);
                    *kinds -= 1;
                }
                Counters::Many(many) => {
                    many.remove(at);
                    // Back in place once there is room.
                    if let Ok(held) = <[(CounterKind, i32); IN_PLACE]>::try_from(many.as_slice()) {
                        *self = Counters::Few { kinds: IN_PLACE as u8, held };
                    }
                }
            },
        }
    }
}

impl PartialEq for Counters {
    fn eq(&self, other: &Counters) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for Counters {}

impl std::hash::Hash for Counters {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.as_slice().hash(h);
    }
}

impl std::fmt::Debug for Counters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.as_slice().iter().copied()).finish()
    }
}
