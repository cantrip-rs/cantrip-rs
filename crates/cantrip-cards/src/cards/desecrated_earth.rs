use cantrip_api::*;
use cantrip_mechanics::{destroy_target, discard_chosen, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Its controller discards a card" (CR 701.8a, 701.9a): the land's controller, as the spell resolves, discards a
/// card of their choice. The discard is not conditional on the destruction. An illegal target leaves the whole spell with nothing to do.
fn destroy_target_land_and_its_controller_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(id) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(id);
    destroy_target(g, item, 0);
    discard_chosen(g, controller, item.object, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], destroy_target_land_and_its_controller_discards),
    ..oracle::DESECRATED_EARTH
};
