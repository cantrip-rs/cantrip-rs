use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, triggers};
use cantrip_oracle as oracle;

/// "When Gert and Old Lace enter, you may discard a card. If you do, search your library for a basic land card, reveal it, put it
/// into your hand, then shuffle" (CR 701.23): the search happens only when the discard did, and may find no basic land.
fn discard_then_search_for_a_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        library::find_to_hand(g, item.controller, item.object, select::BASIC_LAND_CARD, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        discard_then_search_for_a_basic_land,
        "When Gert and Old Lace enter, you may discard a card. If you do, search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::GERT_AND_OLD_LACE_RUNAWAYS
};
