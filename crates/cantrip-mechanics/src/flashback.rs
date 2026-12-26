//! Flashback [cost] (CR 702.34a): "You may cast this card from your graveyard by paying [cost] rather than its mana
//! cost. If you do, exile it as it leaves the stack instead of putting it anywhere else." Angelfire Ignition, Echo of
//! Eons, Eviscerator's Insight, Faithless Looting, Firebolt, Lingering Souls, Practiced Offense, Rite of Harmony, Rite of
//! Oblivion and Sevinne's Reclamation print it; Snapcaster Mage gives it with `grant_flashback`.
//!
//! A card with flashback lists `way(cost, text)` among its `ways`, marked `WayKind::Flashback`.

use crate::select;
use cantrip_api::*;

/// The alternative cost of flashback: cast from the graveyard for `cost` (CR 118.9), exiled as it leaves the stack.
pub const fn way(cost: Cost, text: &'static str) -> WayDef {
    cantrip_api::way(cost, ZoneKind::Graveyard, text)
        .exile_after()
        .kind(WayKind::Flashback)
}

/// "Each [card] in your graveyard has flashback. The flashback cost is equal to its mana cost" (CR 702.34a, 113.6): a way a
/// permanent gives, whose `cost` says which cards have it and is that mana cost. A card with no mana cost has flashback and no
/// flashback cost, so it can't be cast by it (the 2025-06-06 rulings; CR 118.6). Lier, Disciple of the Drowned and Iroh, Grand
/// Lotus print it.
pub const fn granted_for_its_mana_cost(text: &'static str, cost: GrantedCost) -> GrantedWay {
    GrantedWay { condition: Some(has_a_mana_cost), ..granted(text, cost) }
}

/// Flashback a permanent gives cards in its controller's graveyard (CR 702.34a, 113.6), for a `cost` that can be paid.
pub const fn granted(text: &'static str, cost: GrantedCost) -> GrantedWay {
    GrantedWay { text, cost, flashback: true, kind: WayKind::Flashback, ..GrantedWay::CAST }
}

fn has_a_mana_cost(q: &dyn Query, _: &Asker, card: ObjectId, _: PlayerId) -> bool {
    q.card(q.chars(card).card).has_cost
}

/// "A card with flashback" (CR 702.34a). Tombfire asks it of a card in a graveyard; Sorceress's Schemes, Runic Repetition and
/// Rootcoil Creeper of an exiled card.
pub use cantrip_api::has_flashback;

fn card_with_flashback(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| has_flashback(q, card))
}

const CARD_WITH_FLASHBACK: select::Part = select::part(&(card_with_flashback as SelectFn), 0, "");

/// "A card with flashback" as what a search may find (CR 701.23, 702.34a), at most `count`: Quiet Speculation's "up to three cards
/// with flashback". Each may be left unfound (CR 701.23b).
pub const fn cards_with_flashback(count: select::Count) -> select::Selection {
    select::Selection::of(count, &[CARD_WITH_FLASHBACK]).called("card with flashback")
}
