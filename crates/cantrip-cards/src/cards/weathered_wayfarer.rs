use cantrip_api::*;
use cantrip_mechanics::{an_opponent_controls_more_lands, library, select};
use cantrip_oracle as oracle;

/// "Search your library for a land card, reveal it, put it into your hand, then shuffle" (CR 701.23): any land card may be
/// found, and the search may find nothing (CR 701.23b).
fn search_land_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::LAND_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}, {T}"), search_land_to_hand, "{W}, {T}: Search your library for a land card, reveal it, put it into your hand, then shuffle. Activate only if an opponent controls more lands than you.")
        .condition(an_opponent_controls_more_lands)],
    ..oracle::WEATHERED_WAYFARER
};
