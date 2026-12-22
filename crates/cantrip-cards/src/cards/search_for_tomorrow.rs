use cantrip_api::*;
use cantrip_mechanics::{lands, suspend};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield, then shuffle." (CR 701.23, 305.4)
fn search_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, false)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_basic_land),
    abilities: &[suspend::ability(mana("{G}"), "Suspend 2\u{2014}{G}")],
    suspend: Some(SuspendDef { count: 2, cost: mana("{G}") }),
    ..oracle::SEARCH_FOR_TOMORROW
};
