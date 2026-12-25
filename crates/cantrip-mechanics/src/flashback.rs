//! Flashback [cost] (CR 702.34a): "You may cast this card from your graveyard by paying [cost] rather than its mana
//! cost. If you do, exile it as it leaves the stack instead of putting it anywhere else." Angelfire Ignition, Echo of
//! Eons, Eviscerator's Insight, Faithless Looting, Firebolt, Lingering Souls, Practiced Offense, Rite of Harmony, Rite of
//! Oblivion and Sevinne's Reclamation print it; Snapcaster Mage gives it with `grant_flashback`.
//!
//! A card with flashback lists `way(cost, text)` among its `ways`, marked `WayKind::Flashback`.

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

/// "A card with flashback" (CR 702.34a): the card has the keyword itself, read from what it is now, so a card exiled face down,
/// which has no characteristics (CR 406.3a), has none; or, in a graveyard, an effect gives it (Snapcaster Mage, Lier, Disciple of
/// the Drowned: `Query::has_given_flashback`), until the card leaves it (CR 400.7). Tombfire asks it of a card in a graveyard;
/// Sorceress's Schemes, Runic Repetition and Rootcoil Creeper of an exiled card.
pub fn has_flashback(q: &dyn Query, card: ObjectId) -> bool {
    q.card(q.chars(card).card).ways.iter().any(|way| way.kind == WayKind::Flashback) || q.has_given_flashback(card)
}
