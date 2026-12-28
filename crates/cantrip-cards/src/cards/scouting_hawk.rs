use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{an_opponent_controls_more_lands, library, select};
use cantrip_oracle as oracle;

/// "Search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle" (CR 701.23): one basic land card
/// with the subtype Plains, or none (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::BASIC_PLAINS_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        search,
        "Keen Sight — When this creature enters, if an opponent controls more lands than you, search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle.",
    )
    .condition(an_opponent_controls_more_lands)],
    ..oracle::SCOUTING_HAWK
};
