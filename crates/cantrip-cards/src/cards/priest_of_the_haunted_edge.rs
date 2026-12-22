use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -X/-X until end of turn, where X is the number of snow lands you control" (CR 608.2h, 205.4g): counted once,
/// as the ability resolves.
fn target_gets_minus_x_for_your_snow_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let snow_lands = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land) && g.chars(id).supertypes.snow);
    let x = snow_lands.count() as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(SACRIFICE_THIS),
        target_gets_minus_x_for_your_snow_lands,
        "{T}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is the number of snow lands you control. Activate only as a sorcery.",
    )
    .sorcery_speed()
    .targets(&[targets::CREATURE])],
    ..oracle::PRIEST_OF_THE_HAUNTED_EDGE
};
