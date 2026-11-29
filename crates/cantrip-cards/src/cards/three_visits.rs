use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a Forest card, put it onto the battlefield, then shuffle." (CR 701.23, 701.24): any card with the
/// land type Forest, not only one named Forest, and the search may find nothing (CR 701.23b); the card enters untapped before
/// the library is shuffled.
fn search_for_a_forest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::FOREST_CARD, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_for_a_forest),
    ..oracle::THREE_VISITS
};
