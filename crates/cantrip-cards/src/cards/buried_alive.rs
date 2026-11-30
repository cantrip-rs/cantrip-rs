use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to three creature cards, put them into your graveyard, then shuffle." (CR 701.23, 701.24):
/// fewer may be found, or none (CR 701.23b), and those found go to the graveyard together.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_graveyard(g, item.controller, item.object, select::creature_cards(select::up_to(3)))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BURIED_ALIVE };
