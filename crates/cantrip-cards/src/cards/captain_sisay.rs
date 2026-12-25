use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "A legendary card" (CR 205.4a), of any card type, which may be left unfound (CR 701.23b).
const LEGENDARY_CARD: Selection = Selection::of(select::up_to(1), &[select::LEGENDARY]).called("legendary");

/// "Search your library for a legendary card, reveal that card, put it into your hand, then shuffle" (CR 701.23): the search may
/// find nothing (CR 701.23b).
fn search_legendary_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, LEGENDARY_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, search_legendary_to_hand, "{T}: Search your library for a legendary card, reveal that card, put it into your hand, then shuffle.")],
    ..oracle::CAPTAIN_SISAY
};
