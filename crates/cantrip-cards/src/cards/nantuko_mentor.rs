use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "{2}{G}, {T}: Target creature gets +X/+X until end of turn, where X is that creature's power." X is the target's own power as
/// this resolves (CR 608.2h), a negative power gives zero (CR 107.1b), and with the target illegal nothing happens (CR 608.2b).
fn target_creature_gets_plus_x_x_for_its_own_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = targets::power_or_last_known(g, creature).max(0);
    pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}").and(TAP),
        target_creature_gets_plus_x_x_for_its_own_power,
        "{2}{G}, {T}: Target creature gets +X/+X until end of turn, where X is that creature's power.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::NANTUKO_MENTOR
};
