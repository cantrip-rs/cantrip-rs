use cantrip_api::*;
use cantrip_mechanics::{choose, cost_reduction, library, party};
use cantrip_oracle as oracle;

/// "Search your library for a card, put it into your hand, then shuffle. If you have a full party, you may cast a spell with mana
/// value 4 or less from your hand without paying its mana cost." The party is read after the search, as the resolution goes on
/// (CR 608.2c, CR 700.8c); the free cast is part of this resolution (CR 118.9, 608.2g), and it is judged at mana value 4 or less.
fn search_then_maybe_cast_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_a_card_to_hand(g, item)?;
    if party::full(g, item.controller) {
        choose::may_cast_from_hand_free(g, item.controller, item.object, "", |_, _, way| way.mana_value <= 4)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_creature_in_your_party],
    spell: spell(&[], search_then_maybe_cast_free),
    ..oracle::COVETED_PRIZE
};
