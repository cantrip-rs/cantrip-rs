use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a basic Forest card, put it onto the battlefield tapped, then shuffle" (CR 701.23): the Forest
/// search finds nothing when the library holds none (CR 701.23b).
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::FOREST_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(SACRIFICE_THIS),
        fetch,
        "{2}, Sacrifice this creature: Search your library for a basic Forest card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::NEVERWINTER_DRYAD
};
