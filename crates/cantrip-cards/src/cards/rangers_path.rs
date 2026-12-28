use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two Forest cards, put them onto the battlefield tapped, then shuffle" (CR 701.23): any cards with
/// the land type Forest, basic or not; fewer may be found, or none (CR 701.23b).
fn search_for_two_forests(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::forest_cards(select::up_to(2)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_for_two_forests),
    ..oracle::RANGERS_PATH
};
