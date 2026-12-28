use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Return up to two target creatures to their owner's hand. You may search your library and/or graveyard for a card named Jace, Arcane
/// Strategist, reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 701.23, 701.24).
fn ruse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_each_target_to_hand(g, item)?;
    let (may, ask, rule) = named_card_search!("Jace, Arcane Strategist");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 2)], ruse), ..oracle::JACES_RUSE };
