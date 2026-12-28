use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::{effects, named_card_search, targets};
use cantrip_oracle as oracle;

/// "Target opponent loses 4 life. You may search your library and/or graveyard for a card named Vraska, Scheming Gorgon, reveal it, and put
/// it into your hand. If you search your library this way, shuffle." (CR 119.3, 701.23, 701.24): the life loss, then the shared may search.
fn scorn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_life::<4>(g, item)?;
    let (may, ask, rule) = named_card_search!("Vraska, Scheming Gorgon");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], scorn), ..oracle::VRASKAS_SCORN };
