use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle" (CR 701.23): the card may be left unfound.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_hand(g, item.controller, item.object)
}

/// Choose one: the search, or "Target creature gets +2/+2 until end of turn." (CR 700.2, 613.4c).
static MODAL: ModalDef = modes(&[
    mode(search, "Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    mode(effects::target_creature_gets::<2, 2>, "Target creature gets +2/+2 until end of turn.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::GO_FORTH };
