use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Put up to one target tapped creature on top of its owner's library. You may search your library and/or graveyard for a card named Dovin,
/// Architect of Law, reveal it, and put it into your hand. If you search your library this way, shuffle." (CR 701.23, 701.24). With no
/// target the spell still resolves, so the search still happens.
fn dismissal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::put_first_target_on_top_of_library(g, item)?;
    let (may, ask, rule) = named_card_search!("Dovin, Architect of Law");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::TAPPED_CREATURE.optional()], dismissal), ..oracle::DOVINS_DISMISSAL };
