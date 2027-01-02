use cantrip_api::*;
use cantrip_mechanics::library::find_to_battlefield;
use cantrip_mechanics::select::LAND_WITH_A_BASIC_LAND_TYPE_CARD;
use cantrip_oracle as oracle;

/// "Search your library for a Plains, Island, Swamp, Mountain, or Forest card and put that card onto the battlefield. Then shuffle"
/// (CR 701.23, 701.24a): a land card with a basic land type, basic or not (a Stomping Ground is one, a Wastes is not), untapped.
fn search_basic_land_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_battlefield(g, item.controller, item.object, LAND_WITH_A_BASIC_LAND_TYPE_CARD, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_basic_land_type),
    ..oracle::SPOILS_OF_VICTORY
};
