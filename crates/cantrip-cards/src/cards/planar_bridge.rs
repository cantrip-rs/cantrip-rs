use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a permanent card, put it onto the battlefield, then shuffle" (CR 701.23, 701.24). A permanent card
/// is an artifact, battle, creature, enchantment, land or planeswalker card (CR 110.4a), so "permanent card" is a stated quality
/// and the search may find none (CR 701.23b). The card enters untapped and is not revealed (CR 701.23e).
fn search_permanent_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(select::PERMANENT_CARD).called("permanent card");
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{8}, {T}"), search_permanent_card, "{8}, {T}: Search your library for a permanent card, put it onto the battlefield, then shuffle.")],
    ..oracle::PLANAR_BRIDGE
};
