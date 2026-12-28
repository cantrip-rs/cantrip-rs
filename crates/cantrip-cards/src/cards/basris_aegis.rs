use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each of up to two target creatures. You may search your library and/or graveyard for a card named Basri, Devoted
/// Paladin, reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 122.1a, 701.23, 701.24). Each
/// target that is still legal gets its counter; a gone one is skipped.
fn aegis(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_target(g, item)?;
    let (may, ask, rule) = named_card_search!("Basri, Devoted Paladin");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 2)], aegis), ..oracle::BASRIS_AEGIS };
