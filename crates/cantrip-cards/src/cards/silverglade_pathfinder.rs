use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle" (CR 701.23).
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}, {T}").and(discard_cards(1)),
        fetch,
        "{1}{G}, {T}, Discard a card: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::SILVERGLADE_PATHFINDER
};
