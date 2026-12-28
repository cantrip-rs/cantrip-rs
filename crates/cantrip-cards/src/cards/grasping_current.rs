use cantrip_api::*;
use cantrip_mechanics::library::search_zone_and_or_library_to_hand;
use cantrip_mechanics::{effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Return up to two target creatures to their owner's hand. Search your library and/or graveyard for a card named Jace, Ingenious Mind-Mage,
/// reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 701.23, 701.24): the mandatory form.
fn current(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_each_target_to_hand(g, item)?;
    let (_, ask, rule) = named_card_search!("Jace, Ingenious Mind-Mage");
    search_zone_and_or_library_to_hand(g, item.controller, item.object, &[Zone::graveyard(item.controller)], ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 2)], current), ..oracle::GRASPING_CURRENT };
