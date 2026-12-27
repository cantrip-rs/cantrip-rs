use cantrip_api::*;
use cantrip_mechanics::{library, reveal_cost, select};
use cantrip_oracle as oracle;

/// "If you have no land cards in hand" (CR 118.9): asked as the spell is cast, of every card in its caster's hand.
fn no_land_cards_in_hand(q: &dyn Query, asker: &Asker) -> bool {
    !q.hand_of(asker.controller).iter().any(|&card| q.chars(card).is(CardType::Land))
}

/// "Search your library for a Forest card, reveal that card, put it into your hand, then shuffle." A nonbasic Forest is found
/// too; the search may find nothing (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::FOREST_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search),
    ways: &[way(reveal_cost::REVEAL_YOUR_HAND, ZoneKind::Hand, "Reveal your hand").condition(no_land_cards_in_hand)],
    ..oracle::LAND_GRANT
};
