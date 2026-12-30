use cantrip_api::*;
use cantrip_mechanics::{delirium, library, lands, select};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle" (CR 701.23), or with delirium
/// (CR 207.2c) a creature or land card instead: the graveyard is read as the spell resolves, and one search is made.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if delirium(g, item.controller) {
        library::find_to_hand(g, item.controller, item.object, select::CREATURE_OR_LAND_CARD, true)?;
    } else {
        lands::search_basic_land_to_hand(g, item.controller, item.object)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search),
    ..oracle::TRAVERSE_THE_ULVENWALD
};
