use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a planeswalker card, reveal it, put it into your hand, then shuffle." (CR 701.23, 701.20a, 701.24a):
/// the search may find nothing (CR 701.23b), and the library is shuffled either way.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::PLANESWALKER_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::CALL_THE_GATEWATCH };
