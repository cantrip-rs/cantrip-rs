use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle" (CR 701.23).
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(SACRIFICE_THIS),
        fetch,
        "{G}, Sacrifice this creature: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::SILKWING_SCOUT
};
