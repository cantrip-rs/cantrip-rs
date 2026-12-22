use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield, then shuffle." (CR 701.23) The land enters untapped.
fn search_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, false)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_basic_land),
    rebound: true,
    ..oracle::TERRAMORPH
};
