use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Search your library for a basic land card, put that card onto the battlefield tapped, then
/// shuffle." (CR 701.21a sacrifice as the cost, 701.23 search, 701.24 shuffle): the library of the ability's controller,
/// who need not own the creature; the land enters tapped under that player's control, and the library is shuffled after
/// it is put onto the battlefield, found or not.
fn fetch_a_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        fetch_a_basic_land,
        "Sacrifice this creature: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::SAKURA_TRIBE_ELDER
};
