use cantrip_api::*;
use cantrip_mechanics::{library::find_to_battlefield, select::LAND_WITH_A_BASIC_LAND_TYPE_CARD, targets};
use cantrip_oracle as oracle;

/// "Search your library for a land card with a basic land type, put it onto the battlefield tapped, then shuffle." (CR 701.23,
/// 701.24a, 205.3i): basic or not, so long as it has one of the five basic land types (the ruling).
fn search_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_battlefield(g, item.controller, item.object, LAND_WITH_A_BASIC_LAND_TYPE_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::creature)),
        search_tapped,
        "{1}, Sacrifice a creature: Search your library for a land card with a basic land type, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::PERILOUS_FORAYS
};
