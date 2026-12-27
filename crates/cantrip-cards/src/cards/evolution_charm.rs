use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle." (CR 701.23)
fn search_basic_land_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_hand(g, item.controller, item.object)
}

/// "Choose one" (CR 700.2): the mode is chosen as the spell is cast, and each mode's targets are chosen with it.
static MODAL: ModalDef = modes(&[
    mode(search_basic_land_to_hand, "Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    mode(effects::return_first_target_to_hand, "Return target creature card from your graveyard to your hand.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    mode(effects::first_target_gains_flying, "Target creature gains flying until end of turn.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::EVOLUTION_CHARM };
