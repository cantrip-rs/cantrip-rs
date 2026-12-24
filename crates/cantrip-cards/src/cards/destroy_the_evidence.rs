use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Its controller reveals cards from the top of their library until they reveal a land card, then puts those
/// cards into their graveyard." (CR 701.8, 701.20a, 608.2h): the controller is the one the land last had, read before it is
/// destroyed; the reveal is a later instruction, so it happens even if the land was not destroyed.
fn destroy_target_land_then_its_controller_reveals_until_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(land);
    g.destroy(land);
    library::reveal_until_a_land_into_graveyard(g, &[controller]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], destroy_target_land_then_its_controller_reveals_until_a_land),
    ..oracle::DESTROY_THE_EVIDENCE
};
