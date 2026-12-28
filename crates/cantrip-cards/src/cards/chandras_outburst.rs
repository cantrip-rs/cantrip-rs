use cantrip_api::*;
use cantrip_mechanics::library::search_zone_and_or_library_to_hand;
use cantrip_mechanics::{effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Chandra's Outburst deals 4 damage to target player or planeswalker. Search your library and/or graveyard for a card named Chandra,
/// Bold Pyromancer, reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 120.3, 701.23, 701.24):
/// the mandatory form, with no "may" question. A gone target fizzles the spell, so the search does not happen.
fn outburst(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<4>(g, item)?;
    let (_, ask, rule) = named_card_search!("Chandra, Bold Pyromancer");
    search_zone_and_or_library_to_hand(g, item.controller, item.object, &[Zone::graveyard(item.controller)], ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER_OR_PLANESWALKER], outburst), ..oracle::CHANDRAS_OUTBURST };
