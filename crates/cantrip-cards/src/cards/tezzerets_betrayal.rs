use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. You may search your library and/or graveyard for a card named Tezzeret, Master of Metal, reveal it, and put
/// it into your hand. If you search your library this way, shuffle." (CR 701.8a, 701.23, 701.24): the destruction, then the shared may
/// search. A single target that is gone on resolution fizzles the spell, so no search happens either (CR 608.2b).
fn betrayal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    let (may, ask, rule) = named_card_search!("Tezzeret, Master of Metal");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], betrayal), ..oracle::TEZZERETS_BETRAYAL };
