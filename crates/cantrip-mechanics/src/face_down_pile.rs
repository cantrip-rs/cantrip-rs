//! "Search your library for N cards, exile them in a face-down pile, and shuffle that pile. Then shuffle your library", and the
//! cards later taken from the top of that pile (CR 406.3, 607.2a, 701.23d). Mangara's Tome and Parallel Thoughts print it.

use crate::{library, select};
use cantrip_api::*;

/// "Search your library for N cards, exile them in a face-down pile, and shuffle that pile. Then shuffle your library" (CR
/// 701.23d, 406.3): no quality is stated, so N cards are taken, or the whole of a smaller library. The pile's order is
/// drawn as its cards are taken (`tops`), not here. Mangara's Tome (five) and Parallel Thoughts (seven) print it.
pub fn search_for_cards_and_exile_them_in_a_face_down_pile<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::Exile, select::cards(select::as_many_as_can(N)))?;
    g.exile_face_down(&found, Some(g.linked(item)));
    g.shuffle(you);
    Ok(())
}

/// The piles that ability has exiled that still have cards: one for each time it resolved (Panharmonicon, Strionic
/// Resonator), each shuffled by itself. The cards of one resolution are those exiled with no spell or ability finishing its
/// resolution between them, which the history tells.
fn piles(q: &dyn Query, by: Linked) -> Vec<Vec<ObjectId>> {
    let cards = q.exiled_with(by);
    let (mut piles, mut pile) = (Vec::new(), Vec::new());
    for record in q.history().all() {
        match record.event {
            Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Exile) && cards.contains(&new) => pile.push(new),
            Event::Resolved { .. } if !pile.is_empty() => piles.push(std::mem::take(&mut pile)),
            _ => {}
        }
    }
    if !pile.is_empty() {
        piles.push(pile);
    }
    piles
}

/// "The top card of the exiled pile" (CR 607.2a), of the pile exiled by the ability of `asker`'s source linked to the one asking:
/// nobody has seen the order of the shuffled pile, so its top card is one of the cards left in it, at random; none when no card
/// is left. Where several piles were exiled, "the exiled pile" is each of them, and the top card of each comes back (CR 607.3).
/// Mangara's Tome and Parallel Thoughts put them into a hand.
pub fn tops(g: &mut dyn Game, asker: &Asker) -> Vec<ObjectId> {
    let piles = piles(g, g.linked_to(asker));
    piles.iter().map(|pile| pile[g.choose_at_random(pile.len())]).collect()
}
