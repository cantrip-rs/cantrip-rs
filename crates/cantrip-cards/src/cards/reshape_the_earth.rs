use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to ten land cards, put them onto the battlefield tapped, then shuffle." (CR 701.23, 701.24): any
/// lands, basic or not, fewer or none may be found (CR 701.23b), and they all enter at once.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::land_cards(select::up_to(10)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search), ..oracle::RESHAPE_THE_EARTH };
