use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy all Auras attached to target land" (CR 701.8a): the land itself is not touched, and nothing happens if it is no longer a
/// legal target as the ability resolves (CR 608.2b).
fn destroy_auras_on_target_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    attach::destroy_all_auras_attached_to(g, item, &[land]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        destroy_auras_on_target_land,
        "Whenever this creature attacks, destroy all Auras attached to target land.",
    )
    .targets(&[targets::LAND])],
    ..oracle::STREET_SWEEPER
};
