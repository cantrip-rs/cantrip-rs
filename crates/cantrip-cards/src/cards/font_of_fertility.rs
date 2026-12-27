use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle." (CR 701.23, 701.21a): the
/// sacrifice is the cost of the ability (CR 602.1a), the search finds one basic land or none (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}").and(SACRIFICE_THIS), search,
        "{1}{G}, Sacrifice this enchantment: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")],
    ..oracle::FONT_OF_FERTILITY
};
