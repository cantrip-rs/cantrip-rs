use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Liberating Combustion deals 6 damage to target creature. You may search your library and/or graveyard for a card named Chandra,
/// Pyrogenius, reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 120.3, 701.23, 701.24).
fn combustion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<6>(g, item)?;
    let (may, ask, rule) = named_card_search!("Chandra, Pyrogenius");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], combustion), ..oracle::LIBERATING_COMBUSTION };
